//! Port of PowerDocu.FlowDocumenter: FlowDocumentationContent.cs,
//! FlowMarkdownBuilder.cs and FlowHtmlBuilder.cs.

use std::path::{Path, PathBuf};

use anyhow::Result;

use super::expr_html::ExprFmt;
use crate::common::charset::get_safe_name;
use crate::common::config::flow_action_sort_order;
use crate::common::connectors;
use crate::common::crossdoc::{self, Fmt};
use crate::common::release::timestamp_with_version;
use crate::context::Context;
use crate::doc::html::{DEFAULT_CSS, encode, wrap_page};
use crate::doc::{Doc, Inline, markdown};
use crate::entities::expression::{Expression, Operand, list_to_string};
use crate::entities::flow::{ActionNode, ConnectionType, Flow, Trigger};
use crate::entities::table::culture_cmp;

/// `<base>/FlowDoc <name>`: GetSafeName(@"\FlowDoc " + name + @"\")
pub fn flow_folder(base: &Path, flow_name: &str) -> PathBuf {
    let safe = get_safe_name(&format!("\\FlowDoc {flow_name}\\"));
    base.join(safe.trim_matches('\\'))
}

pub struct Variable {
    pub name: String,
    pub details: Vec<(String, String)>,
    pub initial: Vec<(String, String)>,
    pub references: Vec<usize>,
}

/// FlowDocumentationContent
pub struct Content<'a> {
    pub ctx: &'a Context,
    pub flow: &'a Flow,
    pub trigger: Trigger,
    pub folder: PathBuf,
    pub filename: String,
    pub header: String,
    pub metadata: Vec<(String, String)>,
    pub connections_info: String,
    pub connections: Vec<(String, Vec<(String, String)>)>,
    pub trigger_table: Vec<(String, String)>,
    pub variables: Vec<Variable>,
    pub actions: Vec<usize>,
    pub actions_info: String,
}

const OVERVIEW_HEADER: &str = "Flow Overview";
const OVERVIEW_INFO: &str = "The following chart shows the top level layout of the Flow. For a detailed view, please visit the section called Detailed Flow Diagram";
const DETAILS_HEADER: &str = "Detailed Flow Diagram";
const DETAILS_INFO: &str = "The following chart shows the detailed layout of the Flow";
const MERGED: &str = "mergedrow";

impl<'a> Content<'a> {
    pub fn new(ctx: &'a Context, flow: &'a Flow, base: &Path) -> Self {
        let trigger = flow.trigger.clone().unwrap_or_default();
        let nodes = &flow.actions.nodes;
        let mut metadata = vec![("Flow Name".to_string(), flow.name.clone())];
        if !flow.id.is_empty() {
            metadata.push(("Flow ID".into(), flow.id.clone()));
        }
        metadata.push(("Flow Type".into(), flow.modern_flow_type.label().into()));
        if !flow.description.is_empty() {
            metadata.push(("Description".into(), flow.description.clone()));
        }
        metadata.push((
            "Documentation generated at".into(),
            timestamp_with_version(),
        ));
        metadata.push((
            "Number of Variables".into(),
            nodes
                .iter()
                .filter(|n| n.kind == "InitializeVariable")
                .count()
                .to_string(),
        ));
        metadata.push(("Number of Actions".into(), nodes.len().to_string()));

        // Connections
        let mut connections: Vec<(String, Vec<(String, String)>)> = Vec::new();
        for c in &flow.connection_references {
            let mut t = vec![("Connection Type".to_string(), c.kind.label().to_string())];
            if c.kind == ConnectionType::ConnectorReference && !c.logical_name.is_empty() {
                t.push(("Connection Reference Name".into(), c.logical_name.clone()));
            }
            if !c.id.is_empty() {
                t.push(("ID".into(), c.id.clone()));
            }
            if !c.source.is_empty() {
                t.push(("Source".into(), c.source.clone()));
            }
            if !connections.iter().any(|x| x.0 == c.name) {
                connections.push((c.name.clone(), t));
            }
        }

        // Trigger
        let mut tt = vec![
            ("Name".to_string(), trigger.name.clone()),
            ("Type".to_string(), trigger.kind.clone()),
        ];
        if !trigger.connector.is_empty() {
            tt.push(("Connector".into(), trigger.connector.clone()));
        }
        if !trigger.description.is_empty() {
            tt.push(("Description / Note".into(), trigger.description.clone()));
        }
        if !trigger.recurrence.is_empty() {
            tt.push(("Recurrence Details".into(), MERGED.into()));
            for (k, v) in &trigger.recurrence {
                if !tt.iter().any(|x| &x.0 == k) {
                    tt.push((k.clone(), v.clone()));
                }
            }
        }

        // Actions
        let mut actions: Vec<usize> = (0..nodes.len()).collect();
        if ctx.config.flowActionSortOrder == flow_action_sort_order::BY_ORDER {
            actions.sort_by_key(|&i| nodes[i].order);
        } else {
            actions.sort_by(|&a, &b| culture_cmp(&nodes[a].name, &nodes[b].name));
        }

        Content {
            ctx,
            flow,
            folder: flow_folder(base, &flow.name),
            filename: get_safe_name(&flow.name),
            header: format!("Flow Documentation - {}", flow.name),
            metadata,
            connections_info: format!(
                "There are a total of {} connections used in this Flow:",
                flow.connection_references.len()
            ),
            connections,
            trigger_table: tt,
            variables: variables(flow),
            actions_info: format!(
                "There are a total of {} actions used in this Flow:",
                actions.len()
            ),
            actions,
            trigger,
        }
    }

    pub(crate) fn node(&self, i: usize) -> &ActionNode {
        &self.flow.actions.nodes[i]
    }

    pub(crate) fn sorted_by_name(&self, list: &[usize]) -> Vec<usize> {
        let mut l = list.to_vec();
        l.sort_by(|&a, &b| culture_cmp(&self.node(a).name, &self.node(b).name));
        l
    }

    fn run_after_text(&self, action: &ActionNode, next: usize) -> String {
        let cond = action
            .run_after_conditions(next)
            .map(|c| c.join(", "))
            .unwrap_or_default();
        format!("{} [{}]", self.node(next).name, cond)
    }
}

/// FlowVariables
fn variables(flow: &Flow) -> Vec<Variable> {
    let nodes = &flow.actions.nodes;
    let mut init: Vec<usize> = (0..nodes.len())
        .filter(|&i| nodes[i].kind == "InitializeVariable")
        .collect();
    init.sort_by(|&a, &b| culture_cmp(&nodes[a].name, &nodes[b].name));
    let modify: Vec<usize> = (0..nodes.len())
        .filter(|&i| nodes[i].kind == "SetVariable" || nodes[i].kind == "IncrementVariable")
        .collect();
    let mut out: Vec<Variable> = Vec::new();
    for &n in &init {
        for exp in &nodes[n].action_inputs {
            if exp.operator != "variables" {
                continue;
            }
            let mut initial = Vec::new();
            let (mut vname, mut vtype) = (String::new(), String::new());
            variable_details(&exp.operands, &mut initial, &mut vname, &mut vtype);
            let mut refs = vec![n];
            for &m in &modify {
                for e in &nodes[m].action_inputs {
                    if e.operator == "name"
                        && e.operands.first().map(|o| o.display()) == Some(vname.clone())
                    {
                        refs.push(m);
                    }
                }
            }
            let needle = format!("@variables('{vname}')");
            for (i, a) in nodes.iter().enumerate() {
                if a.action_expression
                    .as_ref()
                    .is_some_and(|e| e.to_string().contains(&needle))
                    || a.expression.contains(&needle)
                {
                    refs.push(i);
                } else {
                    for inp in &a.action_inputs {
                        if inp.to_string().contains(&needle) {
                            refs.push(i);
                        }
                    }
                }
            }
            // Dictionary.Add throws on a duplicate key in PowerDocu; keep the first.
            if out.iter().any(|v| v.name == vname) {
                continue;
            }
            out.push(Variable {
                details: vec![
                    ("Name".into(), vname.clone()),
                    ("Type".into(), vtype),
                    ("Initial Value".into(), String::new()),
                ],
                name: vname,
                initial,
                references: refs,
            });
        }
    }
    out
}

fn add_unique(t: &mut Vec<(String, String)>, k: String, v: String) {
    if !t.iter().any(|x| x.0 == k) {
        t.push((k, v));
    }
}

/// FlowVariables.getVariableDetails
fn variable_details(
    operands: &[Operand],
    table: &mut Vec<(String, String)>,
    vname: &mut String,
    vtype: &mut String,
) {
    for obj in operands {
        match obj {
            Operand::Expr(e) => {
                let first = e.operands.first().map(|o| o.display()).unwrap_or_default();
                match e.operator.as_str() {
                    "name" => *vname = first,
                    "type" => *vtype = first,
                    "value" => {
                        for eop in &e.operands {
                            match eop {
                                Operand::Str(s) => add_unique(table, s.clone(), String::new()),
                                Operand::Expr(x) => add_unique(
                                    table,
                                    x.operator.clone(),
                                    x.operands.first().map(|o| o.display()).unwrap_or_default(),
                                ),
                                Operand::List(l) => {
                                    add_unique(table, list_to_string(l), String::new())
                                }
                            }
                        }
                    }
                    _ => {}
                }
            }
            Operand::List(top) => {
                if let Some(Operand::List(inner)) = top.first() {
                    variable_details(inner, table, vname, vtype);
                }
            }
            Operand::Str(_) => {}
        }
    }
}

// ---------------------------------------------------------------------------
// Markdown
// ---------------------------------------------------------------------------

fn md_file(prefix: &str, filename: &str) -> String {
    format!("{prefix} {filename}.md").replace(' ', "-")
}

fn md_connector(name: &str, url: &str, sub: bool) -> Inline {
    let display = connectors::display_name(name);
    if connectors::icon_file(name).is_some() {
        let src = format!("{}{name}32.png", if sub { "../" } else { "" });
        Inline::Html(format!(
            "[![{}]({})]({}) {}",
            markdown::escape(name),
            src,
            url,
            markdown::escape(&display)
        ))
    } else {
        Inline::Link {
            text: display,
            href: url.into(),
        }
    }
}

fn link(text: &str, href: &str) -> Inline {
    Inline::Link {
        text: text.into(),
        href: href.into(),
    }
}

pub fn write_markdown(c: &Content) -> Result<()> {
    std::fs::create_dir_all(c.folder.join("actions"))?;
    let main = md_file("index", &c.filename);
    let conns = md_file("connections", &c.filename);
    let vars = md_file("variables", &c.filename);
    let ta = md_file("triggersactions", &c.filename);
    let action_link = |name: &str| md_file(&get_safe_name(name), &c.filename);

    let nav = |top: bool| -> Vec<Vec<Inline>> {
        let mut items = Vec::new();
        if let Some(s) = &c.ctx.solution {
            if c.ctx.config.documentSolution {
                let prefix = if top { "../" } else { "../../" };
                items.push(vec![link(
                    "Solution",
                    &format!(
                        "{prefix}{}",
                        crossdoc::solution_doc(&s.unique_name, Fmt::Md)
                    ),
                )]);
            } else {
                items.push(vec![Inline::Text(s.unique_name.clone())]);
            }
        }
        let p = if top { "" } else { "../" };
        for (label, f) in [
            ("Overview", &main),
            ("Connection References", &conns),
            ("Variables", &vars),
            ("Triggers & Actions", &ta),
        ] {
            items.push(vec![link(label, &format!("{p}{f}"))]);
        }
        items
    };
    let start = |top: bool| -> Doc {
        let mut d = Doc::new(c.header.clone());
        d.h(1, c.header.clone());
        d.table(
            &["Flow Name", &c.flow.name],
            c.metadata
                .iter()
                .map(|(k, v)| vec![k.clone(), v.clone()])
                .collect(),
        );
        d.bullets(nav(top));
        d
    };
    let fmt = ExprFmt { html: false };
    let mut files: Vec<(String, Doc)> = Vec::new();

    // index: overview + details
    let mut d = start(true);
    d.h(2, OVERVIEW_HEADER);
    d.p(OVERVIEW_INFO);
    d.p_spans(vec![Inline::Image {
        alt: "Flow Overview Diagram".into(),
        src: "flow.svg".into(),
    }]);
    d.h(2, DETAILS_HEADER);
    d.p(DETAILS_INFO);
    d.p_spans(vec![Inline::Image {
        alt: DETAILS_HEADER.into(),
        src: "flow-detailed.svg".into(),
    }]);
    files.push((main.clone(), d));

    // connections
    let mut d = start(true);
    d.h(2, "Connections");
    d.p(c.connections_info.clone());
    for (name, table) in &c.connections {
        d.h(3, connectors::display_name(name));
        let mut rows: Vec<Vec<Vec<Inline>>> = Vec::new();
        for (k, v) in table {
            rows.push(vec![
                vec![Inline::Text(k.clone())],
                vec![Inline::Text(v.clone())],
            ]);
        }
        // The header row holds the connector link (MdTable header).
        let header = md_connector(
            name,
            &format!("https://docs.microsoft.com/connectors/{name}"),
            false,
        );
        let header_md = render_inline(&header);
        d.blocks.push(crate::doc::Block::Raw {
            markdown: md_table_with_raw_header("Connector", &header_md, &rows),
            html: String::new(),
        });
    }
    files.push((conns.clone(), d));

    // trigger page + triggers & actions page
    let trigger_file = format!("actions/Trigger-{}.md", c.filename).replace(' ', "-");
    let mut td = start(false);
    td.h(2, "Trigger");
    let mut rows: Vec<Vec<crate::doc::Cell>> = Vec::new();
    for (k, v) in &c.trigger_table {
        if v == MERGED {
            rows.push(vec![vec![Inline::Text(k.clone())]]);
        } else {
            rows.push(vec![
                vec![Inline::Text(k.clone())],
                vec![Inline::Text(v.clone())],
            ]);
        }
    }
    td.table_cells(&["Property", "Value"], rows);
    if !c.trigger.inputs.is_empty() {
        td.h(3, "Inputs Details");
        td.p_spans(vec![Inline::Html(fmt.details(&c.trigger.inputs))]);
    }
    if !c.trigger.properties.is_empty() {
        td.h(3, "Other Trigger Properties");
        td.p_spans(vec![Inline::Html(fmt.details(&c.trigger.properties))]);
    }
    files.push((trigger_file.clone(), td));

    let mut tad = start(true);
    tad.h(2, "Trigger");
    tad.bullets(vec![vec![link("Trigger", &trigger_file)]]);

    // variables
    let mut vd = start(true);
    vd.h(2, "Variables");
    for v in &c.variables {
        vd.h(3, v.name.clone());
        vd.table(
            &["Property", "Value"],
            v.details
                .iter()
                .filter(|d| d.0 != "Initial Value")
                .map(|(k, val)| vec![k.clone(), val.clone()])
                .collect(),
        );
        if !v.initial.is_empty() {
            vd.table(
                &["Variable Property", "Initial Value"],
                v.initial
                    .iter()
                    .map(|(k, val)| vec![k.clone(), val.clone()])
                    .collect(),
            );
        }
        if !v.references.is_empty() {
            let rows = c
                .sorted_by_name(&v.references)
                .into_iter()
                .map(|r| {
                    let n = &c.node(r).name;
                    vec![vec![link(n, &format!("actions/{}", action_link(n)))]]
                })
                .collect();
            vd.table_cells(&["Variable Used In"], rows);
        }
    }
    files.push((vars.clone(), vd));

    // actions
    tad.h(2, "Actions");
    tad.p(c.actions_info.clone());
    let mut links = Vec::new();
    for &i in &c.actions {
        let a = c.node(i);
        let file = format!("actions/{}", action_link(&a.name));
        links.push(vec![link(&a.name, &file)]);
        let mut ad = start(false);
        ad.h(2, a.name.clone());
        let mut rows: Vec<Vec<crate::doc::Cell>> = vec![
            vec![
                vec![Inline::Text("Name".into())],
                vec![Inline::Text(a.name.clone())],
            ],
            vec![
                vec![Inline::Text("Type".into())],
                vec![Inline::Text(a.kind.clone())],
            ],
        ];
        if !a.description.is_empty() {
            rows.push(vec![
                vec![Inline::Text("Description / Note".into())],
                vec![Inline::Text(a.description.clone())],
            ]);
        }
        if !a.connection.is_empty() {
            rows.push(vec![
                vec![Inline::Text("Connection".into())],
                vec![md_connector(
                    &a.connection,
                    &format!("https://docs.microsoft.com/connectors/{}", a.connection),
                    true,
                )],
            ]);
        }
        if a.action_expression.is_some() || !a.expression.is_empty() {
            let v = match &a.action_expression {
                Some(e) => fmt.table(e, true, false),
                None => fmt.code(&a.expression),
            };
            rows.push(vec![
                vec![Inline::Text("Expression".into())],
                vec![Inline::Html(v)],
            ]);
        }
        ad.table_cells(&["Property", "Value"], rows);
        if !a.action_inputs.is_empty() || !a.inputs.is_empty() {
            ad.h(3, "Inputs");
            let mut rows: Vec<Vec<crate::doc::Cell>> = Vec::new();
            for inp in &a.action_inputs {
                rows.push(vec![
                    vec![Inline::Text(inp.operator.clone())],
                    vec![Inline::Html(fmt.action_input_cell(inp))],
                ]);
            }
            if !a.inputs.is_empty() {
                rows.push(vec![
                    vec![Inline::Text("Value".into())],
                    vec![Inline::Text(a.inputs.clone())],
                ]);
            }
            ad.table_cells(&["Property", "Value"], rows);
        }
        if !a.subactions.is_empty() {
            let switch = a.kind == "Switch";
            ad.h(
                3,
                if switch {
                    "Switch Actions"
                } else {
                    "Subactions"
                },
            );
            if switch {
                let rows = a
                    .subactions
                    .iter()
                    .filter_map(|&s| {
                        a.switch_value(s).map(|v| {
                            vec![
                                vec![Inline::Text(v.to_string())],
                                vec![link(&c.node(s).name, &action_link(&c.node(s).name))],
                            ]
                        })
                    })
                    .collect();
                ad.table_cells(&["Case Values", "Action"], rows);
            } else {
                let rows = a
                    .subactions
                    .iter()
                    .map(|&s| vec![vec![link(&c.node(s).name, &action_link(&c.node(s).name))]])
                    .collect();
                ad.table_cells(&["Action"], rows);
            }
        }
        if !a.elseactions.is_empty() {
            ad.h(3, "Elseactions");
            let rows = a
                .elseactions
                .iter()
                .map(|&s| vec![vec![link(&c.node(s).name, &action_link(&c.node(s).name))]])
                .collect();
            ad.table_cells(&["Elseactions"], rows);
        }
        if !a.neighbours.is_empty() {
            ad.h(3, "Next Action(s) Conditions");
            let rows = a
                .neighbours
                .iter()
                .map(|&n| {
                    vec![vec![link(
                        &c.run_after_text(a, n),
                        &action_link(&c.node(n).name),
                    )]]
                })
                .collect();
            ad.table_cells(&["Next Action"], rows);
        }
        files.push((file, ad));
    }
    tad.bullets(links);
    files.push((ta, tad));

    for (name, d) in files {
        std::fs::write(c.folder.join(&name), markdown::render(&d))?;
    }
    Ok(())
}

fn render_inline(i: &Inline) -> String {
    let mut d = Doc::default();
    d.p_spans(vec![i.clone()]);
    markdown::render(&d).trim_end().to_string()
}

/// A Markdown table whose second header cell is already-rendered Markdown.
fn md_table_with_raw_header(h1: &str, h2_md: &str, rows: &[Vec<Vec<Inline>>]) -> String {
    let mut d = Doc::default();
    d.table_cells(&[h1, "\u{0}"], rows.to_vec());
    markdown::render(&d).replacen('\u{0}', &h2_md.replace('|', "&#124;"), 1)
}

// ---------------------------------------------------------------------------
// HTML
// ---------------------------------------------------------------------------

pub(crate) fn table_start(headers: &[&str]) -> String {
    let mut s = String::from("<table>\n<thead><tr>\n");
    for h in headers {
        s.push_str(&format!("  <th>{}</th>\n", encode(h)));
    }
    s.push_str("</tr></thead>\n<tbody>\n");
    s
}
pub(crate) fn table_row(cells: &[&str]) -> String {
    let mut s = String::from("<tr>");
    for c in cells {
        s.push_str(&format!("<td>{}</td>", encode(c)));
    }
    s.push_str("</tr>");
    s
}
pub(crate) fn table_row_raw(cells: &[&str]) -> String {
    let mut s = String::from("<tr>");
    for c in cells {
        s.push_str(&format!("<td>{c}</td>"));
    }
    s.push_str("</tr>");
    s
}
pub(crate) const TABLE_END: &str = "</tbody></table>";

pub(crate) fn hlink(text: &str, href: &str) -> String {
    format!("<a href=\"{}\">{}</a>", encode(href), encode(text))
}
pub(crate) fn heading(level: u8, text: &str) -> String {
    format!("<h{level}>{}</h{level}>\n", encode(text))
}

fn html_connector(name: &str, url: &str, sub: bool) -> String {
    let display = connectors::display_name(name);
    if connectors::icon_file(name).is_some() {
        let src = format!("{}{name}32.png", if sub { "../" } else { "" });
        format!(
            "<a href=\"{}\"><img src=\"{}\" alt=\"{}\" class=\"icon-inline\" /> {}</a>",
            encode(url),
            encode(&src),
            encode(name),
            encode(&display)
        )
    } else {
        hlink(&display, url)
    }
}

pub fn write_html(c: &Content) -> Result<()> {
    std::fs::create_dir_all(c.folder.join("actions"))?;
    std::fs::write(c.folder.join("style.css"), DEFAULT_CSS)?;
    std::fs::write(c.folder.join("actions").join("style.css"), DEFAULT_CSS)?;
    let f = |p: &str| format!("{p}-{}.html", c.filename).replace(' ', "-");
    let (main, conns, vars, ta) = (
        f("index"),
        f("connections"),
        f("variables"),
        f("triggersactions"),
    );
    let action_file = |name: &str| format!("{}.html", get_safe_name(name)).replace(' ', "-");

    let nav = |sub: bool| -> String {
        let prefix = if sub { "../" } else { "" };
        let mut items: Vec<(String, String)> = Vec::new();
        if let Some(s) = &c.ctx.solution {
            if c.ctx.config.documentSolution {
                let sp = if sub { "../../" } else { "../" };
                items.push((
                    "Solution".into(),
                    format!("{sp}{}", crossdoc::solution_doc(&s.unique_name, Fmt::Html)),
                ));
            } else {
                items.push((s.unique_name.clone(), String::new()));
            }
        }
        for (l, file) in [
            ("Overview", &main),
            ("Connection References", &conns),
            ("Variables", &vars),
            ("Triggers & Actions", &ta),
        ] {
            items.push((l.into(), format!("{prefix}{file}")));
        }
        let mut sb = format!("<div class=\"nav-title\">{}</div>\n", encode(&c.flow.name));
        sb.push_str("<ul class=\"nav-list\">\n");
        for (l, h) in items {
            sb.push_str(&format!(
                "  <li><a href=\"{}\">{}</a></li>\n",
                encode(&h),
                encode(&l)
            ));
        }
        sb.push_str("</ul>\n");
        sb
    };
    let metadata = {
        let mut sb = table_start(&["Flow Name", &c.flow.name]);
        for (k, v) in &c.metadata {
            sb.push_str(&table_row(&[k, v]));
        }
        sb.push_str(TABLE_END);
        sb
    };
    let start = || format!("{}{metadata}\n", heading(1, &c.header));
    let save = |file: &str, title: &str, body: &str, sub: bool| -> Result<()> {
        std::fs::write(
            c.folder.join(file),
            wrap_page(title, body, &nav(sub), "style.css"),
        )?;
        Ok(())
    };
    let fmt = ExprFmt { html: true };

    // index
    let mut b = start();
    b.push_str(&heading(2, OVERVIEW_HEADER));
    b.push_str(&format!("<p>{}</p>\n", encode(OVERVIEW_INFO)));
    b.push_str("<p><img src=\"flow.svg\" alt=\"Flow Overview Diagram\" /></p>\n");
    b.push_str(&heading(2, DETAILS_HEADER));
    b.push_str(&format!("<p>{}</p>\n", encode(DETAILS_INFO)));
    b.push_str(&format!(
        "<p><img src=\"flow-detailed.svg\" alt=\"{}\" /></p>\n",
        encode(DETAILS_HEADER)
    ));
    save(&main, &c.header, &b, false)?;

    // connections
    let mut b = start();
    b.push_str(&heading(2, "Connections"));
    b.push_str(&format!("<p>{}</p>\n", encode(&c.connections_info)));
    for (name, table) in &c.connections {
        b.push_str(&heading(3, &connectors::display_name(name)));
        let conn = html_connector(
            name,
            &format!("https://docs.microsoft.com/connectors/{name}"),
            false,
        );
        b.push_str(&table_start(&["Connector", ""]));
        b.push_str(&table_row_raw(&["Connector", &conn]));
        for (k, v) in table {
            b.push_str(&table_row(&[k, v]));
        }
        b.push_str(TABLE_END);
        b.push('\n');
    }
    save(&conns, &format!("Connections - {}", c.flow.name), &b, false)?;

    // trigger
    let mut b = start();
    b.push_str(&heading(2, "Trigger"));
    b.push_str(&table_start(&["Property", "Value"]));
    for (k, v) in &c.trigger_table {
        if v == MERGED {
            b.push_str(&table_row_raw(&[&format!(
                "<td colspan=\"2\"><b>{}</b></td>",
                encode(k)
            )]));
        } else {
            b.push_str(&table_row(&[k, v]));
        }
    }
    b.push_str(TABLE_END);
    b.push('\n');
    if !c.trigger.inputs.is_empty() {
        b.push_str(&heading(3, "Inputs Details"));
        b.push_str(&fmt.details(&c.trigger.inputs));
        b.push('\n');
    }
    if !c.trigger.properties.is_empty() {
        b.push_str(&heading(3, "Other Trigger Properties"));
        b.push_str(&fmt.details(&c.trigger.properties));
        b.push('\n');
    }
    save(
        "actions/Trigger.html",
        &format!("Trigger - {}", c.flow.name),
        &b,
        true,
    )?;

    // variables
    let mut b = start();
    b.push_str(&heading(2, "Variables"));
    for v in &c.variables {
        b.push_str(&heading(3, &v.name));
        b.push_str(&table_start(&["Property", "Value"]));
        for (k, val) in v.details.iter().filter(|d| d.0 != "Initial Value") {
            b.push_str(&table_row(&[k, val]));
        }
        b.push_str(TABLE_END);
        b.push('\n');
        if !v.initial.is_empty() {
            b.push_str(&table_start(&["Variable Property", "Initial Value"]));
            for (k, val) in &v.initial {
                b.push_str(&table_row(&[k, val]));
            }
            b.push_str(TABLE_END);
            b.push('\n');
        }
        if !v.references.is_empty() {
            b.push_str(&table_start(&["Variable Used In"]));
            for r in c.sorted_by_name(&v.references) {
                let n = &c.node(r).name;
                b.push_str(&table_row_raw(&[&hlink(
                    n,
                    &format!("actions/{}", action_file(n)),
                )]));
            }
            b.push_str(TABLE_END);
            b.push('\n');
        }
    }
    save(&vars, &format!("Variables - {}", c.flow.name), &b, false)?;

    // actions
    let mut mb = heading(2, "Trigger");
    mb.push_str("<ul>\n");
    mb.push_str(&format!(
        "<li>{}</li>\n",
        hlink("Trigger", "actions/Trigger.html")
    ));
    mb.push_str("</ul>\n");
    mb.push_str(&heading(2, "Actions"));
    mb.push_str(&format!("<p>{}</p>\n", encode(&c.actions_info)));
    mb.push_str("<ul>\n");
    for &i in &c.actions {
        let a = c.node(i);
        let file = format!("actions/{}", action_file(&a.name));
        mb.push_str(&format!("<li>{}</li>\n", hlink(&a.name, &file)));
        let mut b = start();
        b.push_str(&heading(2, &a.name));
        b.push_str(&table_start(&["Property", "Value"]));
        b.push_str(&table_row(&["Name", &a.name]));
        b.push_str(&table_row(&["Type", &a.kind]));
        if !a.description.is_empty() {
            b.push_str(&table_row(&["Description / Note", &a.description]));
        }
        if !a.connection.is_empty() {
            let conn = html_connector(
                &a.connection,
                &format!("https://docs.microsoft.com/connectors/{}", a.connection),
                true,
            );
            b.push_str(&table_row_raw(&["Connection", &conn]));
        }
        if a.action_expression.is_some() || !a.expression.is_empty() {
            let v = match &a.action_expression {
                Some(e) => fmt.table(e, true, false),
                None => fmt.code(&a.expression),
            };
            b.push_str(&table_row_raw(&["Expression", &v]));
        }
        b.push_str(TABLE_END);
        b.push('\n');
        if !a.action_inputs.is_empty() || !a.inputs.is_empty() {
            b.push_str(&heading(3, "Inputs"));
            b.push_str(&table_start(&["Property", "Value"]));
            for inp in &a.action_inputs {
                b.push_str(&table_row_raw(&[
                    &encode(&inp.operator),
                    &fmt.action_input_cell(inp),
                ]));
            }
            if !a.inputs.is_empty() {
                b.push_str(&table_row(&["Value", &a.inputs]));
            }
            b.push_str(TABLE_END);
            b.push('\n');
        }
        if !a.subactions.is_empty() {
            let switch = a.kind == "Switch";
            b.push_str(&heading(
                3,
                if switch {
                    "Switch Actions"
                } else {
                    "Subactions"
                },
            ));
            if switch {
                b.push_str(&table_start(&["Case Values", "Action"]));
                for &s in &a.subactions {
                    if let Some(v) = a.switch_value(s) {
                        let n = &c.node(s).name;
                        b.push_str(&table_row_raw(&[&encode(v), &hlink(n, &action_file(n))]));
                    }
                }
            } else {
                b.push_str(&table_start(&["Action"]));
                for &s in &a.subactions {
                    let n = &c.node(s).name;
                    b.push_str(&table_row_raw(&[&hlink(n, &action_file(n))]));
                }
            }
            b.push_str(TABLE_END);
            b.push('\n');
        }
        if !a.elseactions.is_empty() {
            b.push_str(&heading(3, "Elseactions"));
            b.push_str(&table_start(&["Elseactions"]));
            for &s in &a.elseactions {
                let n = &c.node(s).name;
                b.push_str(&table_row_raw(&[&hlink(n, &action_file(n))]));
            }
            b.push_str(TABLE_END);
            b.push('\n');
        }
        if !a.neighbours.is_empty() {
            b.push_str(&heading(3, "Next Action(s) Conditions"));
            b.push_str(&table_start(&["Next Action"]));
            for &n in &a.neighbours {
                let name = &c.node(n).name;
                b.push_str(&table_row_raw(&[&hlink(
                    &c.run_after_text(a, n),
                    &action_file(name),
                )]));
            }
            b.push_str(TABLE_END);
            b.push('\n');
        }
        save(&file, &format!("Action: {}", a.name), &b, true)?;
    }
    mb.push_str("</ul>\n");
    let body = format!("{}{mb}", start());
    save(
        &ta,
        &format!("Triggers & Actions - {}", c.flow.name),
        &body,
        false,
    )?;
    Ok(())
}

/// Dataverse table used by a flow action or trigger (ExtractEntityNameFromInputs).
pub fn entity_name_from_inputs(inputs: &[Expression]) -> Option<String> {
    for e in inputs {
        if e.operator.eq_ignore_ascii_case("parameters") {
            for key in [
                "entityName",
                "tableName",
                "subscriptionRequest/entityname",
                "table",
            ] {
                if let Some(v) = e.child_str(key).filter(|v| !v.is_empty()) {
                    return Some(v.to_string());
                }
            }
        }
    }
    None
}
