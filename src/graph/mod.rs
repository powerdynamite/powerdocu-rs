//! A small graph model with the parts of the Graphviz API that PowerDocu uses
//! (Rubjerg.Graphviz: root graph, clusters, nodes, edges and attributes).
//!
//! `render_svg` uses the Graphviz `dot` program if it is installed, so the
//! output is the same as PowerDocu's. If not, a built-in layered layout
//! (`layout.rs`) makes the SVG.

pub mod layout;
pub mod png;

use std::io::Write;
use std::process::{Command, Stdio};

pub type Attrs = Vec<(String, String)>;

fn set(attrs: &mut Attrs, k: &str, v: &str) {
    if let Some(a) = attrs.iter_mut().find(|a| a.0 == k) {
        a.1 = v.to_string();
    } else {
        attrs.push((k.to_string(), v.to_string()));
    }
}

fn get<'a>(attrs: &'a Attrs, k: &str) -> Option<&'a str> {
    attrs.iter().find(|a| a.0 == k).map(|a| a.1.as_str())
}

#[derive(Clone, Debug)]
pub struct Cluster {
    pub name: String,
    pub attrs: Attrs,
}

#[derive(Clone, Debug)]
pub struct Node {
    pub name: String,
    pub cluster: Option<usize>,
    pub attrs: Attrs,
}

#[derive(Clone, Debug)]
pub struct Edge {
    pub from: usize,
    pub to: usize,
    pub key: String,
    pub attrs: Attrs,
}

#[derive(Clone, Debug, Default)]
pub struct Graph {
    pub directed: bool,
    pub name: String,
    /// Graph attributes (also the defaults of the clusters, as in Graphviz).
    pub graph_attrs: Attrs,
    pub node_defaults: Attrs,
    pub edge_defaults: Attrs,
    pub clusters: Vec<Cluster>,
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
}

impl Graph {
    pub fn new(directed: bool, name: &str) -> Self {
        Graph {
            directed,
            name: name.to_string(),
            ..Default::default()
        }
    }

    pub fn graph_attr(&mut self, k: &str, v: &str) {
        set(&mut self.graph_attrs, k, v);
    }
    pub fn node_default(&mut self, k: &str, v: &str) {
        set(&mut self.node_defaults, k, v);
    }
    pub fn edge_default(&mut self, k: &str, v: &str) {
        set(&mut self.edge_defaults, k, v);
    }

    pub fn subgraph(&mut self, name: &str) -> usize {
        if let Some(i) = self.clusters.iter().position(|c| c.name == name) {
            return i;
        }
        self.clusters.push(Cluster {
            name: name.to_string(),
            attrs: Vec::new(),
        });
        self.clusters.len() - 1
    }

    pub fn cluster_attr(&mut self, c: usize, k: &str, v: &str) {
        set(&mut self.clusters[c].attrs, k, v);
    }

    /// GetOrAddNode. A node keeps the cluster it was first added to (as in Graphviz).
    pub fn node(&mut self, cluster: Option<usize>, name: &str) -> usize {
        if let Some(i) = self.nodes.iter().position(|n| n.name == name) {
            if self.nodes[i].cluster.is_none() {
                self.nodes[i].cluster = cluster;
            }
            return i;
        }
        self.nodes.push(Node {
            name: name.to_string(),
            cluster,
            attrs: Vec::new(),
        });
        self.nodes.len() - 1
    }

    pub fn node_attr(&mut self, n: usize, k: &str, v: &str) {
        set(&mut self.nodes[n].attrs, k, v);
    }

    pub fn edge(&mut self, from: usize, to: usize, key: &str) -> usize {
        if let Some(i) = self
            .edges
            .iter()
            .position(|e| e.from == from && e.to == to && e.key == key)
        {
            return i;
        }
        self.edges.push(Edge {
            from,
            to,
            key: key.to_string(),
            attrs: Vec::new(),
        });
        self.edges.len() - 1
    }

    pub fn edge_attr(&mut self, e: usize, k: &str, v: &str) {
        set(&mut self.edges[e].attrs, k, v);
    }

    // ----- attribute lookup with defaults -----

    pub fn gattr(&self, k: &str) -> Option<&str> {
        get(&self.graph_attrs, k)
    }
    pub fn cattr(&self, c: usize, k: &str) -> Option<&str> {
        get(&self.clusters[c].attrs, k).or_else(|| get(&self.graph_attrs, k))
    }
    pub fn nattr(&self, n: usize, k: &str) -> Option<&str> {
        get(&self.nodes[n].attrs, k).or_else(|| get(&self.node_defaults, k))
    }
    pub fn eattr(&self, e: usize, k: &str) -> Option<&str> {
        get(&self.edges[e].attrs, k).or_else(|| get(&self.edge_defaults, k))
    }

    /// The graph in the DOT language.
    pub fn to_dot(&self) -> String {
        let q = |s: &str| format!("\"{}\"", s.replace('\\', "\\\\").replace('"', "\\\""));
        let list = |a: &Attrs| {
            a.iter()
                .map(|(k, v)| format!("{k}={}", q(v)))
                .collect::<Vec<_>>()
                .join(", ")
        };
        let mut o = String::new();
        o.push_str(if self.directed { "digraph " } else { "graph " });
        o.push_str(&q(&self.name));
        o.push_str(" {\n");
        if !self.graph_attrs.is_empty() {
            o.push_str(&format!("  graph [{}];\n", list(&self.graph_attrs)));
        }
        if !self.node_defaults.is_empty() {
            o.push_str(&format!("  node [{}];\n", list(&self.node_defaults)));
        }
        if !self.edge_defaults.is_empty() {
            o.push_str(&format!("  edge [{}];\n", list(&self.edge_defaults)));
        }
        for (ci, c) in self.clusters.iter().enumerate() {
            o.push_str(&format!("  subgraph {} {{\n", q(&c.name)));
            if !c.attrs.is_empty() {
                o.push_str(&format!("    graph [{}];\n", list(&c.attrs)));
            }
            for n in self.nodes.iter().filter(|n| n.cluster == Some(ci)) {
                o.push_str(&format!("    {} [{}];\n", q(&n.name), list(&n.attrs)));
            }
            o.push_str("  }\n");
        }
        for n in self.nodes.iter().filter(|n| n.cluster.is_none()) {
            o.push_str(&format!("  {} [{}];\n", q(&n.name), list(&n.attrs)));
        }
        let arrow = if self.directed { "->" } else { "--" };
        for e in &self.edges {
            let mut attrs = e.attrs.clone();
            if !e.key.is_empty() {
                set(&mut attrs, "key", &e.key);
            }
            o.push_str(&format!(
                "  {} {arrow} {} [{}];\n",
                q(&self.nodes[e.from].name),
                q(&self.nodes[e.to].name),
                list(&attrs)
            ));
        }
        o.push_str("}\n");
        o
    }

    /// SVG of the graph: Graphviz `dot` if installed, else the built-in layout.
    pub fn render_svg(&self) -> String {
        if std::env::var_os("POWERDOCU_NO_GRAPHVIZ").is_none()
            && let Some(svg) = run_dot(&self.to_dot(), "svg")
        {
            return String::from_utf8_lossy(&svg).into_owned();
        }
        layout::render(self)
    }

    /// Write `<base>.svg` and `<base>.png`.
    pub fn write_files(&self, base: &std::path::Path) -> anyhow::Result<()> {
        let svg = self.render_svg();
        std::fs::write(base.with_extension("svg"), &svg)?;
        if let Some(png) = png::svg_to_png(&svg) {
            std::fs::write(base.with_extension("png"), png)?;
        }
        Ok(())
    }
}

fn run_dot(dot: &str, format: &str) -> Option<Vec<u8>> {
    let mut child = Command::new("dot")
        .arg(format!("-T{format}"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    child.stdin.take()?.write_all(dot.as_bytes()).ok()?;
    let out = child.wait_with_output().ok()?;
    out.status.success().then_some(out.stdout)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Graph {
        let mut g = Graph::new(true, "g");
        g.graph_attr("rankdir", "LR");
        g.node_default("shape", "rectangle");
        let c = g.subgraph("cluster_a");
        g.cluster_attr(c, "label", "A \"quoted\"");
        let a = g.node(Some(c), "a");
        let b = g.node(None, "b");
        let e = g.edge(a, b, "k");
        g.edge_attr(e, "label", "uses");
        g
    }

    #[test]
    fn dot_output() {
        let d = sample().to_dot();
        assert!(d.starts_with("digraph \"g\" {"));
        assert!(d.contains("subgraph \"cluster_a\" {"));
        assert!(d.contains("label=\"A \\\"quoted\\\"\""));
        assert!(d.contains("\"a\" -> \"b\" [label=\"uses\", key=\"k\"];"));
    }

    #[test]
    fn get_or_add_is_idempotent() {
        let mut g = sample();
        assert_eq!(g.node(None, "a"), 0);
        assert_eq!(g.edge(0, 1, "k"), 0);
        assert_eq!(g.subgraph("cluster_a"), 0);
    }

    #[test]
    fn builtin_layout_draws_all_parts() {
        let svg = layout::render(&sample());
        assert!(svg.contains("class=\"cluster\""));
        assert_eq!(svg.matches("class=\"node\"").count(), 2);
        assert!(svg.contains(">uses</text>"));
        assert!(svg.contains("<polygon")); // arrow head
        assert!(png::svg_to_png(&svg).is_some());
    }
}
