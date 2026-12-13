//! Port of PowerDocu.ClassicWorkflowDocumenter (graph, Markdown and HTML).

use std::path::{Path, PathBuf};

use anyhow::Result;

use super::flow::{TABLE_END, heading, hlink, table_row, table_row_raw, table_start};
use crate::common::charset::get_safe_name;
use crate::common::crossdoc::{self, Fmt};
use crate::common::release::timestamp_with_version;
use crate::context::Context;
use crate::doc::html::{DEFAULT_CSS, encode, wrap_page};
use crate::doc::{Doc, Inline};
use crate::entities::classic_workflow::{ClassicWorkflow, ConditionExpression, Step, StepType};
use crate::graph::Graph;

pub fn workflow_folder(base: &Path, display_name: &str) -> PathBuf {
    let safe = get_safe_name(&format!("\\WorkflowDoc {display_name}\\"));
    base.join(safe.trim_matches('\\'))
}

pub struct Content<'a> {
    pub ctx: &'a Context,
    pub wf: &'a ClassicWorkflow,
    pub folder: PathBuf,
    pub filename: String,
}

impl<'a> Content<'a> {
    pub fn new(ctx: &'a Context, wf: &'a ClassicWorkflow, base: &Path) -> Self {
        let name = wf.display_name();
        Content {
            ctx,
            wf,
            folder: workflow_folder(base, &name),
            filename: get_safe_name(&name),
        }
    }

    pub(crate) fn table_display_name(&self, schema: Option<&str>) -> String {
        let Some(s) = schema.filter(|s| !s.is_empty()) else {
            return schema.unwrap_or("").to_string();
        };
        let d = self.ctx.table_display_name(s);
        if !d.is_empty() && !d.eq_ignore_ascii_case(s) {
            format!("{d} ({s})")
        } else {
            s.to_string()
        }
    }

    pub(crate) fn field_display_name(&self, field: &str) -> String {
        if field.is_empty() {
            return field.to_string();
        }
        match self.wf.primary_entity.as_deref().filter(|p| !p.is_empty()) {
            Some(t) => {
                crate::entities::classic_workflow::enrich::field_display_name(self.ctx, t, field)
            }
            None => field.to_string(),
        }
    }
}

pub(crate) fn step_name(s: &Step) -> String {
    s.name.clone().unwrap_or_else(|| s.step_type_label())
}

pub(crate) fn count_all(steps: &[Step]) -> usize {
    steps.iter().map(|s| 1 + count_all(&s.child_steps)).sum()
}

pub(crate) fn count_conditions(steps: &[Step]) -> usize {
    steps
        .iter()
        .map(|s| {
            usize::from(matches!(
                s.step_type,
                StepType::CheckCondition | StepType::Wait
            )) + count_conditions(&s.child_steps)
        })
        .sum()
}

fn nonempty(s: &Option<String>) -> Option<&str> {
    s.as_deref().filter(|s| !s.is_empty())
}

pub fn write(c: &Content) -> Result<()> {
    std::fs::create_dir_all(&c.folder)?;
    if !c.wf.steps.is_empty()
        && let Err(e) = build_graph(c.wf, &c.folder)
    {
        eprintln!("  - Warning: Could not create workflow graph: {e}");
    }
    if c.ctx.config.word() {
        crate::word::classic_workflow::write(c)?;
    }
    if c.ctx.config.markdown() {
        write_markdown(c)?;
    }
    if c.ctx.config.html() {
        write_html(c)?;
    }
    Ok(())
}

// ───────────────────────────── graph ─────────────────────────────

const TRIGGER_COLOR: &str = "#0077ff";
const CLUSTER_FILL: &str = "#f5f5f5";
const CLUSTER_BORDER: &str = "#484f58";
const YES_FILL: &str = "#edf9ee";
const YES_BORDER: &str = "#88da8d";
const NO_FILL: &str = "#feedec";
const NO_BORDER: &str = "#fb8981";

fn color(t: StepType) -> &'static str {
    match t {
        StepType::CheckCondition | StepType::ConditionBranch => "#484f58",
        StepType::UpdateRecord | StepType::CreateRecord => "#088142",
        StepType::SendEmail => "#0078d4",
        StepType::Assign => "#770bd6",
        StepType::ChangeStatus => "#8c3900",
        StepType::Stop => "#f41700",
        StepType::Wait => "#8c6cff",
        StepType::Custom => "#486991",
        StepType::SetVisibility
        | StepType::SetDisplayMode
        | StepType::SetFieldRequired
        | StepType::SetAttributeValue
        | StepType::SetDefaultValue
        | StepType::SetMessage => "#486991",
        StepType::ChildWorkflow => "#0077ff",
    }
}

fn card(accent: &str, inner: &str) -> String {
    format!(
        "<table border=\"2\" cellborder=\"0\" cellspacing=\"0\" cellpadding=\"6\" color=\"{accent}\" bgcolor=\"white\" style=\"rounded\"><tr><td>{inner}</td></tr></table>"
    )
}

fn truncate(s: &str, max: usize) -> String {
    let chars: Vec<char> = s.chars().collect();
    if chars.len() <= max {
        return s.to_string();
    }
    format!("{}...", chars[..max - 3].iter().collect::<String>())
}

fn node_label(s: &Step) -> String {
    let type_label = s.step_type_label();
    let name = s.name.clone().unwrap_or_default();
    let entity = match nonempty(&s.target_entity) {
        Some(t) => format!("<br/><font point-size=\"10\">{}</font>", encode(t)),
        None => String::new(),
    };
    if matches!(
        s.step_type,
        StepType::CheckCondition | StepType::ConditionBranch
    ) {
        return format!("{}{entity}", encode(&name));
    }
    if name == type_label || name.is_empty() {
        return format!("{}{entity}", encode(&type_label));
    }
    format!(
        "<font point-size=\"10\">{}</font><br/>{}{entity}",
        encode(&type_label),
        encode(&truncate(&name, 60))
    )
}

struct GraphState {
    g: Graph,
    edges: Vec<String>,
    counter: usize,
}

impl GraphState {
    fn card_node(&mut self, id: &str, cluster: Option<usize>, accent: &str, label: &str) -> usize {
        let n = self.g.node(None, id);
        self.g.node_attr(n, "shape", "plaintext");
        self.g.node_attr(n, "margin", "0");
        self.g.node_html_label(n, &card(accent, label));
        if let Some(c) = cluster {
            self.g.add_to_cluster(c, n);
        }
        n
    }

    fn connect(&mut self, from: usize, to: usize) {
        let name = format!("{}->{}", self.g.nodes[from].name, self.g.nodes[to].name);
        if !self.edges.contains(&name) {
            self.edges.push(name.clone());
            self.g.edge(from, to, &name);
        }
    }

    fn add_steps(&mut self, steps: &[Step], prev: &mut usize, parent: Option<usize>) {
        for step in steps {
            self.counter += 1;
            let id = format!("step_{}", self.counter);
            let accent = color(step.step_type);
            let label = node_label(step);
            if matches!(step.step_type, StepType::CheckCondition | StepType::Wait)
                && !step.child_steps.is_empty()
            {
                let cc = self.g.subgraph_in(parent, &format!("cluster_{id}"));
                self.g.cluster_attr(cc, "style", "filled");
                self.g.cluster_attr(cc, "fillcolor", CLUSTER_FILL);
                self.g.cluster_attr(cc, "color", CLUSTER_BORDER);
                self.g.cluster_attr(cc, "label", "");
                let cond = self.card_node(&id, Some(cc), accent, &label);
                self.connect(*prev, cond);
                let mut last = cond;
                for (i, child) in step.child_steps.iter().enumerate() {
                    if child.step_type == StepType::ConditionBranch {
                        if child.child_steps.is_empty() {
                            continue;
                        }
                        self.counter += 1;
                        let then = i == 0;
                        let bc = self
                            .g
                            .subgraph_in(Some(cc), &format!("cluster_branch_{}", self.counter));
                        self.g.cluster_attr(bc, "style", "filled");
                        self.g
                            .cluster_attr(bc, "fillcolor", if then { YES_FILL } else { NO_FILL });
                        self.g
                            .cluster_attr(bc, "color", if then { YES_BORDER } else { NO_BORDER });
                        self.g
                            .cluster_attr(bc, "label", if then { "Yes" } else { "Otherwise" });
                        self.g.cluster_attr(bc, "fontname", "helvetica");
                        let mut bp = cond;
                        self.add_steps(&child.child_steps, &mut bp, Some(bc));
                    } else {
                        self.counter += 1;
                        let cid = format!("step_{}", self.counter);
                        let cn = self.card_node(
                            &cid,
                            Some(cc),
                            color(child.step_type),
                            &node_label(child),
                        );
                        self.connect(last, cn);
                        last = cn;
                        if !child.child_steps.is_empty() {
                            self.add_steps(&child.child_steps, &mut last, Some(cc));
                        }
                    }
                }
                *prev = cond;
            } else {
                let n = self.card_node(&id, parent, accent, &label);
                self.connect(*prev, n);
                *prev = n;
                if !step.child_steps.is_empty() {
                    self.add_steps(&step.child_steps, prev, parent);
                }
            }
        }
    }
}

pub fn build_graph(wf: &ClassicWorkflow, folder: &Path) -> Result<()> {
    let mut g = Graph::new(true, &get_safe_name(&wf.display_name()));
    g.graph_attr("compound", "true");
    g.graph_attr("fontname", "helvetica");
    g.graph_attr("rankdir", "TB");
    g.node_default("fontname", "helvetica");
    g.edge_default("fontname", "helvetica");
    g.edge_default("fontsize", "10");
    let mut st = GraphState {
        g,
        edges: Vec::new(),
        counter: 0,
    };
    let mut label = match nonempty(&wf.primary_entity) {
        Some(p) => format!("Trigger: {p}"),
        None => "Trigger".into(),
    };
    let detail = wf.trigger_description();
    if !detail.is_empty() && detail != "None" {
        label.push_str(&format!(
            "<br/><font point-size=\"10\">{}</font>",
            encode(&detail)
        ));
    }
    let trigger = st.card_node("trigger", None, TRIGGER_COLOR, &label);
    let mut prev = trigger;
    st.add_steps(&wf.steps, &mut prev, None);
    st.g.write_files(&folder.join("workflow"))
}

// ───────────────────────────── Markdown ─────────────────────────────

fn md_anchor(s: &Step) -> String {
    get_safe_name(&step_name(s))
        .to_lowercase()
        .replace(' ', "-")
}

fn md_metadata_rows(c: &Content) -> Vec<(String, String)> {
    let wf = c.wf;
    let mut rows: Vec<(String, String)> = vec![
        ("Name".into(), wf.display_name()),
        (
            "Primary Table".into(),
            c.table_display_name(wf.primary_entity.as_deref()),
        ),
        ("Category".into(), wf.category_label()),
        ("Mode".into(), wf.mode_label().into()),
        ("Scope".into(), wf.scope_label().into()),
        ("Run As".into(), wf.run_as_label().into()),
        ("State".into(), wf.state_label().into()),
        (
            "Is Customizable".into(),
            if wf.is_customizable { "Yes" } else { "No" }.into(),
        ),
    ];
    let optional = [
        ("ID", Some(wf.id.clone())),
        ("Owner", wf.owner_id.clone()),
        ("Description", wf.description.clone()),
        ("Version", wf.introduced_version.clone()),
    ];
    let mut extra: Vec<(String, String)> = optional
        .into_iter()
        .filter_map(|(k, v)| v.filter(|v| !v.is_empty()).map(|v| (k.to_string(), v)))
        .collect();
    // MD: inserted before the last row ("Documentation generated at"), after counts.
    let counts = vec![
        (
            "Number of Actions".to_string(),
            count_all(&wf.steps).to_string(),
        ),
        (
            "Number of Conditions".to_string(),
            count_conditions(&wf.steps).to_string(),
        ),
    ];
    rows.extend(counts);
    rows.append(&mut extra);
    rows.push((
        "Documentation generated at".into(),
        timestamp_with_version(),
    ));
    rows
}

fn bold(s: &str) -> Vec<Inline> {
    vec![Inline::Bold(s.to_string())]
}

fn md_condition(d: &mut Doc, e: &ConditionExpression, depth: usize) {
    if e.is_leaf() {
        let f = e.field.as_deref().unwrap_or("");
        let o = e.operator.as_deref().unwrap_or("");
        let text = match e.value.as_deref() {
            None | Some("") => format!("{f} {o}"),
            Some(v) => format!("{f} {o} {v}"),
        };
        d.p(format!("{}- {text}", " ".repeat(depth * 2)));
    } else {
        let op = e.logical_operator.clone().unwrap_or_default();
        if depth > 0 {
            d.p_spans(bold(&format!("{}Group ({op}):", " ".repeat(depth * 2))));
        }
        for (i, ch) in e.children.iter().enumerate() {
            md_condition(d, ch, depth + 1);
            if i + 1 < e.children.len() {
                d.p_spans(vec![Inline::Italic(format!(
                    "{}{op}",
                    " ".repeat((depth + 1) * 2)
                ))]);
            }
        }
    }
}

fn type_name_table(d: &mut Doc, steps: &[Step]) {
    let rows = steps
        .iter()
        .map(|s| vec![s.step_type_label(), s.name.clone().unwrap_or_default()])
        .collect();
    d.table(&["Type", "Name"], rows);
}

fn step_detail_rows(c: &Content, s: &Step) -> Vec<(String, String)> {
    let mut rows = vec![
        ("Name".to_string(), s.name.clone().unwrap_or_default()),
        ("Type".to_string(), s.step_type_label()),
    ];
    if let Some(v) = nonempty(&s.step_description) {
        rows.push(("Description".into(), v.into()));
    }
    if let Some(v) = nonempty(&s.target_entity) {
        rows.push(("Target Table".into(), c.table_display_name(Some(v))));
    }
    for (k, v) in [
        ("Custom Activity", &s.custom_activity_name),
        ("Class", &s.custom_activity_class),
        ("Assembly", &s.custom_activity_assembly),
        ("Friendly Name", &s.custom_activity_friendly_name),
        ("Description", &s.custom_activity_description),
        ("Group", &s.custom_activity_group_name),
    ] {
        if let Some(v) = nonempty(v) {
            rows.push((k.into(), v.into()));
        }
    }
    rows
}

pub(crate) fn inputs_label(t: StepType) -> &'static str {
    match t {
        StepType::Custom => "Inputs",
        StepType::SendEmail => "Email Properties",
        _ => "Field Assignments",
    }
}

fn md_actions(c: &Content, d: &mut Doc, steps: &[Step], heading_level: usize) {
    let level = heading_level.min(6) as u8;
    let nav: Vec<&Step> = steps
        .iter()
        .filter(|s| s.step_type != StepType::ConditionBranch)
        .collect();
    for step in steps {
        if step.step_type == StepType::ConditionBranch {
            if !step.child_steps.is_empty() {
                md_actions(c, d, &step.child_steps, heading_level);
            }
            continue;
        }
        let idx = nav.iter().position(|s| std::ptr::eq(*s, step));
        let prev = idx.filter(|i| *i > 0).map(|i| nav[i - 1]);
        let next = idx.and_then(|i| nav.get(i + 1).copied());

        d.h(level, step_name(step));
        let rows = step_detail_rows(c, step);
        d.kv(
            "Property",
            "Value",
            rows.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect(),
        );
        if let Some(t) = &step.condition_tree {
            d.p_spans(bold("Condition:"));
            md_condition(d, t, 0);
        } else if let Some(cd) = nonempty(&step.condition_description) {
            d.p_spans(vec![
                Inline::Bold("Condition: ".into()),
                Inline::Text(cd.to_string()),
            ]);
        }
        if !step.fields.is_empty() {
            d.p_spans(bold(&format!("{}:", inputs_label(step.step_type))));
            let rows = step
                .fields
                .iter()
                .map(|f| vec![f.field_name.clone(), f.value.clone()])
                .collect();
            d.table(&["Field", "Value"], rows);
        }
        if !step.child_steps.is_empty() {
            if matches!(step.step_type, StepType::CheckCondition | StepType::Wait) {
                for b in &step.child_steps {
                    if b.step_type != StepType::ConditionBranch {
                        continue;
                    }
                    let bl = b.name.clone().unwrap_or_else(|| "Condition Branch".into());
                    d.p_spans(bold(&format!("{bl}:")));
                    if let Some(t) = &b.condition_tree {
                        md_condition(d, t, 0);
                    } else if let Some(cd) = nonempty(&b.condition_description)
                        && bl != "Otherwise (Default)"
                    {
                        d.p(cd);
                    }
                    if !b.child_steps.is_empty() {
                        type_name_table(d, &b.child_steps);
                    }
                }
            } else {
                d.p_spans(bold("Subactions:"));
                type_name_table(d, &step.child_steps);
            }
            md_actions(c, d, &step.child_steps, heading_level + 1);
        }
        for (label, other) in [("Previous Action(s):", prev), ("Next Action(s):", next)] {
            if let Some(o) = other {
                d.p_spans(bold(label));
                d.bullets(vec![vec![Inline::Link {
                    text: format!("{} ({})", step_name(o), o.step_type_label()),
                    href: format!("#{}", md_anchor(o)),
                }]]);
            }
        }
    }
}

fn write_markdown(c: &Content) -> Result<()> {
    let wf = c.wf;
    let name = wf.display_name();
    let main_file = format!("index-{}.md", c.filename).replace(' ', "-");
    let ta_file = format!("triggersactions-{}.md", c.filename).replace(' ', "-");

    let mut d = Doc::default();
    d.h(1, &name);
    if let Some(s) = &c.ctx.solution {
        if c.ctx.config.documentSolution {
            d.p_spans(vec![
                Inline::Text("Solution: ".into()),
                Inline::Link {
                    text: s.unique_name.clone(),
                    href: format!("../{}", crossdoc::solution_doc(&s.unique_name, Fmt::Md)),
                },
            ]);
        } else {
            d.p(format!("Solution: {}", s.unique_name));
        }
    }
    let rows = md_metadata_rows(c);
    d.kv(
        "Property",
        "Value",
        rows.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect(),
    );
    if c.folder.join("workflow.png").exists() {
        d.h(2, "Workflow Diagram");
        d.p("The following diagram shows the flow of the workflow including condition branches.");
        d.image(&name, "workflow.png");
    }
    d.h(2, "Triggers & Actions");
    d.p_spans(vec![Inline::Link {
        text: "View Triggers & Actions →".into(),
        href: ta_file.clone(),
    }]);
    if !wf.table_references.is_empty() {
        d.h(2, "Table Relationships");
        d.p(format!(
            "This workflow references {} table relationship(s).",
            wf.table_references.len()
        ));
        let rows = wf
            .table_references
            .iter()
            .map(|r| {
                let dn = c.table_display_name(Some(&r.table_logical_name));
                let first = match &c.ctx.solution {
                    Some(s) if c.ctx.config.documentSolution => Inline::Link {
                        text: dn.clone(),
                        href: format!(
                            "../{}{}",
                            crossdoc::solution_doc(&s.unique_name, Fmt::Md),
                            crossdoc::solution_table_md_anchor(&dn, &r.table_logical_name)
                        ),
                    },
                    _ => Inline::Text(dn.clone()),
                };
                vec![
                    vec![first],
                    vec![Inline::Text(r.table_logical_name.clone())],
                    vec![Inline::Text(r.reference_type.name().into())],
                ]
            })
            .collect();
        d.table_cells(
            &["Table Display Name", "Table Logical Name", "Reference Type"],
            rows,
        );
    }

    // Triggers & actions document
    let mut t = Doc::default();
    t.h(1, &name);
    t.p_spans(vec![Inline::Link {
        text: "← Back to Overview".into(),
        href: main_file.clone(),
    }]);
    t.h(2, "Trigger");
    let pt = c.table_display_name(wf.primary_entity.as_deref());
    t.kv(
        "Property",
        "Value",
        vec![
            ("Primary Table", pt.as_str()),
            ("Mode", wf.mode_label()),
            ("Scope", wf.scope_label()),
        ],
    );
    t.h(3, "Trigger Type");
    let mut items: Vec<Vec<Inline>> = Vec::new();
    let txt = |s: &str| vec![Inline::Text(s.to_string())];
    if wf.on_demand {
        items.push(txt("On-Demand"));
    }
    if wf.trigger_on_create {
        items.push(txt("Record Created"));
    }
    if wf.trigger_on_delete {
        items.push(txt("Record Deleted"));
    }
    if let Some(list) = nonempty(&wf.trigger_on_update_attribute_list) {
        items.push(txt("Record Updated"));
        for f in list.split(',') {
            let f = f.trim();
            if !f.is_empty() {
                items.push(txt(&format!("  - {}", c.field_display_name(f))));
            }
        }
    }
    if items.is_empty() {
        items.push(txt("None"));
    }
    t.bullets(items);
    if !wf.steps.is_empty() {
        t.h(2, "Actions");
        t.p(format!(
            "There are a total of {} action(s) in this workflow:",
            count_all(&wf.steps)
        ));
        md_actions(c, &mut t, &wf.steps, 3);
    }

    std::fs::write(c.folder.join(&main_file), crate::doc::markdown::render(&d))?;
    std::fs::write(c.folder.join(&ta_file), crate::doc::markdown::render(&t))?;
    Ok(())
}

// ───────────────────────────── HTML ─────────────────────────────

fn collapse_dashes(s: &str) -> String {
    let mut s = s.to_string();
    while s.contains("--") {
        s = s.replace("--", "-");
    }
    s
}

struct Html<'a> {
    c: &'a Content<'a>,
    main_file: String,
    ta_file: String,
    metadata: String,
}

impl Html<'_> {
    fn nav(&self, sub: bool) -> String {
        let prefix = if sub { "../" } else { "" };
        let mut items: Vec<(String, String)> = Vec::new();
        if let Some(s) = &self.c.ctx.solution {
            let sp = if sub { "../../" } else { "../" };
            if self.c.ctx.config.documentSolution {
                items.push((
                    "Solution".into(),
                    format!("{sp}{}", crossdoc::solution_doc(&s.unique_name, Fmt::Html)),
                ));
            } else {
                items.push((s.unique_name.clone(), String::new()));
            }
        }
        items.push(("Overview".into(), format!("{prefix}{}", self.main_file)));
        items.push((
            "Triggers & Actions".into(),
            format!("{prefix}{}", self.ta_file),
        ));
        items.push((
            "Table Relationships".into(),
            format!("{prefix}{}#table-relationships", self.main_file),
        ));
        let mut sb = format!(
            "<div class=\"nav-title\">{}</div>\n<ul class=\"nav-list\">\n",
            encode(&self.c.wf.display_name())
        );
        for (l, h) in items {
            sb.push_str(&format!(
                "  <li><a href=\"{}\">{}</a></li>\n",
                encode(&h),
                encode(&l)
            ));
        }
        sb.push_str("</ul>\n");
        sb
    }

    fn save(&self, rel: &Path, title: &str, body: &str, sub: bool) -> Result<()> {
        std::fs::write(
            self.c.folder.join(rel),
            wrap_page(title, body, &self.nav(sub), "style.css"),
        )?;
        Ok(())
    }
}

fn build_metadata_html(c: &Content) -> String {
    let wf = c.wf;
    let mut sb = table_start(&["Property", "Value"]);
    let mut row = |k: &str, v: &str| sb.push_str(&table_row(&[k, v]));
    row("Name", &wf.display_name());
    row(
        "Primary Table",
        &c.table_display_name(wf.primary_entity.as_deref()),
    );
    row("Category", &wf.category_label());
    row("Mode", wf.mode_label());
    row("Scope", wf.scope_label());
    row("Run As", wf.run_as_label());
    row("State", wf.state_label());
    row(
        "Is Customizable",
        if wf.is_customizable { "Yes" } else { "No" },
    );
    if !wf.id.is_empty() {
        row("ID", &wf.id);
    }
    for (k, v) in [
        ("Owner", &wf.owner_id),
        ("Description", &wf.description),
        ("Version", &wf.introduced_version),
    ] {
        if let Some(v) = nonempty(v) {
            row(k, v);
        }
    }
    row("Number of Actions", &count_all(&wf.steps).to_string());
    row(
        "Number of Conditions",
        &count_conditions(&wf.steps).to_string(),
    );
    row("Documentation generated at", &timestamp_with_version());
    sb.push_str(TABLE_END);
    sb
}

fn op_color(op: Option<&str>) -> &'static str {
    if op == Some("OR") {
        "#d83b01"
    } else {
        "#0078d4"
    }
}

fn html_condition_tree(b: &mut String, e: &ConditionExpression) {
    if e.is_leaf() {
        let mut field = e.field.clone().unwrap_or_default();
        let mut entity = String::new();
        if let Some(i) = field.find(" on ") {
            entity = field[i + 4..].to_string();
            field.truncate(i);
        }
        b.push_str("<tr>\n");
        b.push_str(&format!(
            "<td style=\"padding:4px 8px; color:#0078d4;\">{}</td>\n",
            encode(&entity)
        ));
        b.push_str(&format!(
            "<td style=\"padding:4px 8px; font-weight:500;\">{}</td>\n",
            encode(&field)
        ));
        b.push_str(&format!(
            "<td style=\"padding:4px 8px; color:#0078d4;\">{}</td>\n",
            encode(e.operator.as_deref().unwrap_or(""))
        ));
        b.push_str(&format!(
            "<td style=\"padding:4px 8px;\">{}</td>\n",
            encode(e.value.as_deref().unwrap_or(""))
        ));
        b.push_str("</tr>\n");
    } else {
        for ch in &e.children {
            if ch.is_group() {
                let cc = op_color(ch.logical_operator.as_deref());
                b.push_str("<tr>\n<td colspan=\"4\" style=\"padding:4px 0;\">\n");
                b.push_str(&format!("<div style=\"border:1px solid {cc}; border-left:4px solid {cc}; margin:4px 0 4px 16px; border-radius:3px;\">\n"));
                b.push_str(&format!("<div style=\"font-weight:bold; color:white; background:{cc}; font-size:11px; padding:3px 8px;\">▼ {}</div>\n", encode(ch.logical_operator.as_deref().unwrap_or(""))));
                b.push_str("<table style=\"border-collapse:collapse; width:100%;\">\n");
                html_condition_tree(b, ch);
                b.push_str("</table>\n</div></td>\n</tr>\n");
            } else {
                html_condition_tree(b, ch);
            }
        }
    }
}

fn html_condition_section(b: &mut String, e: &ConditionExpression) {
    let root_op = if e.is_group() {
        e.logical_operator.clone().unwrap_or_default()
    } else {
        String::new()
    };
    let rc = op_color(Some(&root_op));
    b.push_str("<div style=\"border:1px solid #e0e0e0; border-radius:4px; overflow:hidden; background:#fafafa;\">\n");
    if e.is_group() {
        b.push_str(&format!("<div style=\"font-weight:bold; color:white; background:{rc}; padding:6px 12px; font-size:13px;\">▼ {}</div>\n", encode(&root_op)));
    }
    b.push_str("<table style=\"border-collapse:collapse; width:100%;\">\n");
    b.push_str("<tr style=\"background:#f0f0f0; font-weight:bold; font-size:12px;\">\n");
    for h in ["Entity", "Field", "Operator", "Value"] {
        b.push_str(&format!("<td style=\"padding:4px 8px;\">{h}</td>\n"));
    }
    b.push_str("</tr>\n");
    html_condition_tree(b, e);
    b.push_str("</table>\n</div>\n");
}

fn step_link(s: &Step, prefix: &str) -> String {
    format!(
        "{} <em>({})</em>",
        hlink(
            &step_name(s),
            &format!("{prefix}{}.html", get_safe_name(&step_name(s)))
        ),
        s.step_type_label()
    )
}

fn html_action_links(b: &mut String, steps: &[Step]) {
    for s in steps {
        if s.step_type == StepType::ConditionBranch {
            let bl = s.name.clone().unwrap_or_else(|| "Condition Branch".into());
            b.push_str(&format!("<li><strong>{}</strong></li>\n", encode(&bl)));
            if !s.child_steps.is_empty() {
                b.push_str("<ul>\n");
                html_action_links(b, &s.child_steps);
                b.push_str("</ul>\n");
            }
            continue;
        }
        b.push_str(&format!("<li>{}</li>\n", step_link(s, "actions/")));
        if !s.child_steps.is_empty() {
            b.push_str("<ul>\n");
            html_action_links(b, &s.child_steps);
            b.push_str("</ul>\n");
        }
    }
}

fn html_branches_inline(b: &mut String, branches: &[Step]) {
    for br in branches {
        if br.step_type != StepType::ConditionBranch {
            continue;
        }
        let bl = br.name.clone().unwrap_or_else(|| "Condition Branch".into());
        let bc = if bl == "Otherwise (Default)" {
            "#888"
        } else {
            "#0078d4"
        };
        b.push_str(&format!("<div style=\"border-left:4px solid {bc}; margin:12px 0; padding:8px 16px; background:#fafafa; border-radius:3px;\">\n"));
        b.push_str(&format!(
            "<h3 style=\"margin-top:0; color:{bc};\">{}</h3>\n",
            encode(&bl)
        ));
        if let Some(t) = &br.condition_tree {
            html_condition_section(b, t);
        } else if let Some(cd) = nonempty(&br.condition_description)
            && bl != "Otherwise (Default)"
        {
            b.push_str(&format!("<p>{}</p>\n", encode(cd)));
        }
        if !br.child_steps.is_empty() {
            b.push_str("<p style=\"margin-top:8px; font-weight:bold; font-size:13px;\">Actions:</p>\n<ul>\n");
            for ch in &br.child_steps {
                b.push_str(&format!("<li>{}</li>\n", step_link(ch, "")));
            }
            b.push_str("</ul>\n");
        }
        b.push_str("</div>\n");
    }
}

fn html_action_pages(h: &Html, steps: &[Step]) -> Result<()> {
    let nav: Vec<&Step> = steps
        .iter()
        .filter(|s| s.step_type != StepType::ConditionBranch)
        .collect();
    for step in steps {
        if step.step_type == StepType::ConditionBranch {
            if !step.child_steps.is_empty() {
                html_action_pages(h, &step.child_steps)?;
            }
            continue;
        }
        let idx = nav.iter().position(|s| std::ptr::eq(*s, step));
        let prev = idx.filter(|i| *i > 0).map(|i| nav[i - 1]);
        let next = idx.and_then(|i| nav.get(i + 1).copied());
        let file = format!("{}.html", get_safe_name(&step_name(step)));

        let mut b = String::new();
        b.push_str(&heading(1, &h.c.wf.display_name()));
        b.push_str(&h.metadata);
        b.push('\n');
        b.push_str(&heading(2, &step_name(step)));
        b.push_str(&table_start(&["Property", "Value"]));
        for (k, v) in step_detail_rows(h.c, step) {
            b.push_str(&table_row(&[&k, &v]));
        }
        b.push_str(TABLE_END);
        b.push('\n');
        if let Some(t) = &step.condition_tree {
            b.push_str(&heading(3, "Condition"));
            html_condition_section(&mut b, t);
        } else if let Some(cd) = nonempty(&step.condition_description) {
            b.push_str(&heading(3, "Condition"));
            b.push_str(&format!("<p>{}</p>\n", encode(cd)));
        }
        if !step.fields.is_empty() {
            b.push_str(&heading(3, inputs_label(step.step_type)));
            b.push_str(&table_start(&["Field", "Value"]));
            for f in &step.fields {
                b.push_str(&table_row(&[&f.field_name, &f.value]));
            }
            b.push_str(TABLE_END);
            b.push('\n');
        }
        if !step.child_steps.is_empty() {
            if matches!(step.step_type, StepType::CheckCondition | StepType::Wait) {
                html_branches_inline(&mut b, &step.child_steps);
            } else {
                b.push_str(&heading(3, "Subactions"));
                b.push_str("<ul>\n");
                for ch in &step.child_steps {
                    b.push_str(&format!("<li>{}</li>\n", step_link(ch, "")));
                }
                b.push_str("</ul>\n");
            }
        }
        for (title, col, other) in [
            ("Previous Action(s)", "Previous Action", prev),
            ("Next Action(s)", "Next Action", next),
        ] {
            if let Some(o) = other {
                b.push_str(&heading(3, title));
                b.push_str(&table_start(&[col]));
                b.push_str(&table_row_raw(&[&step_link(o, "")]));
                b.push_str(TABLE_END);
                b.push('\n');
            }
        }
        h.save(
            &Path::new("actions").join(&file),
            &format!(
                "{} - {}",
                step.step_type_label(),
                step.name.clone().unwrap_or_default()
            ),
            &b,
            true,
        )?;
        if !step.child_steps.is_empty() {
            html_action_pages(h, &step.child_steps)?;
        }
    }
    Ok(())
}

fn write_html(c: &Content) -> Result<()> {
    let wf = c.wf;
    let name = wf.display_name();
    std::fs::create_dir_all(c.folder.join("actions"))?;
    std::fs::write(c.folder.join("style.css"), DEFAULT_CSS)?;
    std::fs::write(c.folder.join("actions").join("style.css"), DEFAULT_CSS)?;
    let h = Html {
        c,
        main_file: collapse_dashes(&format!("workflow-{}.html", c.filename).replace(' ', "-")),
        ta_file: collapse_dashes(&format!("triggersactions-{}.html", c.filename).replace(' ', "-")),
        metadata: build_metadata_html(c),
    };

    // Main page
    let mut b = format!(
        "<h1 id=\"overview\">{}</h1>\n{}\n",
        encode(&name),
        h.metadata
    );
    if c.folder.join("workflow.png").exists() {
        b.push_str("<h2 id=\"workflow-diagram\">Workflow Diagram</h2>\n");
        b.push_str("<p>The following diagram shows the flow of the workflow including condition branches.</p>\n");
        match std::fs::read_to_string(c.folder.join("workflow.svg")) {
            Ok(svg) => {
                let svg = match svg.find("<svg") {
                    Some(i) => &svg[i..],
                    None => &svg[..],
                };
                b.push_str("<div class=\"workflow-diagram\" style=\"overflow-x:auto;\">\n");
                b.push_str(svg);
                b.push_str("\n</div>\n");
            }
            Err(_) => b.push_str(&format!(
                "<p><img src=\"workflow.png\" alt=\"{}\" style=\"max-width:100%;\" /></p>\n",
                encode(&name)
            )),
        }
    }
    if !wf.table_references.is_empty() {
        b.push_str("<h2 id=\"table-relationships\">Table Relationships</h2>\n");
        b.push_str(&format!(
            "<p>This workflow references {} table relationship(s).</p>\n",
            wf.table_references.len()
        ));
        b.push_str(&table_start(&[
            "Table Display Name",
            "Table Logical Name",
            "Reference Type",
        ]));
        for r in &wf.table_references {
            let dn = c.table_display_name(Some(&r.table_logical_name));
            let cell = match &c.ctx.solution {
                Some(s) if c.ctx.config.documentSolution => format!(
                    "<a href=\"../{}{}\">{}</a>",
                    crossdoc::solution_doc(&s.unique_name, Fmt::Html),
                    crossdoc::solution_table_html_anchor(&r.table_logical_name),
                    encode(&dn)
                ),
                _ => encode(&dn),
            };
            b.push_str(&table_row_raw(&[
                &cell,
                &encode(&r.table_logical_name),
                &encode(r.reference_type.name()),
            ]));
        }
        b.push_str(TABLE_END);
        b.push('\n');
    }
    h.save(
        Path::new(&h.main_file),
        &format!("Classic Workflow - {name}"),
        &b,
        false,
    )?;

    // Triggers & actions page
    let mut b = heading(1, &name);
    b.push_str(&h.metadata);
    b.push('\n');
    b.push_str(&heading(2, "Trigger"));
    b.push_str("<ul>\n");
    b.push_str(&format!(
        "<li>{}</li>\n",
        hlink("Trigger", "actions/Trigger.html")
    ));
    b.push_str("</ul>\n");
    b.push_str(&heading(2, "Actions"));
    if !wf.steps.is_empty() {
        b.push_str(&format!(
            "<p>There are a total of {} action(s) in this workflow:</p>\n",
            count_all(&wf.steps)
        ));
        b.push_str("<ul>\n");
        html_action_links(&mut b, &wf.steps);
        b.push_str("</ul>\n");
    }
    h.save(
        Path::new(&h.ta_file),
        &format!("Triggers & Actions - {name}"),
        &b,
        false,
    )?;

    // Trigger page
    let mut b = heading(1, &name);
    b.push_str(&h.metadata);
    b.push('\n');
    b.push_str(&heading(2, "Trigger"));
    b.push_str("<h3>Trigger Type</h3>\n<ul>\n");
    if wf.on_demand {
        b.push_str("<li>On-Demand</li>\n");
    }
    if wf.trigger_on_create {
        b.push_str("<li>Record Created</li>\n");
    }
    if wf.trigger_on_delete {
        b.push_str("<li>Record Deleted</li>\n");
    }
    let upd = nonempty(&wf.trigger_on_update_attribute_list);
    if let Some(list) = upd {
        b.push_str("<li>Record Updated<ul>\n");
        for f in list.split(',') {
            let f = f.trim();
            if !f.is_empty() {
                b.push_str(&format!("<li>{}</li>\n", encode(&c.field_display_name(f))));
            }
        }
        b.push_str("</ul></li>\n");
    }
    if !wf.on_demand && !wf.trigger_on_create && !wf.trigger_on_delete && upd.is_none() {
        b.push_str("<li>None</li>\n");
    }
    b.push_str("</ul>\n");
    h.save(
        &Path::new("actions").join("Trigger.html"),
        &format!("Trigger - {name}"),
        &b,
        true,
    )?;

    if !wf.steps.is_empty() {
        html_action_pages(&h, &wf.steps)?;
    }
    Ok(())
}
