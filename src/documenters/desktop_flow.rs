//! Port of PowerDocu.DesktopFlowDocumenter (graphs, Markdown and HTML).

use std::path::{Path, PathBuf};

use anyhow::Result;

use super::writer::{W, md_solution_line, save_page, trow};
use crate::common::charset::get_safe_name;
use crate::common::release::timestamp_with_version;
use crate::context::Context;
use crate::doc::html::encode;
use crate::entities::desktop_flow::{
    ActionStep, ControlFlowBlock, DesktopFlow, Subflow, Variable, is_action_line,
};
use crate::entities::table::culture_cmp;
use crate::graph::Graph;

pub fn desktop_flow_folder(base: &Path, display_name: &str) -> PathBuf {
    let safe = get_safe_name(&format!("\\DesktopFlowDoc {display_name}\\"));
    base.join(safe.trim_matches('\\'))
}

pub fn write(ctx: &Context, flow: &DesktopFlow, base: &Path) -> Result<()> {
    let name = flow.display_name();
    let folder = desktop_flow_folder(base, &name);
    std::fs::create_dir_all(&folder)?;
    if !flow.action_steps.is_empty() {
        let g = GraphSource {
            display_name: name.clone(),
            start_label: format!("Desktop Flow: {name}"),
            file_prefix: "desktopflow".into(),
            steps: &flow.action_steps,
            blocks: &flow.control_flow_blocks,
            script: &flow.robin_script,
        };
        if let Err(e) = build_graph(&g, &folder, true) {
            eprintln!("  - Failed to create Desktop Flow graph for {name}: {e}");
        }
    }
    for sf in &flow.subflows {
        if sf.action_steps.is_empty() {
            continue;
        }
        let g = GraphSource {
            display_name: sf.name.clone(),
            start_label: format!(
                "Subflow: {}{}",
                sf.name,
                if sf.is_global { " (Global)" } else { "" }
            ),
            file_prefix: format!("desktopflow-subflow-{}", get_safe_name(&sf.name)),
            steps: &sf.action_steps,
            blocks: &sf.control_flow_blocks,
            script: &sf.robin_script,
        };
        if let Err(e) = build_graph(&g, &folder, true) {
            eprintln!(
                "  - Failed to create Desktop Flow graph for {}: {e}",
                sf.name
            );
        }
    }

    let filename = get_safe_name(&name);
    for html in [false, true] {
        if (html && !ctx.config.html()) || (!html && !ctx.config.markdown()) {
            continue;
        }
        let mut w = W::new(html);
        page(ctx, flow, &folder, &mut w);
        let mut nav: Vec<(String, String)> = vec![("Overview".into(), "#overview".into())];
        if folder.join("desktopflow-detailed.svg").exists() {
            nav.push(("Flow Diagram".into(), "#flow-diagram".into()));
        }
        nav.push(("Action Steps".into(), "#action-steps".into()));
        nav.push(("Variables".into(), "#variables".into()));
        if !flow.control_flow_blocks.is_empty() {
            nav.push(("Control Flow".into(), "#control-flow".into()));
        }
        if !flow.subflows.is_empty() {
            nav.push(("Subflows".into(), "#subflows".into()));
            for sf in &flow.subflows {
                nav.push((
                    format!("  {}", sf.name),
                    format!("#subflow-{}", sf.name.to_lowercase()),
                ));
            }
        }
        nav.push(("Modules".into(), "#modules".into()));
        nav.push(("Properties".into(), "#properties".into()));
        let nav_ref: Vec<(&str, &str)> =
            nav.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        save_page(
            w,
            ctx,
            &folder,
            &format!("desktopflow-{filename}"),
            &format!("Desktop Flow - {name}"),
            &name,
            &nav_ref,
        )?;
    }
    Ok(())
}

fn diagram(w: &mut W, alt: &str, file: &str) {
    if w.html {
        w.raw_html(&format!(
            "<p><a href=\"{}\" target=\"_blank\"><img src=\"{}\" alt=\"{}\" /></a></p>",
            encode(file),
            encode(file),
            encode(alt)
        ));
    } else {
        w.md.raw(format!("[![{alt}]({file})]({file})"), String::new());
    }
}

fn steps_table(w: &mut W, steps: &[ActionStep]) {
    let mut sorted: Vec<&ActionStep> = steps.iter().collect();
    sorted.sort_by_key(|s| s.order);
    let rows = sorted
        .iter()
        .map(|s| {
            let params = s
                .parameters
                .iter()
                .map(|(k, v)| format!("{k}: {v}"))
                .collect::<Vec<_>>()
                .join(", ");
            let action = if w.html {
                format!(
                    "{}{}",
                    "\u{00A0}".repeat(s.nesting_level * 4),
                    s.full_action_name
                )
            } else {
                s.full_action_name.clone()
            };
            trow(vec![
                s.order.to_string(),
                s.module_name.clone(),
                action,
                params,
                s.output_variables.join(", "),
            ])
        })
        .collect();
    w.table(
        &["#", "Module", "Action", "Parameters", "Output Variables"],
        rows,
    );
}

fn yes_blank(b: bool) -> String {
    if b { "Yes" } else { "" }.to_string()
}

fn variables_table(w: &mut W, vars: &[Variable]) {
    let mut sorted: Vec<&Variable> = vars.iter().collect();
    sorted.sort_by(|a, b| culture_cmp(&a.name, &b.name));
    let rows = sorted
        .iter()
        .map(|v| {
            trow(vec![
                v.name.clone(),
                v.var_type.clone().unwrap_or_default(),
                yes_blank(v.is_input),
                yes_blank(v.is_output),
                yes_blank(v.is_sensitive),
                v.initial_value.clone().unwrap_or_default(),
            ])
        })
        .collect();
    w.table(
        &[
            "Name",
            "Type",
            "Input",
            "Output",
            "Sensitive",
            "Initial Value",
        ],
        rows,
    );
}

fn blocks_table(w: &mut W, blocks: &[ControlFlowBlock]) {
    let rows = blocks
        .iter()
        .map(|b| {
            trow(vec![
                b.block_type.clone(),
                b.condition.clone().unwrap_or_default(),
                b.start_line.to_string(),
                b.nesting_level.to_string(),
            ])
        })
        .collect();
    w.table(&["Type", "Condition", "Line", "Nesting Level"], rows);
}

fn subflow_section(w: &mut W, sf: &Subflow, folder: &Path) {
    let title = format!("{}{}", sf.name, if sf.is_global { " (Global)" } else { "" });
    w.h(3, &title, &format!("subflow-{}", sf.name.to_lowercase()));
    let file = format!(
        "desktopflow-subflow-{}-detailed.svg",
        get_safe_name(&sf.name)
    );
    if folder.join(&file).exists() {
        diagram(w, &format!("Subflow Diagram: {}", sf.name), &file);
    }
    if !sf.action_steps.is_empty() {
        w.p(&format!("{} action step(s).", sf.action_steps.len()));
        steps_table(w, &sf.action_steps);
    }
    if !sf.variables.is_empty() {
        w.p(&format!("{} variable(s).", sf.variables.len()));
        variables_table(w, &sf.variables);
    }
    if !sf.control_flow_blocks.is_empty() {
        w.p(&format!(
            "{} control flow block(s).",
            sf.control_flow_blocks.len()
        ));
        blocks_table(w, &sf.control_flow_blocks);
    }
}

fn page(ctx: &Context, f: &DesktopFlow, folder: &Path, w: &mut W) {
    let name = f.display_name();
    w.h(1, &name, "overview");
    md_solution_line(w, ctx);
    let mut rows = vec![
        trow(vec!["Name".to_string(), name.clone()]),
        trow(vec!["State".to_string(), f.state_label().to_string()]),
        trow(vec![
            "Action Steps".to_string(),
            f.action_steps.len().to_string(),
        ]),
        trow(vec!["Variables".to_string(), f.variables.len().to_string()]),
        trow(vec![
            "Modules Used".to_string(),
            f.modules.len().to_string(),
        ]),
    ];
    if !f.subflows.is_empty() {
        rows.push(trow(vec![
            "Subflows".to_string(),
            f.subflows.len().to_string(),
        ]));
    }
    if f.power_fx_enabled {
        let v = match f.power_fx_version.as_deref().filter(|v| !v.is_empty()) {
            Some(v) => format!("Enabled (v{v})"),
            None => "Enabled".into(),
        };
        rows.push(trow(vec!["Power Fx".to_string(), v]));
    }
    if let Some(d) = f.description.as_ref().filter(|d| !d.is_empty()) {
        rows.push(trow(vec!["Description".to_string(), d.clone()]));
    }
    rows.push(trow(vec![
        "Documentation generated at".to_string(),
        timestamp_with_version(),
    ]));
    w.table(&["Property", "Value"], rows);

    if folder.join("desktopflow-detailed.svg").exists() {
        w.h(2, "Flow Diagram", "flow-diagram");
        diagram(w, "Desktop Flow Diagram", "desktopflow-detailed.svg");
    }

    w.h(2, "Action Steps", "action-steps");
    if f.action_steps.is_empty() {
        w.p("No action steps found.");
    } else {
        w.p(&format!(
            "This Desktop Flow has {} action step(s).",
            f.action_steps.len()
        ));
        steps_table(w, &f.action_steps);
    }

    w.h(2, "Variables", "variables");
    if f.variables.is_empty() {
        w.p("No variables found.");
    } else {
        w.p(&format!(
            "This Desktop Flow has {} variable(s).",
            f.variables.len()
        ));
        variables_table(w, &f.variables);
    }

    if !f.control_flow_blocks.is_empty() {
        w.h(2, "Control Flow", "control-flow");
        w.p(&format!(
            "This Desktop Flow has {} control flow block(s).",
            f.control_flow_blocks.len()
        ));
        blocks_table(w, &f.control_flow_blocks);
    }

    if !f.subflows.is_empty() {
        w.h(2, "Subflows", "subflows");
        w.p(&format!(
            "This Desktop Flow has {} subflow(s).",
            f.subflows.len()
        ));
        for sf in &f.subflows {
            subflow_section(w, sf, folder);
        }
    }

    w.h(2, "Modules", "modules");
    if f.modules.is_empty() {
        w.p("No modules referenced.");
    } else {
        w.p(&format!(
            "This Desktop Flow references {} module(s).",
            f.modules.len()
        ));
        let mut mods: Vec<_> = f.modules.iter().collect();
        mods.sort_by(|a, b| culture_cmp(&a.name, &b.name));
        let rows = mods
            .iter()
            .map(|m| {
                let n = f
                    .action_steps
                    .iter()
                    .filter(|a| a.module_name == m.name)
                    .count();
                trow(vec![
                    m.name.clone(),
                    m.assembly_name.clone(),
                    m.version.clone(),
                    n.to_string(),
                ])
            })
            .collect();
        w.table(&["Module", "Assembly", "Version", "Actions Used"], rows);
    }

    w.h(2, "Properties", "properties");
    let mut rows = vec![
        trow(vec!["ID".to_string(), f.id.clone()]),
        trow(vec![
            "Schema Version".to_string(),
            f.schema_version.clone().unwrap_or_default(),
        ]),
        trow(vec!["UI Flow Type".to_string(), f.ui_flow_type.to_string()]),
        trow(vec!["State".to_string(), f.state_label().to_string()]),
        trow(vec![
            "Is Customizable".to_string(),
            if f.is_customizable { "Yes" } else { "No" }.to_string(),
        ]),
    ];
    if let Some(v) = f.introduced_version.as_ref().filter(|v| !v.is_empty()) {
        rows.push(trow(vec!["Introduced Version".to_string(), v.clone()]));
    }
    if f.power_fx_enabled {
        rows.push(trow(vec![
            "Power Fx Version".to_string(),
            f.power_fx_version.clone().unwrap_or_default(),
        ]));
    }
    w.table(&["Property", "Value"], rows);
}

// ───────────────────────────── graph ─────────────────────────────

struct GraphSource<'a> {
    display_name: String,
    start_label: String,
    file_prefix: String,
    steps: &'a [ActionStep],
    blocks: &'a [ControlFlowBlock],
    script: &'a str,
}

enum TreeNode<'a> {
    Action(&'a ActionStep),
    Control {
        block: &'a ControlFlowBlock,
        children: Vec<TreeNode<'a>>,
        else_children: Vec<TreeNode<'a>>,
    },
}

/// GraphBuilder.reconstructTree: nest the action steps in their LOOP / IF /
/// ON ERROR blocks, using the script lines.
fn reconstruct_tree<'a>(src: &GraphSource<'a>) -> Vec<TreeNode<'a>> {
    if src.script.is_empty() || src.steps.is_empty() {
        return Vec::new();
    }
    let mut queue: Vec<&ActionStep> = src.steps.iter().collect();
    queue.sort_by_key(|s| s.order);
    let mut queue = queue.into_iter();
    let mut remaining = src.steps.len();

    // Path of open containers: (index in the parent list, in else branch?)
    let mut roots: Vec<TreeNode> = Vec::new();
    let mut path: Vec<(usize, bool)> = Vec::new();

    fn current<'b, 'a>(
        roots: &'b mut Vec<TreeNode<'a>>,
        path: &[(usize, bool)],
    ) -> &'b mut Vec<TreeNode<'a>> {
        let mut list = roots;
        for &(i, is_else) in path {
            match &mut list[i] {
                TreeNode::Control {
                    children,
                    else_children,
                    ..
                } => list = if is_else { else_children } else { children },
                TreeNode::Action(_) => unreachable!(),
            }
        }
        list
    }

    for (i, raw) in src.script.split('\n').enumerate() {
        let line = raw.trim_end_matches('\r').trim();
        if line.is_empty() {
            continue;
        }
        if line.starts_with('@')
            || line.starts_with("IMPORT ")
            || line.starts_with('#')
            || line.starts_with("LABEL ")
            || line.starts_with("GOTO ")
            || line.starts_with("FUNCTION ")
            || line == "END FUNCTION"
        {
            continue;
        }
        if line == "END" {
            path.pop();
            continue;
        }
        if line == "ELSE" {
            if let Some(&(idx, _)) = path.last() {
                // Only an IF container switches to its ELSE branch.
                let parent = current(&mut roots, &path[..path.len() - 1]);
                let is_if = matches!(&parent[idx], TreeNode::Control { block, .. } if block.block_type == "IF");
                if is_if && let Some(last) = path.last_mut() {
                    last.1 = true;
                }
            }
            continue;
        }
        if let Some(block) = src.blocks.iter().rev().find(|b| b.start_line == i) {
            let list = current(&mut roots, &path);
            list.push(TreeNode::Control {
                block,
                children: Vec::new(),
                else_children: Vec::new(),
            });
            let idx = list.len() - 1;
            path.push((idx, false));
            continue;
        }
        if remaining > 0 {
            let test = line.strip_prefix("DISABLE ").unwrap_or(line);
            if is_action_line(test)
                && let Some(step) = queue.next()
            {
                remaining -= 1;
                current(&mut roots, &path).push(TreeNode::Action(step));
            }
        }
    }
    roots
}

const TRIGGER: &str = "#0077ff";
const CONTROL: &str = "#484f58";
const ELSE_FILL: &str = "#feedec";
const ELSE_COLOUR: &str = "#c04030";

fn module_colour(m: &str) -> &'static str {
    match m {
        "Excel" => "#217346",
        "WebAutomation" | "MouseAndKeyboard" => "#0078d4",
        "Variables" => "#770bd6",
        "Folder" | "File" => "#ca5010",
        "Text" | "DateTime" => "#008080",
        "System" => "#6b6b6b",
        "CloudConnector" | "Connector" | "External" => "#0078d4",
        "ControlFlow" => CONTROL,
        "Trigger" | "Flow" => "#0077ff",
        _ => CONTROL,
    }
}

fn block_colour(t: &str) -> &'static str {
    match t {
        "LOOP" => "#486991",
        "IF" => "#217346",
        "ELSE" => "#c04030",
        "ON ERROR" => "#ca5010",
        _ => CONTROL,
    }
}

fn block_fill(t: &str) -> &'static str {
    match t {
        "LOOP" => "#eef2f5",
        "IF" => "#edf9ee",
        "ELSE" => "#feedec",
        "ON ERROR" => "#fff4e5",
        _ => "#f0f0f0",
    }
}

fn henc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace("\r\n", " ")
        .replace(['\n', '\r'], " ")
}

fn card(accent: &str, inner: &str) -> String {
    format!(
        "<table border=\"2\" cellborder=\"0\" cellspacing=\"0\" cellpadding=\"6\" color=\"{accent}\" bgcolor=\"white\" style=\"rounded\"><tr><td>{inner}</td></tr></table>"
    )
}

fn multi_line(text: &str) -> String {
    let mut out = String::new();
    let mut len = 0usize;
    for w in text.split(' ') {
        len += w.chars().count() + 1;
        if len >= 65 {
            out.push_str("<br/>");
            len = 0;
        }
        out.push_str(w);
        out.push(' ');
    }
    out
}

fn cut(s: &str, n: usize) -> String {
    if s.chars().count() > n {
        format!("{}...", s.chars().take(n).collect::<String>())
    } else {
        s.to_string()
    }
}

struct Builder {
    g: Graph,
    clusters: usize,
}

impl Builder {
    fn card_node(&mut self, id: &str, cluster: Option<usize>, accent: &str, inner: &str) -> usize {
        let n = self.g.node(None, id);
        self.g.node_attr(n, "shape", "plaintext");
        self.g.node_attr(n, "margin", "0");
        if let Some(c) = cluster {
            self.g.add_to_cluster(c, n);
        }
        self.g.node_html_label(n, &card(accent, inner));
        n
    }

    fn add(&mut self, t: &TreeNode, prev: usize, parent: Option<usize>) -> usize {
        match t {
            TreeNode::Action(s) => self.add_action(s, prev, parent),
            TreeNode::Control {
                block,
                children,
                else_children,
            } => self.add_cluster(block, children, else_children, prev, parent),
        }
    }

    fn add_action(&mut self, s: &ActionStep, prev: usize, parent: Option<usize>) -> usize {
        let id = format!("action_{}", s.order);
        let module = if s.module_name.is_empty() {
            "Unknown"
        } else {
            &s.module_name
        };
        let mut inner = henc(&format!("#{}  {}", s.order, s.full_action_name));
        for (count, (k, v)) in s.parameters.iter().enumerate() {
            if count >= 3 {
                inner.push_str("<br/><font point-size=\"10\">...</font>");
                break;
            }
            let v = cut(v, 50);
            inner.push_str(&format!(
                "<br/><font point-size=\"10\">{}</font>",
                multi_line(&format!("{}: {}", henc(k), henc(&v)))
            ));
        }
        if !s.output_variables.is_empty() {
            inner.push_str(&format!(
                "<br/><font point-size=\"10\" color=\"#770bd6\">Output: {}</font>",
                henc(&s.output_variables.join(", "))
            ));
        }
        let n = self.card_node(&id, parent, module_colour(module), &inner);
        let key = format!("e_{}_{id}", self.g.nodes[prev].name);
        self.g.edge(prev, n, &key);
        n
    }

    fn add_cluster(
        &mut self,
        block: &ControlFlowBlock,
        children: &[TreeNode],
        else_children: &[TreeNode],
        prev: usize,
        parent: Option<usize>,
    ) -> usize {
        self.clusters += 1;
        let cid = format!("cluster_{}", self.clusters);
        let c = self.g.subgraph_in(parent, &cid);
        self.g.cluster_attr(c, "style", "filled,rounded");
        self.g
            .cluster_attr(c, "fillcolor", block_fill(&block.block_type));
        self.g
            .cluster_attr(c, "color", block_colour(&block.block_type));
        self.g.cluster_attr(c, "penwidth", "2");
        let label_id = format!("cf_{}", self.clusters);
        let cond = cut(block.condition.as_deref().unwrap_or(""), 50);
        let text = if cond.is_empty() {
            block.block_type.clone()
        } else {
            format!("{}: {cond}", block.block_type)
        };
        let label = self.card_node(
            &label_id,
            Some(c),
            block_colour(&block.block_type),
            &henc(&text),
        );
        self.g.edge(prev, label, &format!("e_to_{label_id}"));
        let mut last = label;
        for ch in children {
            last = self.add(ch, last, Some(c));
        }
        if !else_children.is_empty() {
            self.clusters += 1;
            let ec = self
                .g
                .subgraph_in(Some(c), &format!("cluster_{}", self.clusters));
            self.g.cluster_attr(ec, "style", "filled,rounded");
            self.g.cluster_attr(ec, "fillcolor", ELSE_FILL);
            self.g.cluster_attr(ec, "color", ELSE_COLOUR);
            self.g.cluster_attr(ec, "penwidth", "2");
            let el = self.card_node(
                &format!("else_{}", self.clusters),
                Some(ec),
                ELSE_COLOUR,
                "ELSE",
            );
            let e = self.g.edge(label, el, &format!("e_else_{}", self.clusters));
            self.g.edge_attr(e, "label", "No");
            let mut le = el;
            for ch in else_children {
                le = self.add(ch, le, Some(ec));
            }
        }
        let exit = self.g.node(None, &format!("exit_{cid}"));
        self.g.node_attr(exit, "shape", "point");
        self.g.node_attr(exit, "width", "0");
        self.g.node_attr(exit, "height", "0");
        self.g.node_attr(exit, "style", "invis");
        self.g.add_to_cluster(c, exit);
        let e = self.g.edge(last, exit, &format!("e_exit_{cid}"));
        self.g.edge_attr(e, "style", "invis");
        exit
    }
}

fn build_graph(src: &GraphSource, folder: &Path, detailed: bool) -> Result<()> {
    let roots = reconstruct_tree(src);
    if roots.is_empty() {
        return Ok(());
    }
    let mut g = Graph::new(true, &get_safe_name(&src.display_name));
    g.graph_attr("rankdir", "TB");
    g.graph_attr("compound", "true");
    g.graph_attr("fontname", "helvetica");
    g.graph_attr("clusterrank", "local");
    g.graph_attr("nodesep", "0.4");
    g.graph_attr("ranksep", "0.3");
    g.node_default("shape", "plain");
    g.node_default("fontname", "helvetica");
    let mut b = Builder { g, clusters: 0 };
    let start = b.card_node("__start__", None, TRIGGER, &henc(&src.start_label));
    let mut prev = start;
    for t in &roots {
        prev = b.add(t, prev, None);
    }
    std::fs::write(
        folder.join(format!("{}.dot", src.file_prefix)),
        b.g.to_dot(),
    )?;
    let file = format!(
        "{}{}",
        src.file_prefix,
        if detailed { "-detailed" } else { "" }
    );
    b.g.write_files(&folder.join(file))
}
