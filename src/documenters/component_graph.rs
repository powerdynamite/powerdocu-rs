//! Port of SolutionComponentGraphBuilder.cs: `solution-components.svg/.png`.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

use anyhow::Result;

use crate::common::charset::get_safe_name;
use crate::context::Context;
use crate::graph::Graph;

use super::relationships::analyze;

fn node_style(kind: &str) -> (&'static str, &'static str, &'static str) {
    match kind.to_lowercase().as_str() {
        "agent" => ("#6C3483", "#ffffff", "hexagon"),
        "flow" => ("#2874A6", "#ffffff", "rectangle"),
        "canvas app" => ("#1D8348", "#ffffff", "rectangle"),
        "model-driven app" => ("#117A65", "#ffffff", "rectangle"),
        "business process flow" => ("#AF601A", "#ffffff", "octagon"),
        "desktop flow" => ("#2E86C1", "#ffffff", "rectangle"),
        "dataflow" => ("#1A5276", "#ffffff", "rectangle"),
        "table" => ("#B9770E", "#ffffff", "cylinder"),
        "connector" | "data source" => ("#7D3C98", "#ffffff", "diamond"),
        "ai model" => ("#C0392B", "#ffffff", "ellipse"),
        _ => ("#5B6770", "#ffffff", "rectangle"),
    }
}

fn edge_color(label: &str) -> &'static str {
    match label.to_lowercase().as_str() {
        "uses as tool" | "calls flow" => "#2874A6",
        "uses connector" => "#7D3C98",
        "invokes agent" | "uses ai model" => "#C0392B",
        "knowledge source" | "uses table" | "navigates to" => "#B9770E",
        "data source" => "#1D8348",
        "lookup" | "many-to-many" => "#D35400",
        "primary entity" | "stage entity" => "#AF601A",
        "uses env variable" => "#5B6770",
        "loads into" => "#1A5276",
        _ => "#666666",
    }
}

const ALLOWED: [&str; 9] = [
    "agent",
    "ai model",
    "canvas app",
    "flow",
    "model-driven app",
    "business process flow",
    "desktop flow",
    "dataflow",
    "table",
];

fn allowed(k: &str) -> bool {
    ALLOWED.contains(&k.to_lowercase().as_str())
}

pub fn build(ctx: &Context, folder: &Path) -> Result<()> {
    let (rels, all) = analyze(ctx);
    let show_all = ctx.config.showAllComponentsInGraph;
    if rels.is_empty() && !show_all {
        return Ok(());
    }
    let mut g = Graph::new(true, "SolutionComponentRelationships");
    for (k, v) in [
        ("compound", "true"),
        ("rankdir", "LR"),
        ("fontname", "helvetica"),
        ("label", "Solution Component Relationships"),
        ("labelloc", "t"),
        ("fontsize", "18"),
        ("style", ""),
        ("color", ""),
        ("fillcolor", ""),
        ("penwidth", "1"),
    ] {
        g.graph_attr(k, v);
    }
    for (k, v) in [
        ("shape", "rectangle"),
        ("style", "filled"),
        ("fillcolor", "#5B6770"),
        ("fontcolor", "#ffffff"),
        ("fontname", "helvetica"),
        ("fontsize", "11"),
        ("color", "#333333"),
        ("label", ""),
        ("penwidth", "1"),
    ] {
        g.node_default(k, v);
    }
    for (k, v) in [
        ("color", "#666666"),
        ("fontname", "helvetica"),
        ("fontsize", "9"),
        ("penwidth", "1.5"),
        ("label", ""),
    ] {
        g.edge_default(k, v);
    }

    // Type (case-insensitive key) -> (type as first seen, names)
    let mut by_type: BTreeMap<String, (String, Vec<String>)> = BTreeMap::new();
    let mut push = |kind: &str, name: &str| {
        let e = by_type
            .entry(kind.to_uppercase())
            .or_insert_with(|| (kind.to_string(), Vec::new()));
        if !e.1.iter().any(|n| n == name) {
            e.1.push(name.to_string());
        }
    };
    for r in &rels {
        if !allowed(&r.source_type) || !allowed(&r.target_type) {
            continue;
        }
        push(&r.source_type, &r.source_name);
        push(&r.target_type, &r.target_name);
    }
    if show_all {
        for c in all.iter().filter(|c| allowed(&c.kind)) {
            push(&c.kind, &c.name);
        }
    }

    let mut node_map: HashMap<String, usize> = HashMap::new();
    for (kind, names) in by_type.values() {
        let (fill, font, shape) = node_style(kind);
        let mut names = names.clone();
        names.sort_by_key(|n| n.to_uppercase());
        for name in names {
            let n = g.node(None, &get_safe_name(&format!("{kind}::{name}")));
            g.node_attr(n, "label", &name);
            g.node_attr(n, "fillcolor", fill);
            g.node_attr(n, "fontcolor", font);
            g.node_attr(n, "shape", shape);
            node_map.insert(format!("{kind}::{name}"), n);
        }
    }

    if !by_type.is_empty() {
        let legend = g.subgraph("cluster_legend");
        for (k, v) in [
            ("label", "Legend"),
            ("style", "rounded"),
            ("color", "#999999"),
            ("fontname", "helvetica"),
            ("fontsize", "12"),
        ] {
            g.cluster_attr(legend, k, v);
        }
        let mut prev: Option<usize> = None;
        for (kind, _) in by_type.values() {
            let (fill, font, shape) = node_style(kind);
            let n = g.node(Some(legend), &get_safe_name(&format!("legend_{kind}")));
            g.node_attr(n, "label", kind);
            g.node_attr(n, "fillcolor", fill);
            g.node_attr(n, "fontcolor", font);
            g.node_attr(n, "shape", shape);
            g.node_attr(n, "fontsize", "9");
            if let Some(p) = prev {
                let e = g.edge(p, n, &get_safe_name(&format!("legend_edge_{kind}")));
                g.edge_attr(e, "color", "transparent");
                g.edge_attr(e, "label", "");
            }
            prev = Some(n);
        }
    }

    let mut edge_set = HashSet::new();
    for r in &rels {
        if !allowed(&r.source_type) || !allowed(&r.target_type) {
            continue;
        }
        let key = format!(
            "{}::{} -> {}::{} [{}]",
            r.source_type, r.source_name, r.target_type, r.target_name, r.label
        );
        if !edge_set.insert(key.clone()) {
            continue;
        }
        let (Some(&a), Some(&b)) = (
            node_map.get(&format!("{}::{}", r.source_type, r.source_name)),
            node_map.get(&format!("{}::{}", r.target_type, r.target_name)),
        ) else {
            continue;
        };
        let color = edge_color(&r.label);
        let e = g.edge(a, b, &get_safe_name(&key));
        g.edge_attr(e, "color", color);
        g.edge_attr(e, "label", &r.label);
        g.edge_attr(e, "fontcolor", color);
    }
    std::fs::create_dir_all(folder)?;
    g.write_files(&folder.join("solution-components"))
}
