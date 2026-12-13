//! Port of DesktopFlowEntity.cs, RobinScriptParser.cs and
//! CustomizationsEntity.getDesktopFlows (Power Automate desktop flows).
//!
//! PowerDocu has fields for the engine version, cloud connectors and
//! environment variables of a desktop flow, but no code fills them, so they
//! are left out here.

use regex::Regex;
use serde_json::Value;

use super::table::culture_cmp;
use crate::common::xml::{NodeExt, XNode, localized_map};

#[derive(Debug, Clone, Default)]
pub struct DesktopFlow {
    pub id: String,
    pub name: Option<String>,
    pub description: Option<String>,
    pub ui_flow_type: i32,
    pub state_code: i32,
    pub status_code: i32,
    pub introduced_version: Option<String>,
    pub is_customizable: bool,
    pub schema_version: Option<String>,
    pub robin_script: String,
    pub localized_names: Vec<(String, String)>,
    pub action_steps: Vec<ActionStep>,
    pub variables: Vec<Variable>,
    pub imports: Vec<(String, String)>,
    pub control_flow_blocks: Vec<ControlFlowBlock>,
    pub connection_strings: Vec<(String, String)>,
    pub subflows: Vec<Subflow>,
    pub modules: Vec<ModuleReference>,
    pub power_fx_enabled: bool,
    pub power_fx_version: Option<String>,
}

#[derive(Debug, Clone, Default)]
pub struct ActionStep {
    pub order: usize,
    pub module_name: String,
    pub action_name: String,
    pub sub_action_name: String,
    pub full_action_name: String,
    /// In insertion order (C# Dictionary).
    pub parameters: Vec<(String, String)>,
    pub output_variables: Vec<String>,
    pub raw_script: String,
    pub nesting_level: usize,
}

#[derive(Debug, Clone, Default)]
pub struct Variable {
    pub name: String,
    pub var_type: Option<String>,
    pub initial_value: Option<String>,
    pub is_sensitive: bool,
    pub is_output: bool,
    pub is_input: bool,
}

#[derive(Debug, Clone, Default)]
pub struct ControlFlowBlock {
    pub block_type: String,
    pub condition: Option<String>,
    pub start_line: usize,
    pub nesting_level: usize,
}

#[derive(Debug, Clone, Default)]
pub struct Subflow {
    pub name: String,
    pub is_global: bool,
    pub robin_script: String,
    pub action_steps: Vec<ActionStep>,
    pub variables: Vec<Variable>,
    pub control_flow_blocks: Vec<ControlFlowBlock>,
}

#[derive(Debug, Clone, Default)]
pub struct ModuleReference {
    pub name: String,
    pub assembly_name: String,
    pub version: String,
}

impl DesktopFlow {
    pub fn display_name(&self) -> String {
        if let Some((_, n)) = self.localized_names.iter().find(|(k, _)| k == "1033") {
            return n.clone();
        }
        match self.name.as_deref() {
            Some(n) if !n.is_empty() => n.to_string(),
            _ => self.id.clone(),
        }
    }

    pub fn state_label(&self) -> &'static str {
        match self.state_code {
            0 => "Draft",
            1 => "Active",
            2 => "Suspended",
            _ => "Unknown",
        }
    }
}

/// CustomizationsEntity.getDesktopFlows
pub fn parse_desktop_flows(root: &XNode) -> Vec<DesktopFlow> {
    let mut out = Vec::new();
    for w in root.select_all("Workflows/Workflow") {
        if w.text_at("Category").as_deref() != Some("6") {
            continue;
        }
        let Some(ui_flow_type) = w
            .text_at("UIFlowType")
            .and_then(|t| t.trim().parse::<i32>().ok())
            .filter(|t| *t >= 0)
        else {
            continue;
        };
        let int = |p: &str| {
            w.text_at(p)
                .and_then(|t| t.trim().parse().ok())
                .unwrap_or(0)
        };
        let mut f = DesktopFlow {
            id: w
                .attr("WorkflowId")
                .map(|s| s.trim_matches(|c| c == '{' || c == '}').to_string())
                .unwrap_or_default(),
            name: w.attr("Name"),
            ui_flow_type,
            schema_version: w.text_at("SchemaVersion"),
            state_code: int("StateCode"),
            status_code: int("StatusCode"),
            introduced_version: w.text_at("IntroducedVersion"),
            is_customizable: w.is_one("IsCustomizable"),
            localized_names: localized_map(w.child("LocalizedNames")),
            ..Default::default()
        };
        if let Some(d) = w.child("Descriptions") {
            for dn in d
                .elements()
                .into_iter()
                .filter(|e| e.name() == "Description")
            {
                let lang = dn.attr("languagecode");
                let desc = dn.attr("description");
                if lang.as_deref() == Some("1033") && desc.is_some() {
                    f.description = desc;
                    break;
                }
                if desc.is_some() && f.description.as_deref().unwrap_or("").is_empty() {
                    f.description = desc;
                }
            }
        }
        if let Some(def) = w.text_at("Definition").filter(|d| !d.is_empty()) {
            parse_robin_script(&def, &mut f);
        }
        if let Some(meta) = w.text_at("Metadata").filter(|m| !m.is_empty())
            && let Ok(Value::Object(m)) = serde_json::from_str::<Value>(&meta)
        {
            f.power_fx_enabled = m
                .get("isPowerFxEnabled")
                .and_then(Value::as_bool)
                .unwrap_or(false);
            f.power_fx_version = match m.get("powerFxVersion") {
                Some(Value::String(s)) => Some(s.clone()),
                Some(Value::Number(n)) => Some(n.to_string()),
                _ => None,
            };
        }
        out.push(f);
    }
    out.sort_by(|a, b| culture_cmp(&a.display_name(), &b.display_name()));
    out
}

// ───────────────────────────── Robin script ─────────────────────────────

fn re(p: &str) -> Regex {
    Regex::new(p).unwrap()
}

pub fn is_action_line(l: &str) -> bool {
    l.starts_with("SET ")
        || l.starts_with("WAIT ")
        || l.starts_with("CALL ")
        || l == "EXIT FUNCTION"
        || l.starts_with("Variables.")
        || module_action_re().is_match(l)
}

fn module_action_re() -> &'static Regex {
    static R: std::sync::OnceLock<Regex> = std::sync::OnceLock::new();
    R.get_or_init(|| re(r"^[A-Za-z]+\.[A-Za-z]"))
}

enum Scope {
    Main,
    Sub(usize),
}

struct Cur<'a> {
    flow: &'a mut DesktopFlow,
    scope: Scope,
}

impl Cur<'_> {
    fn steps(&mut self) -> &mut Vec<ActionStep> {
        match self.scope {
            Scope::Main => &mut self.flow.action_steps,
            Scope::Sub(i) => &mut self.flow.subflows[i].action_steps,
        }
    }
    fn vars(&mut self) -> &mut Vec<Variable> {
        match self.scope {
            Scope::Main => &mut self.flow.variables,
            Scope::Sub(i) => &mut self.flow.subflows[i].variables,
        }
    }
    fn blocks(&mut self) -> &mut Vec<ControlFlowBlock> {
        match self.scope {
            Scope::Main => &mut self.flow.control_flow_blocks,
            Scope::Sub(i) => &mut self.flow.subflows[i].control_flow_blocks,
        }
    }
}

fn step(
    order: usize,
    module: &str,
    action: &str,
    sub: &str,
    full: &str,
    raw: &str,
    level: usize,
) -> ActionStep {
    ActionStep {
        order,
        module_name: module.into(),
        action_name: action.into(),
        sub_action_name: sub.into(),
        full_action_name: full.into(),
        raw_script: raw.into(),
        nesting_level: level,
        ..Default::default()
    }
}

/// RobinScriptParser.ParseRobinScript
pub fn parse_robin_script(robin: &str, flow: &mut DesktopFlow) {
    if robin.is_empty() {
        return;
    }
    let script = robin
        .trim_matches('"')
        .replace("\\r\\n", "\n")
        .replace("\\n", "\n")
        .replace("\\t", "\t")
        .replace("\\'", "'")
        .replace("\\\\", "\\")
        .replace("&gt;", ">")
        .replace("&lt;", "<")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&amp;", "&");
    flow.robin_script = script.clone();

    let func_re = re(r"^FUNCTION\s+(\w+)(\s+GLOBAL)?");
    let mut order = 0usize;
    let mut level = 0usize;
    let mut sensitive: Vec<String> = Vec::new();
    let mut sub_script: Option<String> = None;
    let mut cur = Cur {
        flow,
        scope: Scope::Main,
    };

    for (i, raw) in script.split('\n').enumerate() {
        let raw_line = raw.trim_end_matches('\r');
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with("FUNCTION ")
            && let Some(c) = func_re.captures(line)
        {
            cur.flow.subflows.push(Subflow {
                name: c[1].to_string(),
                is_global: c.get(2).is_some(),
                ..Default::default()
            });
            cur.scope = Scope::Sub(cur.flow.subflows.len() - 1);
            sub_script = Some(String::new());
            order = 0;
            level = 0;
            continue;
        }
        if line == "END FUNCTION" {
            if let Scope::Sub(si) = cur.scope {
                cur.flow.subflows[si].robin_script = sub_script.take().unwrap_or_default();
                cur.scope = Scope::Main;
                order = cur.flow.action_steps.len();
                level = 0;
            }
            continue;
        }
        if let Some(s) = sub_script.as_mut() {
            s.push_str(raw_line);
            s.push_str("\r\n");
        }
        if line == "EXIT FUNCTION" {
            order += 1;
            let s = step(
                order,
                "Flow",
                "ExitFunction",
                "",
                "EXIT FUNCTION",
                line,
                level,
            );
            cur.steps().push(s);
            continue;
        }
        if line.starts_with("@@") {
            if let Some(ci) = line.find(':').filter(|ci| *ci > 2) {
                let key = line[2..ci].trim().to_string();
                let value = line[ci + 1..].trim().trim_matches('\'').to_string();
                match cur
                    .flow
                    .connection_strings
                    .iter_mut()
                    .find(|(k, _)| *k == key)
                {
                    Some(e) => e.1 = value,
                    None => cur.flow.connection_strings.push((key, value)),
                }
            }
            continue;
        }
        if line.starts_with("@SENSITIVE:") {
            if let Some(c) = re(r"\[(.+?)\]").captures(line) {
                for v in c[1].split(',') {
                    let v = v.trim();
                    if !v.is_empty() {
                        sensitive.push(v.to_string());
                    }
                }
            }
            continue;
        }
        if line.starts_with("@OUTPUT ") || line.starts_with("@INPUT ") {
            let output = line.starts_with("@OUTPUT ");
            let pat = if output {
                r"@OUTPUT\s+(\w+)\s*:\s*\{(.+)\}"
            } else {
                r"@INPUT\s+(\w+)\s*:\s*\{(.+)\}"
            };
            if let Some(c) = re(pat).captures(line) {
                let name = c[1].to_string();
                let ty = json_prop(&c[2], "Type");
                let vars = cur.vars();
                match vars.iter_mut().find(|v| v.name == name) {
                    Some(v) => {
                        if output {
                            v.is_output = true;
                        } else {
                            v.is_input = true;
                        }
                        if !ty.is_empty() {
                            v.var_type = Some(ty);
                        }
                    }
                    None => vars.push(Variable {
                        name,
                        var_type: Some(ty),
                        is_output: output,
                        is_input: !output,
                        ..Default::default()
                    }),
                }
            }
            continue;
        }
        if line.starts_with("IMPORT ") {
            if let Some(c) = re(r"IMPORT\s+'(.+?)'\s+AS\s+(\w+)").captures(line) {
                cur.flow.imports.push((c[1].to_string(), c[2].to_string()));
            }
            continue;
        }
        if line.starts_with('#') {
            continue;
        }
        if line == "END" {
            level = level.saturating_sub(1);
            continue;
        }
        if let Some(rest) = line.strip_prefix("LOOP ") {
            let b = ControlFlowBlock {
                block_type: "LOOP".into(),
                condition: Some(rest.trim().to_string()),
                start_line: i,
                nesting_level: level,
            };
            cur.blocks().push(b);
            level += 1;
            continue;
        }
        if let Some(rest) = line.strip_prefix("IF ") {
            let b = ControlFlowBlock {
                block_type: "IF".into(),
                condition: Some(rest.trim_end().to_string()),
                start_line: i,
                nesting_level: level,
            };
            cur.blocks().push(b);
            level += 1;
            continue;
        }
        if line == "ELSE" {
            let b = ControlFlowBlock {
                block_type: "ELSE".into(),
                condition: None,
                start_line: i,
                nesting_level: level.saturating_sub(1),
            };
            cur.blocks().push(b);
            continue;
        }
        if let Some(rest) = line.strip_prefix("ON ERROR") {
            let b = ControlFlowBlock {
                block_type: "ON ERROR".into(),
                condition: Some(rest.trim().to_string()),
                start_line: i,
                nesting_level: level,
            };
            cur.blocks().push(b);
            level += 1;
            continue;
        }
        if line.starts_with("LABEL ") || line.starts_with("GOTO ") {
            continue;
        }
        if let Some(rest) = line.strip_prefix("WAIT ") {
            order += 1;
            let mut s = step(order, "System", "Wait", "", "WAIT", line, level);
            s.parameters
                .push(("Duration".into(), rest.trim().to_string()));
            cur.steps().push(s);
            continue;
        }
        if line.starts_with("SET ") {
            order += 1;
            if let Some(c) = re(r"SET\s+(\w+)\s+TO\s+(.+)").captures(line) {
                let name = c[1].to_string();
                let value = c[2].to_string();
                let mut s = step(
                    order,
                    "Variables",
                    "Set",
                    &name,
                    &format!("SET {name}"),
                    line,
                    level,
                );
                s.output_variables.push(name.clone());
                cur.steps().push(s);
                let vars = cur.vars();
                if !vars.iter().any(|v| v.name == name) {
                    vars.push(Variable {
                        name,
                        initial_value: Some(value),
                        ..Default::default()
                    });
                }
            }
            continue;
        }
        if let Some(rest) = line.strip_prefix("CALL ") {
            order += 1;
            let s = step(order, "Flow", "Call", rest.trim(), line, line, level);
            cur.steps().push(s);
            continue;
        }
        let active = line.strip_prefix("DISABLE ").unwrap_or(line);
        if module_action_re().is_match(active) || active.starts_with("Variables.") {
            order += 1;
            let s = parse_module_action(active, order, level, cur.vars());
            cur.steps().push(s);
            continue;
        }
    }

    let flow = cur.flow;
    let is_sensitive = |n: &str| sensitive.iter().any(|s| s.eq_ignore_ascii_case(n));
    for v in flow.variables.iter_mut() {
        if is_sensitive(&v.name) {
            v.is_sensitive = true;
        }
    }
    for sf in flow.subflows.iter_mut() {
        for v in sf.variables.iter_mut() {
            if is_sensitive(&v.name) {
                v.is_sensitive = true;
            }
        }
    }
    // Module names used by the action steps (HashSet order: first use).
    let mut names: Vec<String> = Vec::new();
    let all = flow
        .action_steps
        .iter()
        .chain(flow.subflows.iter().flat_map(|s| s.action_steps.iter()));
    for a in all {
        let m = &a.module_name;
        if !m.is_empty()
            && m != "System"
            && m != "Flow"
            && !names.iter().any(|n| n.eq_ignore_ascii_case(m))
        {
            names.push(m.clone());
        }
    }
    for n in names {
        if !flow.modules.iter().any(|m| m.name.eq_ignore_ascii_case(&n)) {
            flow.modules.push(ModuleReference {
                name: n,
                ..Default::default()
            });
        }
    }
}

fn json_prop(fragment: &str, name: &str) -> String {
    re(&format!("'{}':\\s*'([^']*)'", regex::escape(name)))
        .captures(fragment)
        .map(|c| c[1].to_string())
        .unwrap_or_default()
}

fn parse_module_action(
    line: &str,
    order: usize,
    level: usize,
    vars: &mut Vec<Variable>,
) -> ActionStep {
    let (action_part, params) = match line.split_once(' ') {
        Some((a, p)) => (a, p),
        None => (line, ""),
    };
    let seg: Vec<&str> = action_part.split('.').collect();
    let mut s = step(
        order,
        seg.first().copied().unwrap_or(""),
        seg.get(1).copied().unwrap_or(""),
        seg.get(2).copied().unwrap_or(""),
        action_part,
        line,
        level,
    );
    for c in re(r"(\w+)=>\s*(\w+)").captures_iter(params) {
        let out = c[2].to_string();
        s.output_variables.push(out.clone());
        if !vars.iter().any(|v| v.name == out) {
            vars.push(Variable {
                name: out,
                ..Default::default()
            });
        }
    }
    parse_parameters(params, &mut s);
    s
}

fn skip_block(text: &[char], start: usize, open: char, close: char) -> usize {
    let mut depth = 0i32;
    for (i, &c) in text.iter().enumerate().skip(start) {
        if c == open {
            depth += 1;
        } else if c == close {
            depth -= 1;
            if depth == 0 {
                return i + 1;
            }
        }
    }
    text.len()
}

fn parse_parameters(params: &str, s: &mut ActionStep) {
    if params.trim().is_empty() {
        return;
    }
    let cleaned = re(r"\w+=>\s*\w+")
        .replace_all(params, " ")
        .trim()
        .to_string();
    if cleaned.trim().is_empty() {
        return;
    }
    let ch: Vec<char> = cleaned.chars().collect();
    let substr = |a: usize| -> String { ch[a..].iter().collect() };
    let key_re = re(r"^(\w+):\s*");
    let next_key_re = re(r"^\s+(\w+):\s");
    let mut i = 0usize;
    let mut key: Option<String> = None;
    let mut value_start = 0usize;
    let save = |s: &mut ActionStep, k: &str, v: String| {
        if !s.parameters.iter().any(|(pk, _)| pk == k) {
            s.parameters.push((k.to_string(), v));
        }
    };
    while i < ch.len() {
        if key.is_none() {
            let rest = substr(i);
            if let Some(m) = key_re.captures(&rest) {
                key = Some(m[1].to_string());
                i += m[0].chars().count();
                value_start = i;
                continue;
            }
            i += 1;
            continue;
        }
        if i + 3 <= ch.len() && substr(i).starts_with("$'''") {
            let from = i + 4;
            if from <= ch.len() {
                let rest: String = ch[from..].iter().collect();
                if let Some(e) = rest.find("'''") {
                    i = from + rest[..e].chars().count() + 3;
                    continue;
                }
            }
        }
        if ch[i] == '[' {
            i = skip_block(&ch, i, '[', ']');
            continue;
        }
        if ch[i] == '{' {
            i = skip_block(&ch, i, '{', '}');
            continue;
        }
        if ch[i] == ' ' && next_key_re.is_match(&substr(i)) {
            let v: String = ch[value_start..i].iter().collect();
            save(s, key.as_deref().unwrap(), v.trim().to_string());
            key = None;
            continue;
        }
        i += 1;
    }
    if let Some(k) = key {
        let v: String = ch[value_start.min(ch.len())..].iter().collect();
        save(s, &k, v.trim().to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCRIPT: &str = "@@copilotGeneratedAction: 'False'\\r\\nIMPORT 'controlRepo.appmask' AS appmask\\r\\n@SENSITIVE: [Password]\\r\\n@INPUT InputFile : { 'Description': '', 'FriendlyName': 'InputFile', 'Type': 'String' }\\r\\nSET Password TO $'''secret'''\\r\\nExcel.LaunchExcel.LaunchAndOpenUnderExistingProcess Path: $'''C:\\\\\\\\data\\\\\\\\in put.xlsx''' Visible: True ReadOnly: False Instance=> ExcelInstance\\r\\nLOOP LoopIndex FROM 1 TO 10 STEP 1\\r\\n    IF LoopIndex = 5 THEN\\r\\n        Display.ShowMessageDialog.ShowMessage Title: $'''Half''' Message: $'''Half way: done''' Icon: Display.Icon.None ButtonPressed=> Button\\r\\n    ELSE\\r\\n        WAIT 1\\r\\n    END\\r\\nEND\\r\\nCALL Cleanup\\r\\nFUNCTION Cleanup GLOBAL\\r\\nExcel.CloseExcel.Close Instance: ExcelInstance\\r\\nEXIT FUNCTION\\r\\nEND FUNCTION\\r\\n";

    #[test]
    fn parses_robin_script() {
        let mut f = DesktopFlow::default();
        parse_robin_script(&format!("\"{SCRIPT}\""), &mut f);
        let names: Vec<&str> = f
            .action_steps
            .iter()
            .map(|s| s.full_action_name.as_str())
            .collect();
        assert_eq!(
            names,
            [
                "SET Password",
                "Excel.LaunchExcel.LaunchAndOpenUnderExistingProcess",
                "Display.ShowMessageDialog.ShowMessage",
                "WAIT",
                "CALL Cleanup"
            ]
        );
        let excel = &f.action_steps[1];
        assert_eq!(
            excel.parameters,
            [
                (
                    "Path".to_string(),
                    "$'''C:\\\\data\\\\in put.xlsx'''".to_string()
                ),
                ("Visible".to_string(), "True".to_string()),
                ("ReadOnly".to_string(), "False".to_string())
            ]
        );
        assert_eq!(excel.output_variables, ["ExcelInstance"]);
        let msg = &f.action_steps[2];
        assert_eq!(msg.nesting_level, 2);
        assert_eq!(msg.parameters[1].1, "$'''Half way: done'''");
        assert_eq!(f.control_flow_blocks.len(), 3);
        assert_eq!(f.control_flow_blocks[2].block_type, "ELSE");
        assert_eq!(f.control_flow_blocks[2].nesting_level, 1);
        assert_eq!(f.subflows.len(), 1);
        assert!(f.subflows[0].is_global);
        assert_eq!(f.subflows[0].action_steps.len(), 2);
        assert_eq!(
            f.subflows[0].action_steps[1].full_action_name,
            "EXIT FUNCTION"
        );
        let pw = f.variables.iter().find(|v| v.name == "Password").unwrap();
        assert!(pw.is_sensitive);
        let input = f.variables.iter().find(|v| v.name == "InputFile").unwrap();
        assert!(input.is_input);
        assert_eq!(input.var_type.as_deref(), Some("String"));
        let mods: Vec<&str> = f.modules.iter().map(|m| m.name.as_str()).collect();
        assert_eq!(mods, ["Variables", "Excel", "Display"]);
        assert_eq!(f.imports.len(), 1);
        assert_eq!(f.connection_strings[0].0, "copilotGeneratedAction");
    }
}
