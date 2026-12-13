//! Port of PowerDocu.FlowDocumenter/GraphBuilder.cs: flow.svg/png (top level
//! actions) and flow-detailed.svg/png (all actions).
//!
//! With Graphviz `dot` installed, the graph is the same DOT graph as in
//! PowerDocu (HTML card labels, nested clusters, compound edges). Without
//! Graphviz, a built-in layout draws the flow from top to bottom in the same
//! card style: containers as boxes, condition branches side by side
//! (green = yes, red = no), switch cases side by side with their case value.

use std::collections::{HashMap, HashSet};
use std::fmt::Write as _;
use std::path::Path;

use anyhow::Result;

use crate::common::charset::get_safe_name;
use crate::common::connectors;
use crate::doc::html::encode;
use crate::entities::flow::{ActionNode, Flow};
use crate::graph::layout::text_width;
use crate::graph::{Graph, png};

// ---------------------------------------------------------------------------
// GraphColours
// ---------------------------------------------------------------------------

pub fn colour_for_action(kind: &str) -> &'static str {
    match kind {
        "Trigger" | "Expression" => "#0077ff",
        "Compose" | "ParseJson" | "Select" | "Switch" | "Table" => "#8c6cff",
        "If" | "Foreach" | "Until" => "#484f58",
        "Scope" => "#8c3900",
        "Terminate" => "#f41700",
        "OpenApiConnection" => "#088142",
        "SetVariable"
        | "AppendToArrayVariable"
        | "InitializeVariable"
        | "IncrementVariable"
        | "AppendToStringVariable" => "#770bd6",
        "Cluster" => "#000090",
        "YesCluster" => "#88da8d",
        "NoCluster" => "#fb8981",
        _ => "blue",
    }
}

pub fn fill_colour_for_action(kind: &str) -> &'static str {
    match kind {
        "Trigger" | "Expression" => "#d9ebff",
        "Compose" | "ParseJson" | "Select" | "Switch" | "Table" => "#eee9ff",
        "If" | "Foreach" | "Until" => "#dedfe0",
        "Scope" => "#eee1d9",
        "Terminate" => "#fddcd9",
        "OpenApiConnection" => "#daece3",
        "SetVariable"
        | "AppendToArrayVariable"
        | "InitializeVariable"
        | "IncrementVariable"
        | "AppendToStringVariable" => "#ebdbf9",
        "Cluster" | "ApiConnection" => "#ffffff",
        "YesCluster" => "#88da8d",
        "NoCluster" => "#fb8981",
        _ => "white",
    }
}

/// generateMultiLineText: lines of at most about 65 characters.
pub fn multi_line_text(text: &str) -> Vec<String> {
    let mut lines = vec![String::new()];
    let mut len = 0;
    for w in text.split(' ') {
        len += w.chars().count() + 1;
        if len >= 65 {
            lines.push(String::new());
            len = 0;
        }
        let l = lines.last_mut().unwrap();
        l.push_str(w);
        l.push(' ');
    }
    lines
}

fn card_html(accent: &str, inner: &str) -> String {
    format!(
        "<table border=\"2\" cellborder=\"0\" cellspacing=\"0\" cellpadding=\"6\" color=\"{accent}\" bgcolor=\"white\" style=\"rounded\"><tr><td>{inner}</td></tr></table>"
    )
}

/// HttpUtility.HtmlEncode
fn henc(s: &str) -> String {
    encode(s)
}

/// Card content of a node, as text lines: (name, small lines, icon).
struct Card {
    name: String,
    small: Vec<String>,
    accent: &'static str,
    icon: Option<String>,
}

fn icon_32(folder: &Path, connector: &str) -> Option<std::path::PathBuf> {
    let src = connectors::icon_file(connector)?;
    let stem = src.file_stem()?.to_string_lossy().into_owned();
    let dest = folder.join(format!("{stem}32.png"));
    if !dest.exists() && !connectors::convert_to_32(&src, &dest) {
        return None;
    }
    Some(dest)
}

fn trigger_card(flow: &Flow, folder: &Path) -> Card {
    let t = flow.trigger.clone().unwrap_or_default();
    let icon = (!t.connector.is_empty())
        .then(|| icon_32(folder, &t.connector))
        .flatten()
        .map(|p| p.to_string_lossy().into_owned());
    let mut small = Vec::new();
    if !t.description.is_empty() {
        let mut lines = multi_line_text(&t.description);
        if icon.is_none() {
            lines.first_mut().unwrap().insert(0, '(');
            lines.last_mut().unwrap().push(')');
        }
        small = lines;
    }
    Card {
        name: get_safe_name(&t.name),
        small,
        accent: colour_for_action("Trigger"),
        icon,
    }
}

fn action_card(a: &ActionNode, folder: &Path) -> Card {
    let icon = (!a.connection.is_empty())
        .then(|| icon_32(folder, &a.connection))
        .flatten()
        .map(|p| p.to_string_lossy().into_owned());
    let small = if !a.description.is_empty() {
        multi_line_text(&a.description)
    } else if icon.is_none() && a.kind == "Switch" {
        let mut l = multi_line_text(&a.expression);
        l.first_mut().unwrap().insert(0, '(');
        l.last_mut().unwrap().push(')');
        l
    } else {
        Vec::new()
    };
    Card {
        name: get_safe_name(&a.name),
        small,
        accent: colour_for_action(&a.kind),
        icon,
    }
}

impl Card {
    /// The HTML label of GraphBuilder.
    fn html(&self, upper_font: bool) -> String {
        let font = if upper_font {
            "FONT POINT-SIZE"
        } else {
            "font point-size"
        };
        let close = if upper_font { "FONT" } else { "font" };
        let small = self
            .small
            .iter()
            .map(|l| henc(l))
            .collect::<Vec<_>>()
            .join("<br/>");
        let inner = match &self.icon {
            Some(icon) => {
                let mut s = format!(
                    "<table border=\"0\" cellspacing=\"0\" cellpadding=\"0\"><tr><td><img src=\"{icon}\" /></td><td> {}</td></tr>",
                    self.name
                );
                if !self.small.is_empty() {
                    s.push_str(&format!(
                        "<tr><td></td><td><{font}=\"10\">{small}</{close}></td></tr>"
                    ));
                }
                s.push_str("</table>");
                s
            }
            None if self.small.is_empty() => self.name.clone(),
            None => format!("{}<br/><{font}=\"10\">{small}</{close}>", self.name),
        };
        card_html(self.accent, &inner)
    }
}

// ---------------------------------------------------------------------------
// DOT graph (faithful port of buildGraph / addNodesToGraph / addEdgesToGraph)
// ---------------------------------------------------------------------------

struct Builder<'a> {
    flow: &'a Flow,
    folder: &'a Path,
    detailed: bool,
    g: Graph,
    node_cluster: HashMap<usize, usize>,
    cluster_parent: HashMap<usize, usize>,
    in_graph: HashSet<String>,
    edges: HashSet<String>,
}

impl<'a> Builder<'a> {
    fn act(&self, a: usize) -> &'a ActionNode {
        &self.flow.actions.nodes[a]
    }

    fn style_cluster(&mut self, c: usize, kind: &str) {
        self.g.cluster_attr(c, "style", "filled");
        self.g
            .cluster_attr(c, "fillcolor", fill_colour_for_action(kind));
        self.g.cluster_attr(c, "color", colour_for_action(kind));
    }

    fn sub_in(&mut self, parent: usize, name: &str) -> usize {
        let c = self.g.subgraph_in(Some(parent), name);
        self.cluster_parent.entry(c).or_insert(parent);
        c
    }

    fn add_nodes(&mut self, a: usize, parent: Option<usize>, current: Option<usize>, top: bool) {
        let node = self.act(a);
        let safe = get_safe_name(&node.name);
        if !self.in_graph.insert(safe.clone()) {
            return;
        }
        let n = self.g.node(None, &safe);
        self.g.node_attr(n, "shape", "plaintext");
        self.g.node_attr(n, "margin", "0");
        let card = action_card(node, self.folder);
        self.g.node_html_label(n, &card.html(false));
        let mut cluster = None;
        if node.subactions.len() + node.elseactions.len() > 0 {
            let cname = format!("cluster_{safe}");
            let c = match (current, parent) {
                (Some(cur), _) => self.sub_in(cur, &cname),
                (None, None) => self.g.subgraph_in(None, &cname),
                (None, Some(p)) => self.sub_in(p, &cname),
            };
            self.style_cluster(c, "Cluster");
            self.g.add_to_cluster(c, n);
            self.node_cluster.entry(n).or_insert(c);
            cluster = Some(c);
            if self.detailed {
                for &s in &node.subactions {
                    if !node.elseactions.is_empty() {
                        let yes = self.sub_in(c, &format!("cluster_yes{safe}"));
                        self.style_cluster(yes, "YesCluster");
                        self.add_nodes(s, parent, Some(yes), false);
                    } else {
                        self.add_nodes(s, None, Some(c), false);
                    }
                }
                for &e in &node.elseactions {
                    let no = self.sub_in(c, &format!("cluster_no{safe}"));
                    self.style_cluster(no, "NoCluster");
                    self.add_nodes(e, parent, Some(no), false);
                }
            }
        } else if let Some(cur) = current {
            self.g.add_to_cluster(cur, n);
            self.node_cluster.entry(n).or_insert(cur);
        }
        for &nb in &node.neighbours {
            self.add_nodes(nb, if top { None } else { cluster }, current, top);
        }
    }

    // `parent` and `current` only pass through, as in PowerDocu (cluster names are global).
    #[allow(clippy::only_used_in_recursion)]
    fn add_edges(
        &mut self,
        a: usize,
        prev: usize,
        parent: Option<usize>,
        current: Option<usize>,
        top: bool,
    ) {
        let node = self.act(a);
        let safe = get_safe_name(&node.name);
        if !self.in_graph.insert(safe.clone()) {
            return;
        }
        let Some(cur) = self.g.find_node(&safe) else {
            return;
        };
        let mut cluster = None;
        if node.subactions.len() + node.elseactions.len() > 0 {
            cluster = self.g.find_cluster(&format!("cluster_{safe}"));
            if self.detailed {
                for &s in &node.subactions {
                    if !node.elseactions.is_empty() {
                        let yes = self.g.find_cluster(&format!("cluster_yes{safe}"));
                        self.add_edges(s, cur, parent, yes, false);
                    } else {
                        self.add_edges(s, cur, None, cluster, false);
                    }
                }
                for &e in &node.elseactions {
                    let no = self.g.find_cluster(&format!("cluster_no{safe}"));
                    self.add_edges(e, cur, parent, no, false);
                }
            }
        }
        let prev_name = self.g.nodes[prev].name.clone();
        let edge_name = format!("Edge {prev_name}-{safe}");
        let preceding = self.flow.actions.preceding(a);
        let names = |p: &usize| self.flow.actions.nodes[*p].name.clone();
        if (preceding.is_empty() || (preceding.len() == 1 && names(&preceding[0]) == prev_name))
            && !self.edges.contains(&edge_name)
        {
            let pn = preceding.iter().copied().find(|p| names(p) == prev_name);
            let mut label = None;
            if let Some(p) = node.parent {
                let pa = self.act(p);
                if pa.kind == "Switch" && pa.name == prev_name {
                    label = pa.switch_value(a).map(str::to_string);
                }
            }
            self.create_edge(cur, prev, a, pn, &edge_name, label);
        } else if !preceding.is_empty() && !self.edges.contains(&edge_name) {
            for p in preceding {
                let pname = names(&p);
                let en = format!("Edge {pname}-{safe}");
                if let Some(pn) = self.g.find_node(&get_safe_name(&pname)) {
                    self.create_edge(cur, pn, a, Some(p), &en, None);
                }
            }
        }
        for &nb in &node.neighbours {
            self.add_edges(nb, cur, if top { None } else { cluster }, current, top);
        }
    }

    fn cluster_nodes(&self, c: usize) -> Vec<usize> {
        (0..self.g.nodes.len())
            .filter(|&n| {
                let mut k = self.g.nodes[n].cluster;
                while let Some(x) = k {
                    if x == c {
                        return true;
                    }
                    k = self.g.clusters[x].parent;
                }
                false
            })
            .collect()
    }

    /// Invisible node at the bottom of `pc`, connected to all end nodes of it.
    fn invisible_tail(&mut self, pc: usize, suffix: &str) -> usize {
        let name = format!("invisnode{}{suffix}", self.g.clusters[pc].name);
        let inv = self.g.node(Some(pc), &name);
        for (k, v) in [
            ("style", "invis"),
            ("margin", "0"),
            ("width", "0"),
            ("height", "0"),
            ("shape", "point"),
        ] {
            self.g.node_attr(inv, k, v);
        }
        for cn in self.cluster_nodes(pc) {
            let cname = self.g.nodes[cn].name.clone();
            if let Some(ca) = self.flow.actions.find(&cname) {
                let x = self.act(ca);
                if x.neighbours.len() + x.subactions.len() + x.elseactions.len() == 0 {
                    let key = format!("{cname}-{name}");
                    let e = self.g.edge(cn, inv, &key);
                    self.g.edge_attr(e, "style", "invis");
                }
            }
        }
        inv
    }

    fn create_edge(
        &mut self,
        cur: usize,
        prev: usize,
        a: usize,
        preceding: Option<usize>,
        name: &str,
        label: Option<String>,
    ) {
        let pc = self.node_cluster.get(&prev).copied();
        let cc = self.node_cluster.get(&cur).copied();
        let cname = |b: &Self, c: usize| b.g.clusters[c].name.clone();
        let e;
        match (pc, cc) {
            (Some(pc), Some(cc)) if pc != cc => {
                let ccp = self.cluster_parent.get(&cc).copied();
                let pcp = self.cluster_parent.get(&pc).copied();
                let prev_is_preceding = preceding
                    .map(|p| self.act(p).name == self.g.nodes[prev].name)
                    .unwrap_or(false);
                let invis = |b: &mut Self| -> usize {
                    let suffix = if pcp == Some(cc) {
                        b.g.nodes[cur].name.clone()
                    } else {
                        cname(b, cc)
                    };
                    let inv = b.invisible_tail(pc, &suffix);
                    let e = b.g.edge(inv, cur, name);
                    if pcp != Some(cc) {
                        let n = cname(b, cc);
                        b.g.edge_attr(e, "lhead", &n);
                    }
                    let n = cname(b, pc);
                    b.g.edge_attr(e, "ltail", &n);
                    e
                };
                if ccp == Some(pc) {
                    e = self.g.edge(prev, cur, name);
                    let n = cname(self, cc);
                    self.g.edge_attr(e, "lhead", &n);
                } else if ccp.is_none() || prev_is_preceding || Some(cc) == pcp {
                    e = invis(self);
                } else {
                    let ccpp = ccp.and_then(|c| self.cluster_parent.get(&c).copied());
                    let pcpp = pcp.and_then(|c| self.cluster_parent.get(&c).copied());
                    if ccpp != pcpp {
                        let (mut p1, mut p2) = (ccp, ccpp);
                        while p2 != Some(pc) {
                            let Some(x) = p2 else { break };
                            p1 = Some(x);
                            p2 = self.cluster_parent.get(&x).copied();
                        }
                        e = self.g.edge(prev, cur, name);
                        if let Some(p1) = p1 {
                            let n = cname(self, p1);
                            self.g.edge_attr(e, "lhead", &n);
                        }
                    } else {
                        e = invis(self);
                    }
                }
            }
            (Some(_), Some(_)) => e = self.g.edge(prev, cur, name),
            (Some(pc), None) => {
                let suffix = self.g.nodes[cur].name.clone();
                let inv = self.invisible_tail(pc, &suffix);
                e = self.g.edge(inv, cur, name);
                let n = cname(self, pc);
                self.g.edge_attr(e, "ltail", &n);
            }
            (None, Some(cc)) => {
                e = self.g.edge(prev, cur, name);
                let n = cname(self, cc);
                self.g.edge_attr(e, "lhead", &n);
            }
            (None, None) => e = self.g.edge(prev, cur, name),
        }
        if let Some(p) = preceding
            && let Some(conds) = self.act(p).run_after_conditions(a)
            && !conds.iter().any(|c| c == "Succeeded")
        {
            self.g.edge_attr(e, "style", "dotted");
            self.g.edge_attr(e, "color", "red");
        }
        if let Some(l) = label {
            self.g.edge_attr(e, "label", &l);
        }
        self.edges.insert(name.to_string());
    }
}

/// The DOT graph of a flow (buildGraph).
pub fn dot_graph(flow: &Flow, folder: &Path, detailed: bool) -> Graph {
    let mut b = Builder {
        flow,
        folder,
        detailed,
        g: Graph::new(true, &get_safe_name(&flow.name)),
        node_cluster: HashMap::new(),
        cluster_parent: HashMap::new(),
        in_graph: HashSet::new(),
        edges: HashSet::new(),
    };
    b.g.graph_attr("compound", "true");
    b.g.graph_attr("fontname", "helvetica");
    b.g.node_default("fontname", "helvetica");
    let tname = get_safe_name(
        &flow
            .trigger
            .as_ref()
            .map(|t| t.name.clone())
            .unwrap_or_default(),
    );
    let t = b.g.node(None, &tname);
    b.g.node_attr(t, "shape", "plaintext");
    b.g.node_attr(t, "margin", "0");
    let tc = trigger_card(flow, folder);
    b.g.node_html_label(t, &tc.html(true));
    for &r in &flow.actions.roots {
        b.add_nodes(r, None, None, true);
        b.in_graph = HashSet::new();
        b.add_edges(r, t, None, None, true);
    }
    b.g
}

/// Embed `<image xlink:href="file">` pictures as base64 data (generateImageFiles).
fn embed_images(svg: &str) -> String {
    let re = regex::Regex::new(r#"xlink:href="([^"]+\.png)""#).unwrap();
    re.replace_all(svg, |c: &regex::Captures| match std::fs::read(&c[1]) {
        Ok(bytes) => format!("xlink:href=\"data:image/png;base64,{}\"", base64(&bytes)),
        Err(_) => c[0].to_string(),
    })
    .into_owned()
}

pub fn base64(data: &[u8]) -> String {
    const T: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut o = String::with_capacity(data.len().div_ceil(3) * 4);
    for ch in data.chunks(3) {
        let b = [ch[0], *ch.get(1).unwrap_or(&0), *ch.get(2).unwrap_or(&0)];
        let n = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
        for i in 0..4 {
            if i <= ch.len() {
                o.push(T[((n >> (18 - 6 * i)) & 63) as usize] as char);
            } else {
                o.push('=');
            }
        }
    }
    o
}

/// buildTopLevelGraph + buildDetailedGraph: write flow(.svg|.png) and
/// flow-detailed(.svg|.png) into `folder`.
pub fn build(flow: &Flow, folder: &Path) -> Result<()> {
    std::fs::create_dir_all(folder)?;
    for detailed in [false, true] {
        let base = folder.join(if detailed { "flow-detailed" } else { "flow" });
        let g = dot_graph(flow, folder, detailed);
        let svg = match g.render_svg_dot() {
            Some(svg) => embed_images(&svg),
            None => builtin::render(flow, folder, detailed),
        };
        std::fs::write(base.with_extension("svg"), &svg)?;
        if let Some(p) = png::svg_to_png(&svg) {
            std::fs::write(base.with_extension("png"), p)?;
        }
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Built-in layout (no Graphviz)
// ---------------------------------------------------------------------------

mod builtin {
    use super::*;

    const FONT: &str = "Helvetica,Arial,sans-serif";
    const FS: f64 = 14.0;
    const FS_SMALL: f64 = 10.0;
    const PAD: f64 = 12.0;
    const HGAP: f64 = 24.0;
    const VGAP: f64 = 36.0;

    #[derive(Clone, Copy, Default)]
    struct Pt {
        x: f64,
        y: f64,
    }

    struct Ctx<'a> {
        flow: &'a Flow,
        folder: &'a Path,
        detailed: bool,
        sizes: HashMap<usize, (f64, f64)>,
        /// (top centre, bottom centre) of each placed action (container: its box).
        anchors: HashMap<usize, (Pt, Pt)>,
        shapes: String,
        lines: String,
    }

    fn card_size(c: &Card) -> (f64, f64) {
        // text_width is for Helvetica; the PNG may use a wider font (DejaVu Sans).
        let icon_w = if c.icon.is_some() { 36.0 } else { 0.0 };
        let mut w = text_width(&c.name, FS) * 1.15 + icon_w;
        for l in &c.small {
            w = w.max(text_width(l.trim_end(), FS_SMALL) * 1.15 + icon_w);
        }
        let mut h = FS * 1.25;
        if c.icon.is_some() {
            h = h.max(32.0);
        }
        h += c.small.len() as f64 * FS_SMALL * 1.25;
        (w.max(60.0) + 2.0 * 8.0, h + 2.0 * 8.0)
    }

    impl<'a> Ctx<'a> {
        fn node(&self, a: usize) -> &'a ActionNode {
            &self.flow.actions.nodes[a]
        }
        fn card(&self, a: usize) -> Card {
            action_card(self.node(a), self.folder)
        }
        fn is_container(&self, a: usize) -> bool {
            let n = self.node(a);
            n.subactions.len() + n.elseactions.len() > 0
        }

        /// Ranks of a scope: longest path over the run-after edges inside it.
        fn ranks(&self, members: &[usize]) -> Vec<Vec<usize>> {
            let set: HashSet<usize> = members.iter().copied().collect();
            let mut rank: HashMap<usize, usize> = HashMap::new();
            let mut changed = true;
            for &m in members {
                rank.insert(m, 0);
            }
            let mut guard = 0;
            while changed && guard <= members.len() {
                changed = false;
                guard += 1;
                for &m in members {
                    let r = rank[&m];
                    for &nb in &self.node(m).neighbours {
                        if set.contains(&nb) && rank[&nb] < r + 1 {
                            rank.insert(nb, r + 1);
                            changed = true;
                        }
                    }
                }
            }
            let max = rank.values().copied().max().unwrap_or(0);
            let mut rows: Vec<Vec<usize>> = vec![Vec::new(); max + 1];
            for &m in members {
                rows[rank[&m]].push(m);
            }
            for r in &mut rows {
                r.sort_by_key(|&a| self.node(a).order);
            }
            rows.retain(|r| !r.is_empty());
            // Barycenter ordering: put each node under its predecessors.
            for i in 1..rows.len() {
                let (before, after) = rows.split_at_mut(i);
                let prev: Vec<usize> = before.iter().flatten().copied().collect();
                let pos = |n: usize| -> f64 {
                    let ps: Vec<f64> = prev
                        .iter()
                        .filter(|&&p| self.node(p).neighbours.contains(&n))
                        .map(|&p| {
                            let row = before.iter().find(|r| r.contains(&p)).unwrap();
                            let idx = row.iter().position(|&x| x == p).unwrap() as f64;
                            (idx + 0.5) / row.len() as f64
                        })
                        .collect();
                    if ps.is_empty() {
                        f64::MAX
                    } else {
                        ps.iter().sum::<f64>() / ps.len() as f64
                    }
                };
                let row = &mut after[0];
                let keys: HashMap<usize, f64> = row.iter().map(|&n| (n, pos(n))).collect();
                row.sort_by(|a, b| {
                    keys[a]
                        .partial_cmp(&keys[b])
                        .unwrap_or(std::cmp::Ordering::Equal)
                });
            }
            rows
        }

        fn scope_size(&mut self, members: &[usize]) -> (f64, f64) {
            let rows = self.ranks(members);
            let (mut w, mut h) = (0.0f64, 0.0);
            for (i, r) in rows.iter().enumerate() {
                let mut rw = 0.0;
                let mut rh = 0.0f64;
                for (j, &a) in r.iter().enumerate() {
                    let (iw, ih) = self.size(a);
                    rw += iw + if j > 0 { HGAP } else { 0.0 };
                    rh = rh.max(ih);
                }
                w = w.max(rw);
                h += rh + if i > 0 { VGAP } else { 0.0 };
            }
            (w, h)
        }

        fn branches(&self, a: usize) -> (Vec<usize>, Vec<usize>) {
            let n = self.node(a);
            (n.subactions.clone(), n.elseactions.clone())
        }

        fn size(&mut self, a: usize) -> (f64, f64) {
            if let Some(s) = self.sizes.get(&a) {
                return *s;
            }
            let (cw, ch) = card_size(&self.card(a));
            let s = if !self.is_container(a) {
                (cw, ch)
            } else if !self.detailed {
                (cw + 2.0 * PAD, ch + 2.0 * PAD)
            } else {
                let (yes, no) = self.branches(a);
                let (bw, bh) = if no.is_empty() {
                    self.scope_size(&yes)
                } else {
                    let mut w = 0.0;
                    let mut h = 0.0f64;
                    let mut n = 0;
                    for list in [&yes, &no] {
                        if list.is_empty() {
                            continue;
                        }
                        let (sw, sh) = self.scope_size(list);
                        w += sw + 2.0 * PAD + if n > 0 { HGAP } else { 0.0 };
                        h = h.max(sh + 2.0 * PAD);
                        n += 1;
                    }
                    (w, h)
                };
                (cw.max(bw) + 2.0 * PAD, PAD + ch + VGAP + bh + PAD)
            };
            self.sizes.insert(a, s);
            s
        }

        fn draw_card(&mut self, c: &Card, x: f64, y: f64, w: f64, h: f64) {
            let _ = writeln!(
                self.shapes,
                r#"<g class="node"><rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" rx="6" fill="white" stroke="{}" stroke-width="2"/>"#,
                c.accent
            );
            let mut tx = x + 8.0;
            let mut ty = y + 8.0 + FS;
            if let Some(icon) = &c.icon {
                if let Ok(bytes) = std::fs::read(icon) {
                    let _ = writeln!(
                        self.shapes,
                        r#"<image x="{tx:.1}" y="{:.1}" width="32" height="32" xlink:href="data:image/png;base64,{}"/>"#,
                        y + 8.0,
                        base64(&bytes)
                    );
                }
                tx += 36.0;
                ty = y + 8.0 + 16.0 + FS * 0.35;
            }
            let _ = writeln!(
                self.shapes,
                r#"<text x="{tx:.1}" y="{ty:.1}" font-family="{FONT}" font-size="{FS}">{}</text>"#,
                encode(&c.name)
            );
            let mut sy = if c.icon.is_some() { y + 8.0 + 32.0 } else { ty } + 2.0;
            for l in &c.small {
                sy += FS_SMALL * 1.25;
                let _ = writeln!(
                    self.shapes,
                    r##"<text x="{tx:.1}" y="{sy:.1}" font-family="{FONT}" font-size="{FS_SMALL}" fill="#333333">{}</text>"##,
                    encode(l.trim_end())
                );
            }
            self.shapes.push_str("</g>\n");
        }

        fn draw_box(&mut self, x: f64, y: f64, w: f64, h: f64, kind: &str) {
            let _ = writeln!(
                self.shapes,
                r#"<g class="cluster"><rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" fill="{}" stroke="{}"/></g>"#,
                fill_colour_for_action(kind),
                colour_for_action(kind)
            );
        }

        /// Place an action at (x, y) (top left of its block).
        fn place(&mut self, a: usize, x: f64, y: f64) {
            let (w, h) = self.size(a);
            let card = self.card(a);
            let (cw, ch) = card_size(&card);
            if !self.is_container(a) {
                self.draw_card(&card, x, y, cw, ch);
                self.anchors.insert(
                    a,
                    (
                        Pt { x: x + w / 2.0, y },
                        Pt {
                            x: x + w / 2.0,
                            y: y + h,
                        },
                    ),
                );
                return;
            }
            self.draw_box(x, y, w, h, "Cluster");
            let cx = x + (w - cw) / 2.0;
            self.draw_card(&card, cx, y + PAD, cw, ch);
            self.anchors.insert(
                a,
                (
                    Pt { x: x + w / 2.0, y },
                    Pt {
                        x: x + w / 2.0,
                        y: y + h,
                    },
                ),
            );
            if !self.detailed {
                return;
            }
            let header_bottom = Pt {
                x: x + w / 2.0,
                y: y + PAD + ch,
            };
            let top = y + PAD + ch + VGAP;
            let (yes, no) = self.branches(a);
            let mut entries: Vec<(usize, Option<String>)> = Vec::new();
            if no.is_empty() {
                let (sw, _) = self.scope_size(&yes);
                self.place_scope(&yes, x + (w - sw) / 2.0, top);
                for r in self.scope_roots(&yes) {
                    let label = self.node(a).switch_value(r).map(str::to_string);
                    entries.push((r, label));
                }
            } else {
                let mut parts = Vec::new();
                for (list, kind) in [(&yes, "YesCluster"), (&no, "NoCluster")] {
                    if !list.is_empty() {
                        let (sw, sh) = self.scope_size(list);
                        parts.push((list.clone(), kind, sw + 2.0 * PAD, sh + 2.0 * PAD));
                    }
                }
                let total: f64 =
                    parts.iter().map(|p| p.2).sum::<f64>() + HGAP * (parts.len() as f64 - 1.0);
                let bh = parts.iter().map(|p| p.3).fold(0.0, f64::max);
                let mut px = x + (w - total) / 2.0;
                for (list, kind, pw, _) in parts {
                    self.draw_box(px, top, pw, bh, kind);
                    self.place_scope(&list, px + PAD, top + PAD);
                    for r in self.scope_roots(&list) {
                        entries.push((r, None));
                    }
                    px += pw + HGAP;
                }
            }
            for (r, label) in entries {
                let to = self.anchors[&r].0;
                self.edge(header_bottom, to, false, label.as_deref());
            }
        }

        fn scope_roots(&self, members: &[usize]) -> Vec<usize> {
            self.ranks(members).into_iter().next().unwrap_or_default()
        }

        fn place_scope(&mut self, members: &[usize], x: f64, y: f64) {
            let rows = self.ranks(members);
            let (sw, _) = self.scope_size(members);
            let mut cy = y;
            for r in &rows {
                let widths: Vec<(f64, f64)> = r.iter().map(|&a| self.size(a)).collect();
                let rw: f64 =
                    widths.iter().map(|s| s.0).sum::<f64>() + HGAP * (r.len() as f64 - 1.0);
                let rh = widths.iter().map(|s| s.1).fold(0.0, f64::max);
                let mut cx = x + (sw - rw) / 2.0;
                for (i, &a) in r.iter().enumerate() {
                    self.place(a, cx, cy);
                    cx += widths[i].0 + HGAP;
                }
                cy += rh + VGAP;
            }
            let set: HashSet<usize> = members.iter().copied().collect();
            for &m in members {
                let from = self.anchors[&m].1;
                for &nb in &self.node(m).neighbours.clone() {
                    if !set.contains(&nb) {
                        continue;
                    }
                    let to = self.anchors[&nb].0;
                    let failed = self
                        .node(m)
                        .run_after_conditions(nb)
                        .map(|c| !c.iter().any(|x| x == "Succeeded"))
                        .unwrap_or(false);
                    self.edge(from, to, failed, None);
                }
            }
        }

        fn edge(&mut self, a: Pt, b: Pt, failed: bool, label: Option<&str>) {
            let (colour, dash) = if failed {
                ("red", r#" stroke-dasharray="2,3""#)
            } else {
                ("black", "")
            };
            let tip = Pt {
                x: b.x,
                y: b.y - 1.0,
            };
            let end = Pt {
                x: tip.x,
                y: tip.y - 8.0,
            };
            let dy = ((end.y - a.y) / 2.0).max(10.0);
            let _ = writeln!(
                self.lines,
                r#"<g class="edge"><path d="M{:.1},{:.1} C{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}" fill="none" stroke="{colour}"{dash}/><polygon points="{:.1},{:.1} {:.1},{:.1} {:.1},{:.1}" fill="{colour}" stroke="{colour}"/></g>"#,
                a.x,
                a.y,
                a.x,
                a.y + dy,
                end.x,
                end.y - dy,
                end.x,
                end.y,
                tip.x - 4.0,
                end.y,
                tip.x + 4.0,
                end.y,
                tip.x,
                tip.y
            );
            if let Some(l) = label {
                let lx = end.x + 4.0;
                let ly = end.y - 4.0;
                let _ = writeln!(
                    self.lines,
                    r#"<text x="{lx:.1}" y="{ly:.1}" font-family="{FONT}" font-size="12">{}</text>"#,
                    encode(l)
                );
            }
        }
    }

    pub fn render(flow: &Flow, folder: &Path, detailed: bool) -> String {
        let mut c = Ctx {
            flow,
            folder,
            detailed,
            sizes: HashMap::new(),
            anchors: HashMap::new(),
            shapes: String::new(),
            lines: String::new(),
        };
        let nodes = &flow.actions.nodes;
        let top: Vec<usize> = (0..nodes.len())
            .filter(|&i| nodes[i].parent.is_none())
            .collect();
        let trig = trigger_card(flow, folder);
        let (tw, th) = card_size(&trig);
        let (sw, sh) = c.scope_size(&top);
        let width = tw.max(sw) + 16.0;
        let tx = (width - tw) / 2.0;
        c.draw_card(&trig, tx, 8.0, tw, th);
        let tb = Pt {
            x: width / 2.0,
            y: 8.0 + th,
        };
        let y0 = 8.0 + th + VGAP;
        c.place_scope(&top, (width - sw) / 2.0, y0);
        for r in c.scope_roots(&top) {
            let to = c.anchors[&r].0;
            c.edge(tb, to, false, None);
        }
        let height = if top.is_empty() {
            th + 16.0
        } else {
            y0 + sh + 8.0
        };
        format!(
            "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"no\"?>\n<svg width=\"{width:.0}pt\" height=\"{height:.0}pt\" viewBox=\"0 0 {width:.1} {height:.1}\" xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\">\n<title>{}</title>\n<rect width=\"100%\" height=\"100%\" fill=\"white\"/>\n{}{}</svg>\n",
            encode(&get_safe_name(&flow.name)),
            c.shapes,
            c.lines
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_works() {
        assert_eq!(base64(b"Man"), "TWFu");
        assert_eq!(base64(b"Ma"), "TWE=");
        assert_eq!(base64(b"M"), "TQ==");
    }

    #[test]
    fn wraps_long_text() {
        let l = multi_line_text(&"word ".repeat(30));
        assert!(l.len() > 1);
    }
}

#[cfg(test)]
mod layout_tests {
    use super::*;
    use crate::entities::flow::parse_flow;

    const FLOW: &str = r#"{ "properties": { "displayName": "Approval flow",
      "definition": {
        "triggers": { "When_an_item_is_created": { "type": "OpenApiConnection", "description": "New request in the list" } },
        "actions": {
          "Init": { "runAfter": {}, "type": "InitializeVariable" },
          "Check": { "runAfter": {"Init": ["Succeeded"]}, "type": "If",
            "actions": { "Approve": { "runAfter": {}, "type": "Compose" },
                         "Notify": { "runAfter": {"Approve": ["Succeeded"]}, "type": "OpenApiConnection" } },
            "else": { "actions": { "Reject": { "runAfter": {}, "type": "Terminate" } } } },
          "Log_error": { "runAfter": {"Check": ["Failed", "TimedOut"]}, "type": "Compose" },
          "Done": { "runAfter": {"Check": ["Succeeded"]}, "type": "Response" }
        } } } }"#;

    #[test]
    fn builtin_layout_draws_condition_branches() {
        let f = parse_flow(FLOW, "x.json").unwrap();
        let dir = std::env::temp_dir().join(format!("pdrs-flowgraph-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let svg = builtin::render(&f, &dir, true);
        assert!(svg.contains(fill_colour_for_action("YesCluster")));
        assert!(svg.contains(fill_colour_for_action("NoCluster")));
        assert!(svg.contains("stroke-dasharray")); // run after "Failed"
        assert_eq!(svg.matches("class=\"node\"").count(), 8);
        if let Ok(p) = std::env::var("PDRS_KEEP_GRAPH") {
            std::fs::write(&p, png::svg_to_png(&svg).unwrap()).unwrap();
        }
        let dot = dot_graph(&f, &dir, true).to_dot();
        assert!(dot.contains("cluster_yesCheck") && dot.contains("cluster_noCheck"));
        assert!(dot.contains("color=\"red\""));
    }
}
