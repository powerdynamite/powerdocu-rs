//! Port of AppEntity.cs, ControlEntity.cs, AppParser.cs and
//! TableDefinitionHelper.cs: canvas apps (.msapp).

use std::collections::BTreeMap;
use std::io::{Cursor, Read};

use anyhow::{Context as _, Result};
use serde_json::Value;

use super::expression::{Expression, Operand, jvalue_to_string};
use crate::common::powerfx;

#[derive(Debug, Clone, Default)]
pub struct Rule {
    pub property: String,
    pub category: String,
    pub invariant_script: String,
    pub rule_provider_type: String,
}

#[derive(Debug, Clone, Default)]
pub struct Control {
    pub name: String,
    pub kind: String,
    pub properties: Vec<Expression>,
    pub children: Vec<usize>,
    pub rules: Vec<Rule>,
    pub parent: Option<usize>,
}

#[derive(Debug, Clone, Default)]
pub struct DataSource {
    pub name: String,
    pub kind: String,
    pub properties: Vec<Expression>,
}

impl DataSource {
    fn prop(&self, op: &str) -> Option<&Expression> {
        self.properties.iter().find(|p| p.operator == op)
    }
    pub fn is_sample(&self) -> bool {
        self.prop("IsSampleData")
            .and_then(|e| e.operands.first())
            .and_then(Operand::as_str)
            == Some("True")
    }
    pub fn is_auxiliary(&self) -> bool {
        let n = self.name.to_lowercase();
        if n.is_empty() {
            return false;
        }
        (n.starts_with("default.cds_") && n.ends_with("_views"))
            || n.ends_with("_statecode")
            || n.ends_with("_statuscode")
    }
    pub fn table_definition(&self) -> Option<TableDefinitionInfo> {
        self.prop("TableDefinition")
            .and_then(TableDefinitionInfo::parse)
    }
    pub fn is_standard_dataverse_table(&self) -> bool {
        self.table_definition()
            .and_then(|t| t.logical_name)
            .map(|l| {
                ["systemuser", "team", "businessunit", "role"]
                    .iter()
                    .any(|s| s.eq_ignore_ascii_case(&l))
            })
            .unwrap_or(false)
    }
    /// IsFlowDataSource
    pub fn is_flow(&self) -> bool {
        self.properties
            .iter()
            .find(|p| p.operator.eq_ignore_ascii_case("ApiId"))
            .and_then(|e| e.operands.first())
            .and_then(Operand::as_str)
            .map(|v| v.to_lowercase().contains("logicflows"))
            .unwrap_or(false)
    }
}

#[derive(Debug, Clone, Default)]
pub struct Resource {
    pub name: String,
    pub content: String,
    pub kind: String,
    pub properties: Vec<Expression>,
}

impl Resource {
    pub fn is_sample(&self) -> bool {
        self.properties
            .iter()
            .find(|p| p.operator == "IsSampleData")
            .and_then(|e| e.operands.first())
            .and_then(Operand::as_str)
            == Some("True")
    }
}

#[derive(Debug, Clone, Default)]
pub struct App {
    pub id: String,
    pub name: String,
    /// All controls; `top` are the top-level controls (one per Controls/*.json file).
    pub controls: Vec<Control>,
    pub top: Vec<usize>,
    pub properties: Vec<Expression>,
    pub data_sources: Vec<DataSource>,
    pub resources: Vec<Resource>,
    pub global_variables: Vec<String>,
    pub context_variables: Vec<String>,
    pub collections: Vec<String>,
    /// Variable or collection -> (control, rule property)
    pub references: Vec<(String, Vec<(usize, String)>)>,
    /// Control -> navigation targets
    pub screen_navigations: Vec<(usize, Vec<String>)>,
    pub resource_streams: Vec<(String, Vec<u8>)>,
}

impl App {
    /// ControlEntity.Screen()
    pub fn screen_of(&self, mut c: usize) -> Option<usize> {
        loop {
            if self.controls[c].kind == "screen" {
                return Some(c);
            }
            c = self.controls[c].parent?;
        }
    }
    /// getAllChildControls (depth first)
    pub fn all_children(&self, c: usize) -> Vec<usize> {
        let mut out = Vec::new();
        for &ch in &self.controls[c].children {
            out.push(ch);
            out.extend(self.all_children(ch));
        }
        out
    }
    pub fn resource_stream(&self, name: &str) -> Option<&[u8]> {
        self.resource_streams
            .iter()
            .find(|r| r.0 == name)
            .map(|r| r.1.as_slice())
    }
    pub fn references_of(&self, var: &str) -> Option<&Vec<(usize, String)>> {
        self.references.iter().find(|r| r.0 == var).map(|r| &r.1)
    }
}

fn add_unique(v: &mut Vec<String>, s: String) {
    if !v.contains(&s) {
        v.push(s);
    }
}

/// The files of a .msapp package (paths with '/' or '\', case-insensitive).
struct MsApp {
    files: BTreeMap<String, Vec<u8>>,
}

impl MsApp {
    fn open(bytes: &[u8]) -> Result<Self> {
        let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).context("not a .msapp file")?;
        let mut files = BTreeMap::new();
        for i in 0..zip.len() {
            let mut f = zip.by_index(i)?;
            if f.is_dir() {
                continue;
            }
            let mut data = Vec::new();
            f.read_to_end(&mut data)?;
            files.insert(f.name().replace('\\', "/"), data);
        }
        Ok(MsApp { files })
    }
    fn get(&self, path: &str) -> Option<&[u8]> {
        let p = path.replace('\\', "/").to_lowercase();
        self.files
            .iter()
            .find(|(k, _)| k.to_lowercase() == p)
            .map(|(_, v)| v.as_slice())
    }
    fn json(&self, path: &str) -> Option<Value> {
        let b = self.get(path)?;
        let s = crate::common::source::bytes_to_string(b);
        serde_json::from_str(&s).ok()
    }
}

struct Parser {
    app: App,
}

impl Parser {
    fn parse_control(&mut self, obj: &serde_json::Map<String, Value>) -> usize {
        let idx = self.app.controls.len();
        self.app.controls.push(Control::default());
        for (name, value) in obj {
            match name.as_str() {
                "Children" => {
                    if let Some(arr) = value.as_array() {
                        for child in arr {
                            if let Some(o) = child.as_object() {
                                let c = self.parse_control(o);
                                self.app.controls[idx].children.push(c);
                                self.app.controls[c].parent = Some(idx);
                            }
                        }
                    }
                }
                "Rules" => {
                    if let Some(arr) = value.as_array() {
                        for r in arr.iter().filter_map(Value::as_object) {
                            let mut rule = Rule::default();
                            for (k, v) in r {
                                match k.as_str() {
                                    "Property" => rule.property = jvalue_to_string(v),
                                    "Category" => rule.category = jvalue_to_string(v),
                                    "RuleProviderType" => {
                                        rule.rule_provider_type = jvalue_to_string(v)
                                    }
                                    "InvariantScript" => {
                                        rule.invariant_script = jvalue_to_string(v);
                                        self.check_for_variables(
                                            idx,
                                            &rule.invariant_script.clone(),
                                        );
                                    }
                                    _ => {}
                                }
                            }
                            self.app.controls[idx].rules.push(rule);
                        }
                    }
                }
                _ => {
                    if name == "Name" {
                        self.app.controls[idx].name = jvalue_to_string(value);
                    }
                    self.app.controls[idx]
                        .properties
                        .push(Expression::parse(name, value));
                }
            }
        }
        let c = &self.app.controls[idx];
        let template = c.properties.iter().find(|e| e.operator == "Template");
        let tval = |key: &str| -> String {
            template
                .and_then(|t| t.child(key))
                .and_then(|e| e.operands.first())
                .map(Operand::display)
                .unwrap_or_default()
        };
        let mut kind = tval("Name");
        if kind == "groupContainer" {
            kind = c
                .properties
                .iter()
                .find(|e| e.operator == "VariantName")
                .and_then(|e| e.operands.first())
                .map(Operand::display)
                .unwrap_or_default();
        }
        if tval("Id") == "http://microsoft.com/appmagic/Component" {
            kind = "component".into();
        }
        self.app.controls[idx].kind = kind;
        idx
    }

    fn check_for_variables(&mut self, control: usize, input: &str) {
        if input.trim().replace(',', "").parse::<f64>().is_ok() {
            return;
        }
        let info = powerfx::analyze(input);
        for v in info.global_variables {
            add_unique(&mut self.app.global_variables, v);
        }
        for v in info.context_variables {
            add_unique(&mut self.app.context_variables, v);
        }
        for v in info.collections {
            add_unique(&mut self.app.collections, v);
        }
        for t in info.navigation_targets {
            match self
                .app
                .screen_navigations
                .iter_mut()
                .find(|n| n.0 == control)
            {
                Some(n) => n.1.push(t),
                None => self.app.screen_navigations.push((control, vec![t])),
            }
        }
    }

    fn check_variable_usage(&mut self, c: usize) {
        let rules = self.app.controls[c].rules.clone();
        for rule in rules {
            for ident in powerfx::identifiers(&rule.invariant_script) {
                if self.app.global_variables.contains(&ident)
                    || self.app.context_variables.contains(&ident)
                    || self.app.collections.contains(&ident)
                {
                    let entry = (c, rule.property.clone());
                    match self.app.references.iter_mut().find(|r| r.0 == ident) {
                        Some(r) => r.1.push(entry),
                        None => self.app.references.push((ident, vec![entry])),
                    }
                }
            }
        }
        for ch in self.app.controls[c].children.clone() {
            self.check_variable_usage(ch);
        }
    }
}

/// AppParser for one .msapp file.
pub fn parse_msapp(bytes: &[u8]) -> Result<App> {
    let pkg = MsApp::open(bytes)?;
    let mut p = Parser {
        app: App::default(),
    };

    // parseAppProperties
    for file in [
        "Resources/PublishInfo.json",
        "Header.json",
        "Properties.json",
    ] {
        let Some(Value::Object(m)) = pkg.json(file) else {
            continue;
        };
        for (k, v) in &m {
            p.app.properties.push(Expression::parse(k, v));
            match k.as_str() {
                "AppName" => p.app.name = jvalue_to_string(v),
                "ID" => p.app.id = jvalue_to_string(v),
                "LogoFileName" => {
                    let logo = jvalue_to_string(v);
                    if !logo.is_empty()
                        && let Some(data) = pkg.get(&format!("Resources/{logo}"))
                    {
                        p.app.resource_streams.push((logo, data.to_vec()));
                    }
                }
                _ => {}
            }
        }
    }

    // parseAppControls
    let control_files: Vec<String> = pkg
        .files
        .keys()
        .filter(|k| {
            let l = k.to_lowercase();
            l.starts_with("controls") && l.ends_with(".json")
        })
        .cloned()
        .collect();
    let mut ordered = control_files;
    // Keep the order of the package (Controls/1.json, Controls/3.json, ...): by number if possible.
    ordered.sort_by_key(|k| {
        let n = k
            .rsplit('/')
            .next()
            .unwrap_or("")
            .trim_end_matches(".json")
            .parse::<u64>()
            .unwrap_or(u64::MAX);
        (n, k.clone())
    });
    for f in ordered {
        if let Some(Value::Object(m)) = pkg.json(&f)
            && let Some(Value::Object(top)) = m.get("TopParent")
        {
            let c = p.parse_control(top);
            p.app.top.push(c);
        }
    }
    for c in p.app.top.clone() {
        p.check_variable_usage(c);
    }

    // parseAppDataSources
    if let Some(v) = pkg.json("References/DataSources.json")
        && let Some(arr) = v.get("DataSources").and_then(Value::as_array)
    {
        for d in arr.iter().filter_map(Value::as_object) {
            let mut ds = DataSource::default();
            for (k, v) in d {
                match k.as_str() {
                    "Name" => ds.name = jvalue_to_string(v),
                    "Type" => ds.kind = jvalue_to_string(v),
                    _ => ds.properties.push(Expression::parse(k, v)),
                }
            }
            p.app.data_sources.push(ds);
        }
    }

    // parseAppResources
    const EXT: &[&str] = &["jpg", "jpeg", "gif", "png", "bmp", "tif", "tiff", "svg"];
    if let Some(v) = pkg.json("References/Resources.json")
        && let Some(arr) = v.get("Resources").and_then(Value::as_array)
    {
        for r in arr.iter().filter_map(Value::as_object) {
            let mut res = Resource::default();
            let mut path = String::new();
            for (k, v) in r {
                match k.as_str() {
                    "Name" => res.name = jvalue_to_string(v),
                    "Content" => res.content = jvalue_to_string(v),
                    "ResourceKind" => res.kind = jvalue_to_string(v),
                    "Path" => path = jvalue_to_string(v),
                    _ => res.properties.push(Expression::parse(k, v)),
                }
            }
            if res.kind == "LocalFile" {
                let ext = path.rsplit('.').next().unwrap_or("").to_lowercase();
                if EXT.contains(&ext.as_str())
                    && let Some(data) = pkg.get(&path)
                    && !p.app.resource_streams.iter().any(|s| s.0 == res.name)
                {
                    p.app
                        .resource_streams
                        .push((res.name.clone(), data.to_vec()));
                }
            }
            p.app.resources.push(res);
        }
    }
    Ok(p.app)
}

// ---------------------------------------------------------------------------
// TableDefinitionHelper
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Default)]
pub struct TableDefinitionInfo {
    pub table_name: Option<String>,
    pub logical_name: Option<String>,
    pub entity_set_name: Option<String>,
    pub display_name: Option<String>,
    pub primary_id_attribute: Option<String>,
    pub primary_name_attribute: Option<String>,
    pub ownership_type: Option<String>,
    /// (Name, PrivilegeType)
    pub privileges: Vec<(String, String)>,
}

fn map_ownership(o: Option<String>) -> Option<String> {
    o.map(|s| match s.as_str() {
        "UserOwned" => "User or Team".into(),
        "OrgOwned" => "Organization".into(),
        _ => s,
    })
}

impl TableDefinitionInfo {
    pub fn parse(e: &Expression) -> Option<Self> {
        if e.operator != "TableDefinition" {
            return None;
        }
        if let Some(Operand::Str(json)) = e.operands.first() {
            return Self::from_json(json);
        }
        let mut info = TableDefinitionInfo {
            table_name: e.child_str("TableName").map(str::to_string),
            ..Default::default()
        };
        if let Some(em) = e.child("EntityMetadata") {
            let s = |k: &str| em.child_str(k).map(str::to_string);
            info.logical_name = s("LogicalName");
            info.entity_set_name = s("EntitySetName");
            info.primary_id_attribute = s("PrimaryIdAttribute");
            info.primary_name_attribute = s("PrimaryNameAttribute");
            info.ownership_type = map_ownership(s("OwnershipType"));
            if let Some(pe) = em.child("Privileges") {
                for op in &pe.operands {
                    match op {
                        Operand::List(items) => {
                            for item in items {
                                if let Operand::List(inner) = item {
                                    let (mut name, mut ty) = (None, None);
                                    for x in inner {
                                        if let Operand::Expr(x) = x {
                                            if x.operator == "Name" && !x.operands.is_empty() {
                                                name = x.operands.first().map(Operand::display);
                                            }
                                            if x.operator == "PrivilegeType"
                                                && !x.operands.is_empty()
                                            {
                                                ty = x.operands.first().map(Operand::display);
                                            }
                                        }
                                    }
                                    if let Some(n) = name {
                                        info.privileges.push((n, ty.unwrap_or_default()));
                                    }
                                }
                            }
                        }
                        Operand::Expr(x) => {
                            if let Some(n) = x.child_str("Name") {
                                info.privileges.push((
                                    n.to_string(),
                                    x.child_str("PrivilegeType").unwrap_or("").to_string(),
                                ));
                            }
                        }
                        _ => {}
                    }
                }
            }
            info.display_name = em
                .child("DisplayCollectionName")
                .and_then(|d| d.child("LocalizedLabels"))
                .and_then(|l| {
                    for op in &l.operands {
                        match op {
                            Operand::List(items) => {
                                for item in items {
                                    match item {
                                        Operand::List(inner) => {
                                            let mut label = None;
                                            for x in inner {
                                                if let Operand::Expr(x) = x
                                                    && x.operator == "Label"
                                                    && let Some(o) = x.operands.first()
                                                {
                                                    label = Some(o.display());
                                                }
                                            }
                                            if label.is_some() {
                                                return label;
                                            }
                                        }
                                        Operand::Expr(x) if x.operator == "Label" => {
                                            return x.operands.first().map(Operand::display);
                                        }
                                        _ => {}
                                    }
                                }
                            }
                            Operand::Expr(x) => {
                                if let Some(l) = x.child("Label").and_then(|l| l.operands.first()) {
                                    return Some(l.display());
                                }
                            }
                            _ => {}
                        }
                    }
                    None
                });
        }
        Some(info)
    }

    fn from_json(json: &str) -> Option<Self> {
        let v: Value = serde_json::from_str(json).ok()?;
        let st = |v: &Value, k: &str| v.get(k).and_then(Value::as_str).map(str::to_string);
        let mut info = TableDefinitionInfo {
            table_name: st(&v, "TableName"),
            ..Default::default()
        };
        let em = match v.get("EntityMetadata") {
            Some(Value::Object(_)) => v.get("EntityMetadata").cloned(),
            Some(Value::String(s)) => serde_json::from_str::<Value>(s).ok(),
            Some(other) => serde_json::from_str::<Value>(&other.to_string()).ok(),
            None => None,
        };
        if let Some(em) = em.filter(Value::is_object) {
            info.logical_name = st(&em, "LogicalName");
            info.entity_set_name = st(&em, "EntitySetName");
            info.primary_id_attribute = st(&em, "PrimaryIdAttribute");
            info.primary_name_attribute = st(&em, "PrimaryNameAttribute");
            info.ownership_type = map_ownership(st(&em, "OwnershipType"));
            if let Some(a) = em.get("Privileges").and_then(Value::as_array) {
                for p in a {
                    let val = |k: &str| match p.get(k) {
                        Some(Value::String(s)) => Some(s.clone()),
                        Some(Value::Null) | None => None,
                        Some(o) => Some(o.to_string()),
                    };
                    if let Some(n) = val("Name") {
                        info.privileges
                            .push((n, val("PrivilegeType").unwrap_or_default()));
                    }
                }
            }
            info.display_name = em
                .get("DisplayCollectionName")
                .and_then(|d| d.get("LocalizedLabels"))
                .and_then(Value::as_array)
                .and_then(|a| a.first())
                .and_then(|l| st(l, "Label"));
        }
        Some(info)
    }

    /// GetSummaryProperties
    pub fn summary(&self) -> Vec<(&'static str, String)> {
        let mut out = Vec::new();
        for (k, v) in [
            ("Table Name", &self.table_name),
            ("Logical Name", &self.logical_name),
            ("Entity Set Name", &self.entity_set_name),
            ("Display Name", &self.display_name),
            ("Primary ID Attribute", &self.primary_id_attribute),
            ("Primary Name Attribute", &self.primary_name_attribute),
            ("Ownership Type", &self.ownership_type),
        ] {
            if let Some(v) = v.as_ref().filter(|v| !v.is_empty()) {
                out.push((k, v.clone()));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_sample_msapps() {
        let Ok(dir) = std::env::var("PDRS_MSAPP_DIR") else {
            return;
        };
        for e in walk(std::path::Path::new(&dir)) {
            let bytes = std::fs::read(&e).unwrap();
            let app = parse_msapp(&bytes).unwrap();
            let screens = app
                .top
                .iter()
                .filter(|&&c| app.controls[c].kind == "screen")
                .count();
            eprintln!(
                "{}: name={} controls={} screens={} ds={} res={} gv={} cv={} coll={} nav={}",
                e.display(),
                app.name,
                app.controls.len(),
                screens,
                app.data_sources.len(),
                app.resources.len(),
                app.global_variables.len(),
                app.context_variables.len(),
                app.collections.len(),
                app.screen_navigations.len()
            );
        }
    }

    fn walk(p: &std::path::Path) -> Vec<std::path::PathBuf> {
        let mut v = Vec::new();
        for e in std::fs::read_dir(p).unwrap().flatten() {
            let path = e.path();
            if path.is_dir() {
                v.extend(walk(&path));
            } else if path.extension().is_some_and(|x| x == "msapp") {
                v.push(path);
            }
        }
        v.sort();
        v
    }
}
