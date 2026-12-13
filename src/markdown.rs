//! Writes the documentation as Markdown files with Mermaid diagrams.
//! GitHub, Azure DevOps wikis and VS Code show Mermaid diagrams directly.

use crate::model::*;
use crate::parse::DEFAULT_LOOKUPS;
use anyhow::Result;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

pub struct Options {
    pub include_default_columns: bool,
}

pub fn write_all(s: &Solution, out: &Path, opts: &Options) -> Result<Vec<String>> {
    fs::create_dir_all(out)?;
    let mut written = Vec::new();
    let mut put = |name: &str, body: String| -> Result<()> {
        let p = out.join(name);
        if let Some(parent) = p.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&p, body)?;
        written.push(name.to_string());
        Ok(())
    };

    put("README.md", index(s))?;
    if !s.tables.is_empty() || !s.relationships.is_empty() {
        put("tables.md", tables(s, opts))?;
    }
    if !s.canvas_apps.is_empty() || !s.model_driven_apps.is_empty() {
        put("apps.md", apps(s))?;
    }
    if has_configuration(s) {
        put("configuration.md", configuration(s))?;
    }
    for f in &s.flows {
        put(&format!("flows/{}.md", slug(&f.name)), flow(f))?;
    }
    Ok(written)
}

// ---------- helpers ----------

fn slug(name: &str) -> String {
    let mut out = String::new();
    for c in name.chars() {
        if c.is_ascii_alphanumeric() {
            out.push(c.to_ascii_lowercase());
        } else if !out.ends_with('-') {
            out.push('-');
        }
    }
    let t = out.trim_matches('-').to_string();
    if t.is_empty() { "flow".into() } else { t }
}

/// Escape text for a Markdown table cell.
fn cell(s: &str) -> String {
    let s = s.replace('|', "\\|").replace(['\r', '\n'], " ");
    if s.is_empty() { "-".into() } else { s }
}

fn yes(b: bool) -> &'static str {
    if b { "Yes" } else { "No" }
}

/// Escape text for a Mermaid label in double quotes.
fn mm(s: &str) -> String {
    s.replace('"', "#quot;").replace(['\r', '\n'], " ")
}

fn friendly(name: &str) -> String {
    name.replace('_', " ")
}

fn has_configuration(s: &Solution) -> bool {
    !(s.environment_variables.is_empty()
        && s.connection_references.is_empty()
        && s.option_sets.is_empty()
        && s.security_roles.is_empty()
        && s.web_resources.is_empty())
}

// ---------- README.md ----------

fn index(s: &Solution) -> String {
    let mut o = String::new();
    let _ = writeln!(o, "# {}\n", s.display_name);
    if !s.description.is_empty() {
        let _ = writeln!(o, "{}\n", s.description);
    }
    let _ = writeln!(o, "| Property | Value |\n|---|---|");
    let _ = writeln!(o, "| Unique name | `{}` |", s.unique_name);
    let _ = writeln!(o, "| Version | {} |", cell(&s.version));
    let _ = writeln!(
        o,
        "| Package type | {} |",
        if s.managed { "Managed" } else { "Unmanaged" }
    );
    let publisher = if s.publisher.display_name.is_empty() {
        &s.publisher.unique_name
    } else {
        &s.publisher.display_name
    };
    let _ = writeln!(
        o,
        "| Publisher | {} (`{}`) |",
        cell(publisher),
        s.publisher.unique_name
    );
    let _ = writeln!(
        o,
        "| Prefix | `{}` (option values start at {}) |\n",
        s.publisher.prefix,
        cell(&s.publisher.option_value_prefix)
    );

    // Contents
    let _ = writeln!(o, "## Contents\n");
    let mut rows: Vec<(String, usize, Option<String>)> = vec![
        ("Tables".into(), s.tables.len(), Some("tables.md".into())),
        (
            "Relationships".into(),
            s.relationships.len(),
            Some("tables.md#relationships".into()),
        ),
        ("Cloud flows".into(), s.flows.len(), None),
        (
            "Canvas apps".into(),
            s.canvas_apps.len(),
            Some("apps.md".into()),
        ),
        (
            "Model-driven apps".into(),
            s.model_driven_apps.len(),
            Some("apps.md".into()),
        ),
        (
            "Choices (option sets)".into(),
            s.option_sets.len(),
            Some("configuration.md#choices".into()),
        ),
        (
            "Environment variables".into(),
            s.environment_variables.len(),
            Some("configuration.md#environment-variables".into()),
        ),
        (
            "Connection references".into(),
            s.connection_references.len(),
            Some("configuration.md#connection-references".into()),
        ),
        (
            "Security roles".into(),
            s.security_roles.len(),
            Some("configuration.md#security-roles".into()),
        ),
        (
            "Web resources".into(),
            s.web_resources.len(),
            Some("configuration.md#web-resources".into()),
        ),
    ];
    rows.retain(|r| r.1 > 0);
    let _ = writeln!(o, "| Item | Count |\n|---|---:|");
    for (name, n, link) in &rows {
        match link {
            Some(l) => {
                let _ = writeln!(o, "| [{name}]({l}) | {n} |");
            }
            None => {
                let _ = writeln!(o, "| {name} | {n} |");
            }
        }
    }
    o.push('\n');

    // Component pie chart
    let mut by_type: BTreeMap<&str, usize> = BTreeMap::new();
    for c in &s.components {
        *by_type.entry(c.type_name.as_str()).or_default() += 1;
    }
    if !by_type.is_empty() {
        let _ = writeln!(o, "## Solution components\n");
        let _ = writeln!(o, "```mermaid\npie showData title Root components by type");
        for (t, n) in &by_type {
            let _ = writeln!(o, "    \"{}\" : {n}", mm(t));
        }
        let _ = writeln!(o, "```\n");
        let _ = writeln!(o, "| Type | Name |\n|---|---|");
        let mut comps: Vec<_> = s.components.iter().collect();
        comps.sort_by(|a, b| {
            (a.type_name.as_str(), a.name.as_str()).cmp(&(b.type_name.as_str(), b.name.as_str()))
        });
        for c in comps {
            let _ = writeln!(o, "| {} | `{}` |", c.type_name, c.name);
        }
        o.push('\n');
    }

    if !s.flows.is_empty() {
        let _ = writeln!(o, "## Cloud flows\n");
        let _ = writeln!(
            o,
            "| Flow | Trigger | Actions | Connectors |\n|---|---|---:|---|"
        );
        for f in &s.flows {
            let trig = f
                .trigger
                .as_ref()
                .map(|t| friendly(&t.name))
                .unwrap_or_default();
            let n: usize = f.actions.iter().map(Action::count).sum();
            let _ = writeln!(
                o,
                "| [{}](flows/{}.md) | {} | {n} | {} |",
                cell(&f.name),
                slug(&f.name),
                cell(&trig),
                cell(&f.connectors.join(", "))
            );
        }
        o.push('\n');
    }

    if !s.missing_dependencies.is_empty() {
        let _ = writeln!(o, "## Missing dependencies\n");
        let _ = writeln!(
            o,
            "The target environment must have these components before you import the solution.\n"
        );
        let _ = writeln!(
            o,
            "| Required component | Type | From solution | Used by |\n|---|---|---|---|"
        );
        for d in &s.missing_dependencies {
            let _ = writeln!(
                o,
                "| {} | {} | {} | {} ({}) |",
                cell(&d.required_name),
                d.required_type,
                cell(&d.required_solution),
                cell(&d.dependent_name),
                d.dependent_type
            );
        }
        o.push('\n');
    }
    o.push_str(FOOTER);
    o
}

const FOOTER: &str = "---\n_Generated by [powerdocu-rs](https://github.com/powerdynamite/powerdocu-rs), a Rust port of [PowerDocu](https://github.com/modery/PowerDocu)._\n";

// ---------- tables.md ----------

fn tables(s: &Solution, opts: &Options) -> String {
    let mut o = String::from("# Tables\n\n[Back to overview](README.md)\n\n");

    let rels: Vec<&Relationship> = s
        .relationships
        .iter()
        .filter(|r| !is_system_lookup(&r.lookup))
        .collect();
    if !rels.is_empty() {
        let _ = writeln!(o, "## Data model\n");
        let _ = writeln!(o, "```mermaid\nerDiagram");
        let mut names: BTreeSet<String> = BTreeSet::new();
        for r in &rels {
            let (a, b) = (er_name(&r.referenced), er_name(&r.referencing));
            names.insert(a.clone());
            names.insert(b.clone());
            let shape = if r.kind == "ManyToMany" {
                "}o--o{"
            } else {
                "||--o{"
            };
            let _ = writeln!(
                o,
                "    {a} {shape} {b} : \"{}\"",
                mm(&r.lookup.to_lowercase())
            );
        }
        let _ = writeln!(o, "```\n");
    }

    for t in &s.tables {
        let _ = writeln!(o, "## {}\n", t.display_name);
        if !t.description.is_empty() {
            let _ = writeln!(o, "{}\n", t.description);
        }
        let _ = writeln!(o, "| Property | Value |\n|---|---|");
        let _ = writeln!(o, "| Schema name | `{}` |", t.schema_name);
        if !t.entity_set_name.is_empty() {
            let _ = writeln!(o, "| Web API name | `{}` |", t.entity_set_name);
        }
        if !t.ownership.is_empty() {
            let _ = writeln!(o, "| Ownership | {} |", t.ownership);
        }
        let _ = writeln!(o, "| Activity table | {} |", yes(t.is_activity));
        let _ = writeln!(o, "| Auditing | {} |", yes(t.audit_enabled));
        let _ = writeln!(o, "| Change tracking | {} |", yes(t.change_tracking));
        if !t.forms.is_empty() {
            let _ = writeln!(o, "| Forms | {} |", cell(&t.forms.join(", ")));
        }
        if !t.views.is_empty() {
            let _ = writeln!(o, "| Views | {} |", cell(&t.views.join(", ")));
        }
        o.push('\n');

        let cols: Vec<&Column> = t
            .columns
            .iter()
            .filter(|c| opts.include_default_columns || !c.is_default)
            .collect();
        if !cols.is_empty() {
            let hidden = t.columns.len() - cols.len();
            let _ = writeln!(o, "### Columns ({})\n", cols.len());
            if hidden > 0 {
                let _ = writeln!(
                    o,
                    "_{hidden} standard system columns are not shown. Use `--all-columns` to show them._\n"
                );
            }
            let _ = writeln!(
                o,
                "| Display name | Logical name | Type | Required | Custom |\n|---|---|---|:-:|:-:|"
            );
            for c in cols {
                let ty = match &c.max_length {
                    Some(l) if c.data_type.contains("text") => format!("{} ({l})", c.data_type),
                    _ => c.data_type.clone(),
                };
                let _ = writeln!(
                    o,
                    "| {} | `{}` | {} | {} | {} |",
                    cell(&c.display_name),
                    c.logical_name,
                    ty,
                    if c.required { "✔" } else { "" },
                    if c.custom { "✔" } else { "" }
                );
            }
            o.push('\n');
        }
    }

    if !s.relationships.is_empty() {
        let _ = writeln!(o, "## Relationships\n");
        let _ = writeln!(
            o,
            "| Name | Type | Parent table | Child table | Lookup / intersect | On delete |\n|---|---|---|---|---|---|"
        );
        for r in &s.relationships {
            let _ = writeln!(
                o,
                "| `{}` | {} | {} | {} | `{}` | {} |",
                r.name,
                r.kind,
                cell(&r.referenced),
                cell(&r.referencing),
                r.lookup,
                cell(&r.cascade_delete)
            );
        }
        o.push('\n');
    }
    o.push_str(FOOTER);
    o
}

fn is_system_lookup(lookup: &str) -> bool {
    let l = lookup.to_lowercase();
    DEFAULT_LOOKUPS.contains(&l.as_str()) || l == "regardingobjectid" || l == "activityid"
}

fn er_name(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

// ---------- apps.md ----------

fn apps(s: &Solution) -> String {
    let mut o = String::from("# Apps\n\n[Back to overview](README.md)\n\n");
    for a in &s.canvas_apps {
        let _ = writeln!(o, "## {} (canvas app)\n", a.display_name);
        if !a.description.is_empty() {
            let _ = writeln!(o, "{}\n", a.description);
        }
        let _ = writeln!(o, "- Name: `{}`", a.name);
        if !a.connectors.is_empty() {
            let _ = writeln!(o, "- Connectors: {}", a.connectors.join(", "));
        }
        if !a.tables.is_empty() {
            let _ = writeln!(
                o,
                "- Dataverse tables: {}",
                a.tables
                    .iter()
                    .map(|t| format!("`{t}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
        o.push('\n');
    }
    for a in &s.model_driven_apps {
        let _ = writeln!(
            o,
            "## {} (model-driven app)\n",
            if a.display_name.is_empty() {
                &a.unique_name
            } else {
                &a.display_name
            }
        );
        let _ = writeln!(o, "- Unique name: `{}`", a.unique_name);
        if !a.tables.is_empty() {
            let _ = writeln!(
                o,
                "- Tables: {}",
                a.tables
                    .iter()
                    .map(|t| format!("`{t}`"))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
        }
        o.push('\n');
    }
    o.push_str(FOOTER);
    o
}

// ---------- configuration.md ----------

fn configuration(s: &Solution) -> String {
    let mut o = String::from("# Configuration\n\n[Back to overview](README.md)\n\n");
    if !s.environment_variables.is_empty() {
        let _ = writeln!(o, "## Environment variables\n");
        let _ = writeln!(
            o,
            "| Display name | Schema name | Type | Default value | Required | Description |\n|---|---|---|---|:-:|---|"
        );
        for e in &s.environment_variables {
            let _ = writeln!(
                o,
                "| {} | `{}` | {} | {} | {} | {} |",
                cell(&e.display_name),
                e.schema_name,
                e.var_type,
                cell(e.default_value.as_deref().unwrap_or("")),
                if e.required { "✔" } else { "" },
                cell(&e.description)
            );
        }
        o.push('\n');
    }
    if !s.connection_references.is_empty() {
        let _ = writeln!(o, "## Connection references\n");
        let _ = writeln!(
            o,
            "| Display name | Logical name | Connector |\n|---|---|---|"
        );
        for c in &s.connection_references {
            let _ = writeln!(
                o,
                "| {} | `{}` | {} |",
                cell(&c.display_name),
                c.logical_name,
                cell(&c.connector)
            );
        }
        o.push('\n');
    }
    if !s.option_sets.is_empty() {
        let _ = writeln!(o, "## Choices\n");
        for c in &s.option_sets {
            let scope = if c.is_global { "global" } else { "local" };
            let _ = writeln!(o, "### {} (`{}`, {scope})\n", c.display_name, c.name);
            let _ = writeln!(o, "| Value | Label |\n|---:|---|");
            for (v, l) in &c.options {
                let _ = writeln!(o, "| {v} | {} |", cell(l));
            }
            o.push('\n');
        }
    }
    if !s.security_roles.is_empty() {
        let _ = writeln!(o, "## Security roles\n");
        for r in &s.security_roles {
            let _ = writeln!(o, "### {}\n", r.name);
            let _ = writeln!(o, "{} privileges.\n", r.privileges.len());
            let _ = writeln!(o, "| Privilege | Level |\n|---|---|");
            for (p, l) in &r.privileges {
                let _ = writeln!(o, "| `{p}` | {l} |");
            }
            o.push('\n');
        }
    }
    if !s.web_resources.is_empty() {
        let _ = writeln!(o, "## Web resources\n");
        let _ = writeln!(o, "| Name | Display name | Type |\n|---|---|---|");
        for w in &s.web_resources {
            let _ = writeln!(
                o,
                "| `{}` | {} | {} |",
                w.name,
                cell(&w.display_name),
                w.kind
            );
        }
        o.push('\n');
    }
    o.push_str(FOOTER);
    o
}

// ---------- flows/<name>.md ----------

fn flow(f: &Flow) -> String {
    let mut o = String::new();
    let _ = writeln!(o, "# {}\n\n[Back to overview](../README.md)\n", f.name);
    if !f.description.is_empty() {
        let _ = writeln!(o, "{}\n", f.description);
    }
    let _ = writeln!(o, "| Property | Value |\n|---|---|");
    if !f.id.is_empty() {
        let _ = writeln!(o, "| Flow ID | `{}` |", f.id);
    }
    if let Some(t) = &f.trigger {
        let _ = writeln!(
            o,
            "| Trigger | {} ({}) |",
            friendly(&t.name),
            describe_type(t)
        );
        if let Some(e) = &t.expression {
            let _ = writeln!(o, "| Schedule | `{}` |", cell(e));
        }
    }
    let n: usize = f.actions.iter().map(Action::count).sum();
    let _ = writeln!(o, "| Actions | {n} |");
    if !f.connectors.is_empty() {
        let _ = writeln!(o, "| Connectors | {} |", f.connectors.join(", "));
    }
    o.push('\n');

    if !f.parameters.is_empty() {
        let _ = writeln!(o, "## Parameters\n\n| Name | Type |\n|---|---|");
        for (k, t) in &f.parameters {
            let _ = writeln!(o, "| {} | {} |", cell(k), cell(t));
        }
        o.push('\n');
    }

    // Diagram
    let _ = writeln!(o, "## Flow diagram\n\n```mermaid\nflowchart TD");
    let mut g = Graph::default();
    let root = g.node(
        "trigger",
        &f.trigger
            .as_ref()
            .map(|t| friendly(&t.name))
            .unwrap_or("Trigger".into()),
        Shape::Stadium,
    );
    g.siblings(&f.actions, &root, "");
    o.push_str(&g.out);
    let _ = writeln!(o, "```\n");

    // Action list
    let _ = writeln!(o, "## Actions\n");
    let mut counter = 0;
    action_list(&f.actions, 0, &mut counter, &mut o);
    o.push('\n');
    o.push_str(FOOTER);
    o
}

fn describe_type(a: &Action) -> String {
    match (&a.connector, &a.operation) {
        (Some(c), Some(op)) => format!("{}: {}", c, op),
        (Some(c), None) => c.clone(),
        _ => a.action_type.clone(),
    }
}

fn action_list(actions: &[Action], depth: usize, counter: &mut usize, o: &mut String) {
    for a in actions {
        *counter += 1;
        let indent = "  ".repeat(depth);
        let _ = write!(
            o,
            "{indent}- **{}** — {}",
            friendly(&a.name),
            describe_type(a)
        );
        if let Some(e) = &a.expression {
            let short: String = e.chars().take(120).collect();
            let more = if e.chars().count() > 120 { "…" } else { "" };
            let _ = write!(o, " — `{}{more}`", short.replace('`', "'"));
        }
        if let Some(d) = &a.description {
            let _ = write!(o, " — _{}_", d.replace('\n', " "));
        }
        o.push('\n');
        for (label, children) in &a.branches {
            if children.is_empty() {
                continue;
            }
            if label.is_empty() {
                action_list(children, depth + 1, counter, o);
            } else {
                let _ = writeln!(o, "{indent}  - _{label}:_");
                action_list(children, depth + 2, counter, o);
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Shape {
    Stadium,
    Box,
    Diamond,
    Hexagon,
}

#[derive(Default)]
struct Graph {
    out: String,
    n: usize,
}

impl Graph {
    fn node(&mut self, _key: &str, label: &str, shape: Shape) -> String {
        self.n += 1;
        let id = format!("n{}", self.n);
        let l = mm(label);
        let (a, b) = match shape {
            Shape::Stadium => ("([\"", "\"])"),
            Shape::Box => ("[\"", "\"]"),
            Shape::Diamond => ("{\"", "\"}"),
            Shape::Hexagon => ("{{\"", "\"}}"),
        };
        let _ = writeln!(self.out, "    {id}{a}{l}{b}");
        id
    }

    fn edge(&mut self, from: &str, to: &str, label: &str) {
        if label.is_empty() {
            let _ = writeln!(self.out, "    {from} --> {to}");
        } else {
            let _ = writeln!(self.out, "    {from} -->|\"{}\"| {to}", mm(label));
        }
    }

    /// Draw a list of sibling actions. Actions without runAfter start from `parent`.
    fn siblings(&mut self, actions: &[Action], parent: &str, label: &str) {
        let mut ids: BTreeMap<&str, String> = BTreeMap::new();
        for a in actions {
            let shape = match a.action_type.to_lowercase().as_str() {
                "if" | "switch" => Shape::Diamond,
                "foreach" | "until" => Shape::Hexagon,
                _ => Shape::Box,
            };
            let text = match &a.connector {
                Some(c) => format!("{}<br/><small>{}</small>", friendly(&a.name), c),
                None => friendly(&a.name),
            };
            let id = self.node(&a.name, &text, shape);
            let preds: Vec<String> = a
                .run_after
                .iter()
                .filter_map(|r| ids.get(r.as_str()).cloned())
                .collect();
            if preds.is_empty() {
                self.edge(parent, &id, label);
            } else {
                for p in preds {
                    self.edge(&p, &id, "");
                }
            }
            for (bl, children) in &a.branches {
                if !children.is_empty() {
                    self.siblings(children, &id, bl);
                }
            }
            ids.insert(&a.name, id);
        }
    }
}
