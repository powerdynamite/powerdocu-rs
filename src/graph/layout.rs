//! Built-in layout for when Graphviz is not installed. It is a simple layered
//! layout (left to right, as `rankdir=LR`): each cluster is a block with its
//! nodes in a column, blocks go into ranks by the edges between them, and
//! edges are curves with their label at the middle.

use super::Graph;
use crate::doc::html::encode;

const NODE_SEP: f64 = 14.0;
const BLOCK_SEP: f64 = 24.0;
const CLUSTER_PAD: f64 = 10.0;
const MARGIN: f64 = 8.0;

fn num(s: Option<&str>, d: f64) -> f64 {
    s.and_then(|v| v.parse().ok()).unwrap_or(d)
}

/// Approximate Helvetica text width.
pub fn text_width(s: &str, size: f64) -> f64 {
    let mut w = 0.0;
    for ch in s.chars() {
        w += match ch {
            'i' | 'j' | 'l' | '.' | ',' | ':' | ';' | '\'' | '|' | '!' => 0.28,
            'f' | 't' | 'r' | 'I' | ' ' | '(' | ')' | '[' | ']' | '-' => 0.33,
            'm' | 'w' | 'M' | 'W' => 0.83,
            'A'..='Z' => 0.67,
            '0'..='9' => 0.56,
            c if c.is_ascii() => 0.53,
            _ => 1.0,
        };
    }
    w * size
}

#[derive(Clone, Copy, Default)]
struct Rect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

struct Block {
    cluster: Option<usize>,
    nodes: Vec<usize>,
    w: f64,
    h: f64,
    label_h: f64,
    rank: usize,
    pos: f64,
}

#[allow(clippy::needless_range_loop)]
pub fn render(g: &Graph) -> String {
    let lr = g
        .gattr("rankdir")
        .map(|r| r.eq_ignore_ascii_case("LR"))
        .unwrap_or(false);
    // Node sizes
    let mut size: Vec<(f64, f64)> = Vec::new();
    for n in 0..g.nodes.len() {
        let fs = num(g.nattr(n, "fontsize"), 14.0);
        let lines = node_lines(g, n);
        let shape = g.nattr(n, "shape").unwrap_or("ellipse");
        let tw = lines.iter().map(|l| text_width(l, fs)).fold(0.0, f64::max);
        if shape == "point" {
            size.push((4.0, 4.0));
            continue;
        }
        let mut w = (tw + 16.0).max(54.0);
        let mut h = (fs + 12.0 + (lines.len().max(1) - 1) as f64 * fs * 1.2).max(36.0);
        if card_header(g, n).is_some() {
            h += 8.0;
            // the PNG font (DejaVu Sans) is wider than Helvetica; the header is bold
            let card_w = lines
                .iter()
                .enumerate()
                .map(|(i, l)| text_width(l, fs) * if i == 0 { 1.25 } else { 1.15 })
                .fold(0.0, f64::max);
            w = w.max(card_w + 24.0);
        }
        match shape {
            "ellipse" | "oval" => {
                w *= 1.3;
                h *= 1.1;
            }
            "diamond" => {
                w *= 1.8;
                h *= 1.6;
            }
            "hexagon" | "octagon" => w += 24.0,
            "cylinder" => h += 8.0,
            _ => {}
        }
        size.push((w, h));
    }

    // Blocks: one per cluster, one per node outside a cluster.
    let mut blocks: Vec<Block> = Vec::new();
    let mut block_of = vec![0usize; g.nodes.len()];
    for ci in 0..g.clusters.len() {
        let nodes: Vec<usize> = (0..g.nodes.len())
            .filter(|&n| g.nodes[n].cluster == Some(ci))
            .collect();
        if nodes.is_empty() {
            continue;
        }
        for &n in &nodes {
            block_of[n] = blocks.len();
        }
        let fs = num(g.cattr(ci, "fontsize"), 14.0);
        let label = g.cattr(ci, "label").unwrap_or("").trim().to_string();
        let label_h = if label.is_empty() { 4.0 } else { fs + 10.0 };
        let inner_w = nodes.iter().map(|&n| size[n].0).fold(0.0, f64::max);
        let inner_h: f64 =
            nodes.iter().map(|&n| size[n].1).sum::<f64>() + NODE_SEP * (nodes.len() as f64 - 1.0);
        let w = (inner_w + 2.0 * CLUSTER_PAD).max(text_width(&label, fs) * 1.1 + 2.0 * CLUSTER_PAD);
        let h = inner_h + 2.0 * CLUSTER_PAD + label_h;
        blocks.push(Block {
            cluster: Some(ci),
            nodes,
            w,
            h,
            label_h,
            rank: 0,
            pos: 0.0,
        });
    }
    for n in 0..g.nodes.len() {
        if g.nodes[n].cluster.is_none() {
            block_of[n] = blocks.len();
            blocks.push(Block {
                cluster: None,
                nodes: vec![n],
                w: size[n].0,
                h: size[n].1,
                label_h: 0.0,
                rank: 0,
                pos: 0.0,
            });
        }
    }

    // Ranks: longest path over block edges, cycles broken by DFS order.
    let nb = blocks.len();
    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); nb];
    for e in &g.edges {
        let (a, b) = (block_of[e.from], block_of[e.to]);
        if a != b && !adj[a].contains(&b) {
            adj[a].push(b);
        }
    }
    let mut state = vec![0u8; nb];
    let mut order = Vec::new();
    let mut dag: Vec<Vec<usize>> = vec![Vec::new(); nb];
    fn dfs(
        v: usize,
        adj: &[Vec<usize>],
        st: &mut [u8],
        order: &mut Vec<usize>,
        dag: &mut [Vec<usize>],
    ) {
        st[v] = 1;
        for &w in &adj[v] {
            if st[w] == 1 {
                continue; // back edge: ignore for ranking
            }
            dag[v].push(w);
            if st[w] == 0 {
                dfs(w, adj, st, order, dag);
            }
        }
        st[v] = 2;
        order.push(v);
    }
    for v in 0..nb {
        if state[v] == 0 {
            dfs(v, &adj, &mut state, &mut order, &mut dag);
        }
    }
    for &v in order.iter().rev() {
        for &w in &dag[v] {
            if blocks[w].rank < blocks[v].rank + 1 {
                blocks[w].rank = blocks[v].rank + 1;
            }
        }
    }
    // Pull sources next to their targets.
    for &v in order.iter() {
        if let Some(min) = dag[v].iter().map(|&w| blocks[w].rank).min()
            && min > blocks[v].rank + 1
        {
            blocks[v].rank = min - 1;
        }
    }
    let ranks = blocks.iter().map(|b| b.rank).max().unwrap_or(0) + 1;

    // Order in each rank: barycenter sweeps.
    let mut layers: Vec<Vec<usize>> = vec![Vec::new(); ranks];
    for (i, b) in blocks.iter().enumerate() {
        layers[b.rank].push(i);
    }
    for (li, l) in layers.iter().enumerate() {
        for (p, &b) in l.iter().enumerate() {
            let _ = li;
            blocks[b].pos = p as f64;
        }
    }
    let mut und: Vec<Vec<usize>> = vec![Vec::new(); nb];
    for (a, l) in adj.iter().enumerate() {
        for &b in l {
            und[a].push(b);
            und[b].push(a);
        }
    }
    for _ in 0..6 {
        for l in layers.iter_mut() {
            let bary: Vec<(usize, f64)> = l
                .iter()
                .map(|&b| {
                    let ns = &und[b];
                    let v = if ns.is_empty() {
                        blocks[b].pos
                    } else {
                        ns.iter().map(|&n| blocks[n].pos).sum::<f64>() / ns.len() as f64
                    };
                    (b, v)
                })
                .collect();
            let mut s = bary.clone();
            s.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap());
            *l = s.iter().map(|x| x.0).collect();
            for (p, &b) in l.iter().enumerate() {
                blocks[b].pos = p as f64;
            }
        }
    }

    // Positions. Main axis: ranks (x for LR, y for TB).
    let has_labels = g
        .edges
        .iter()
        .enumerate()
        .any(|(i, _)| !g.eattr(i, "label").unwrap_or("").trim().is_empty());
    let rank_sep = if has_labels { 70.0 } else { 40.0 };
    let title = g.gattr("label").unwrap_or("").trim().to_string();
    let title_fs = num(g.gattr("fontsize"), 14.0);
    let title_h = if title.is_empty() {
        0.0
    } else {
        title_fs + 12.0
    };
    let mut rect = vec![Rect::default(); nb];
    let main = |b: &Block| if lr { b.w } else { b.h };
    let cross = |b: &Block| if lr { b.h } else { b.w };
    let mut rank_pos = Vec::new();
    let mut p = MARGIN;
    for l in &layers {
        rank_pos.push(p);
        p += l.iter().map(|&b| main(&blocks[b])).fold(0.0, f64::max) + rank_sep;
    }
    let total_main = p - rank_sep + MARGIN;
    let layer_cross: Vec<f64> = layers
        .iter()
        .map(|l| {
            l.iter().map(|&b| cross(&blocks[b])).sum::<f64>()
                + BLOCK_SEP * (l.len().max(1) as f64 - 1.0)
        })
        .collect();
    let max_cross = layer_cross.iter().cloned().fold(0.0, f64::max);
    for (li, l) in layers.iter().enumerate() {
        let mut c = MARGIN + (max_cross - layer_cross[li]) / 2.0;
        let lw = l.iter().map(|&b| main(&blocks[b])).fold(0.0, f64::max);
        for &b in l {
            let bk = &blocks[b];
            let m = rank_pos[li] + (lw - main(bk)) / 2.0;
            rect[b] = if lr {
                Rect {
                    x: m,
                    y: c + title_h,
                    w: bk.w,
                    h: bk.h,
                }
            } else {
                Rect {
                    x: c,
                    y: m + title_h,
                    w: bk.w,
                    h: bk.h,
                }
            };
            c += cross(bk) + BLOCK_SEP;
        }
    }
    let (mut width, mut height) = if lr {
        (total_main, max_cross + 2.0 * MARGIN + title_h)
    } else {
        (max_cross + 2.0 * MARGIN, total_main + title_h)
    };
    if !title.is_empty() {
        width = width.max(text_width(&title, title_fs) + 2.0 * MARGIN);
    }

    // Node positions inside blocks.
    let mut nrect = vec![Rect::default(); g.nodes.len()];
    for (bi, b) in blocks.iter().enumerate() {
        let r = rect[bi];
        if b.cluster.is_none() {
            nrect[b.nodes[0]] = r;
            continue;
        }
        let mut y = r.y + CLUSTER_PAD + b.label_h;
        for &n in &b.nodes {
            let (w, h) = size[n];
            nrect[n] = Rect {
                x: r.x + (r.w - w) / 2.0,
                y,
                w,
                h,
            };
            y += h + NODE_SEP;
        }
    }

    // Edge label space can push the drawing: compute bounds later.
    let mut svg = String::new();
    let mut body = String::new();

    // Clusters
    for (bi, b) in blocks.iter().enumerate() {
        let Some(ci) = b.cluster else { continue };
        let r = rect[bi];
        let style = g.cattr(ci, "style").unwrap_or("");
        let color = color(g.cattr(ci, "color").unwrap_or("black"));
        let fill = if style.contains("filled") {
            color_or(g.cattr(ci, "fillcolor"), "none")
        } else {
            "none".into()
        };
        let rx = if style.contains("rounded") { 6.0 } else { 0.0 };
        let pen = num(g.cattr(ci, "penwidth"), 1.0);
        let fs = num(g.cattr(ci, "fontsize"), 14.0);
        let font = font(g.cattr(ci, "fontname"));
        let label = g.cattr(ci, "label").unwrap_or("");
        body.push_str(&format!(
            "<g id=\"clust{}\" class=\"cluster\"><title>{}</title>\n<rect x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" rx=\"{rx}\" fill=\"{fill}\" stroke=\"{color}\" stroke-width=\"{pen}\"/>\n",
            ci + 1,
            encode(&g.clusters[ci].name),
            r.x,
            r.y,
            r.w,
            r.h
        ));
        if !label.trim().is_empty() {
            body.push_str(&format!(
                "<text text-anchor=\"middle\" x=\"{:.2}\" y=\"{:.2}\" font-family=\"{font}\" font-size=\"{fs:.2}\">{}</text>\n",
                r.x + r.w / 2.0,
                r.y + fs + 3.0,
                encode(label)
            ));
        }
        body.push_str("</g>\n");
    }

    // Edges. Ends are spread over the height of each node (ports).
    let visible: Vec<usize> = (0..g.edges.len())
        .filter(|&ei| {
            g.eattr(ei, "color") != Some("transparent") && g.eattr(ei, "style") != Some("invis")
        })
        .collect();
    let mut out_off = vec![0.0f64; g.edges.len()];
    let mut in_off = vec![0.0f64; g.edges.len()];
    let cy_of = |n: usize| nrect[n].y + nrect[n].h / 2.0;
    for n in 0..g.nodes.len() {
        let side = if lr { nrect[n].h } else { nrect[n].w };
        let mut outs: Vec<usize> = visible
            .iter()
            .copied()
            .filter(|&e| g.edges[e].from == n)
            .collect();
        outs.sort_by(|&a, &b| {
            cy_of(g.edges[a].to)
                .partial_cmp(&cy_of(g.edges[b].to))
                .unwrap()
        });
        for (i, &e) in outs.iter().enumerate() {
            out_off[e] = ((i as f64 + 1.0) / (outs.len() as f64 + 1.0) - 0.5) * side * 0.7;
        }
        let mut ins: Vec<usize> = visible
            .iter()
            .copied()
            .filter(|&e| g.edges[e].to == n)
            .collect();
        ins.sort_by(|&a, &b| {
            cy_of(g.edges[a].from)
                .partial_cmp(&cy_of(g.edges[b].from))
                .unwrap()
        });
        for (i, &e) in ins.iter().enumerate() {
            in_off[e] = ((i as f64 + 1.0) / (ins.len() as f64 + 1.0) - 0.5) * side * 0.7;
        }
    }
    for &ei in &visible {
        let e = &g.edges[ei];
        let col = color(g.eattr(ei, "color").unwrap_or("black"));
        let pen = num(g.eattr(ei, "penwidth"), 1.0);
        let (a, b) = (nrect[e.from], nrect[e.to]);
        let (oa, ob) = (out_off[ei], in_off[ei]);
        let (p0, p3, c1, c2);
        if lr {
            let forward = b.x >= a.x + a.w;
            let backward = a.x >= b.x + b.w;
            if forward {
                p0 = (a.x + a.w, a.y + a.h / 2.0 + oa);
                p3 = (b.x, b.y + b.h / 2.0 + ob);
                let dx = (p3.0 - p0.0) / 2.0;
                c1 = (p0.0 + dx, p0.1);
                c2 = (p3.0 - dx, p3.1);
            } else if backward {
                p0 = (a.x, a.y + a.h / 2.0 + oa);
                p3 = (b.x + b.w, b.y + b.h / 2.0 + ob);
                let dx = (p0.0 - p3.0) / 2.0;
                c1 = (p0.0 - dx, p0.1);
                c2 = (p3.0 + dx, p3.1);
            } else {
                p0 = (a.x + a.w, a.y + a.h / 2.0 + oa);
                p3 = (b.x + b.w, b.y + b.h / 2.0 + ob);
                let bulge = 40.0 + (p3.1 - p0.1).abs() * 0.15;
                c1 = (p0.0.max(p3.0) + bulge, p0.1);
                c2 = (p0.0.max(p3.0) + bulge, p3.1);
            }
        } else {
            p0 = (a.x + a.w / 2.0 + oa, a.y + a.h);
            p3 = (b.x + b.w / 2.0 + ob, b.y);
            let dy = (p3.1 - p0.1) / 2.0;
            c1 = (p0.0, p0.1 + dy);
            c2 = (p3.0, p3.1 - dy);
        }
        // Stop before the arrow head
        let mut end = p3;
        let mut head = String::new();
        if g.directed {
            let (dx, dy) = (p3.0 - c2.0, p3.1 - c2.1);
            let len = (dx * dx + dy * dy).sqrt().max(0.001);
            let (ux, uy) = (dx / len, dy / len);
            let hl = 10.0;
            end = (p3.0 - ux * hl, p3.1 - uy * hl);
            let (px, py) = (-uy * 3.5, ux * 3.5);
            head = format!(
                "<polygon fill=\"{col}\" stroke=\"{col}\" stroke-width=\"{pen}\" points=\"{:.2},{:.2} {:.2},{:.2} {:.2},{:.2} {:.2},{:.2}\"/>\n",
                end.0 + px,
                end.1 + py,
                p3.0,
                p3.1,
                end.0 - px,
                end.1 - py,
                end.0 + px,
                end.1 + py
            );
        }
        body.push_str(&format!(
            "<g id=\"edge{}\" class=\"edge\"><title>{}&#45;&#45;{}</title>\n<path fill=\"none\" stroke=\"{col}\" stroke-width=\"{pen}\" d=\"M{:.2},{:.2}C{:.2},{:.2} {:.2},{:.2} {:.2},{:.2}\"/>\n{head}",
            ei + 1,
            encode(&g.nodes[e.from].name),
            encode(&g.nodes[e.to].name),
            p0.0,
            p0.1,
            c1.0,
            c1.1,
            c2.0,
            c2.1,
            end.0,
            end.1
        ));
        let label = g.eattr(ei, "label").unwrap_or("");
        if !label.trim().is_empty() {
            let fs = num(g.eattr(ei, "fontsize"), 14.0);
            let fc = color(g.eattr(ei, "fontcolor").unwrap_or("black"));
            let bz = |t: f64, a: f64, b: f64, c: f64, d: f64| {
                let u = 1.0 - t;
                u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d
            };
            let mx = bz(0.35, p0.0, c1.0, c2.0, p3.0);
            let my = bz(0.35, p0.1, c1.1, c2.1, p3.1);
            body.push_str(&format!(
                "<text text-anchor=\"middle\" x=\"{mx:.2}\" y=\"{:.2}\" font-family=\"{}\" font-size=\"{fs:.2}\" fill=\"{fc}\">{}</text>\n",
                my - 3.0,
                font(g.eattr(ei, "fontname")),
                encode(label)
            ));
            width = width.max(mx + text_width(label, fs) / 2.0 + MARGIN);
        }
        width = width.max(c1.0.max(c2.0) + MARGIN);
        height = height.max(c1.1.max(c2.1) + MARGIN);
        body.push_str("</g>\n");
    }

    // Nodes
    for n in 0..g.nodes.len() {
        let r = nrect[n];
        let style = g.nattr(n, "style").unwrap_or("");
        if style.contains("invis") {
            continue;
        }
        let mut stroke = color(g.nattr(n, "color").unwrap_or("black"));
        let mut fill = if style.contains("filled") {
            color_or(g.nattr(n, "fillcolor"), "lightgrey")
        } else {
            "none".into()
        };
        let mut pen = num(g.nattr(n, "penwidth"), 1.0);
        let shape = g.nattr(n, "shape").unwrap_or("ellipse");
        let mut rounded = false;
        if matches!(shape, "plaintext" | "plain" | "none") {
            // The node has no outline; an HTML table label can draw one.
            stroke = "none".into();
            if let Some(t) = html_table_style(g, n) {
                if let Some(c) = t.color {
                    stroke = color(&c);
                    pen = t.border.unwrap_or(1.0);
                }
                if let Some(b) = t.bgcolor {
                    fill = color(&b);
                }
                rounded = t.rounded;
            }
        }
        let fs = num(g.nattr(n, "fontsize"), 14.0);
        let fc = color(g.nattr(n, "fontcolor").unwrap_or("black"));
        let common = format!("fill=\"{fill}\" stroke=\"{stroke}\" stroke-width=\"{pen}\"");
        let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        let shape_svg = match shape {
            "ellipse" | "oval" | "circle" => {
                format!(
                    "<ellipse {common} cx=\"{cx:.2}\" cy=\"{cy:.2}\" rx=\"{:.2}\" ry=\"{:.2}\"/>",
                    r.w / 2.0,
                    r.h / 2.0
                )
            }
            "diamond" => polygon(
                &common,
                &[(cx, r.y), (r.x + r.w, cy), (cx, r.y + r.h), (r.x, cy)],
            ),
            "hexagon" => {
                let d = 12.0;
                polygon(
                    &common,
                    &[
                        (r.x + d, r.y),
                        (r.x + r.w - d, r.y),
                        (r.x + r.w, cy),
                        (r.x + r.w - d, r.y + r.h),
                        (r.x + d, r.y + r.h),
                        (r.x, cy),
                    ],
                )
            }
            "octagon" => {
                let d = 10.0;
                polygon(
                    &common,
                    &[
                        (r.x + d, r.y),
                        (r.x + r.w - d, r.y),
                        (r.x + r.w, r.y + d),
                        (r.x + r.w, r.y + r.h - d),
                        (r.x + r.w - d, r.y + r.h),
                        (r.x + d, r.y + r.h),
                        (r.x, r.y + r.h - d),
                        (r.x, r.y + d),
                    ],
                )
            }
            "cylinder" => {
                let e = 5.0;
                format!(
                    "<path {common} d=\"M{x1:.2},{t:.2}A{rx:.2},{e} 0 0 0 {x2:.2},{t:.2}V{b:.2}A{rx:.2},{e} 0 0 1 {x1:.2},{b:.2}Z\"/><path fill=\"none\" stroke=\"{stroke}\" stroke-width=\"{pen}\" d=\"M{x1:.2},{t:.2}A{rx:.2},{e} 0 0 1 {x2:.2},{t:.2}\"/>",
                    x1 = r.x,
                    x2 = r.x + r.w,
                    t = r.y + e,
                    b = r.y + r.h - e,
                    rx = r.w / 2.0
                )
            }
            _ => format!(
                "<rect {common} x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\"{}/>",
                r.x,
                r.y,
                r.w,
                r.h,
                if rounded { " rx=\"6\"" } else { "" }
            ),
        };
        let lines = node_lines(g, n);
        if let Some(hc) = card_header(g, n) {
            let hc = color(&hc);
            let band = fs * 1.2 + 6.0;
            let first_y = r.y + (r.h - (lines.len().max(1)) as f64 * fs * 1.2) / 2.0 + fs * 0.95;
            let mut svg = format!(
                "<rect fill=\"white\" stroke=\"{hc}\" stroke-width=\"2\" x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" rx=\"6\"/>\n<rect fill=\"{hc}\" stroke=\"{hc}\" x=\"{:.2}\" y=\"{:.2}\" width=\"{:.2}\" height=\"{:.2}\" rx=\"6\"/>",
                r.x,
                r.y,
                r.w,
                r.h,
                r.x,
                r.y,
                r.w,
                band.min(r.h)
            );
            for (i, l) in lines.iter().enumerate() {
                let y = if i == 0 {
                    r.y + band / 2.0 + fs * 0.35
                } else {
                    (first_y + i as f64 * fs * 1.2).max(r.y + band + fs)
                };
                svg.push_str(&format!(
                    "\n<text text-anchor=\"middle\" x=\"{cx:.2}\" y=\"{y:.2}\" font-family=\"{}\" font-size=\"{fs:.2}\" fill=\"{}\"{}>{}</text>",
                    font(g.nattr(n, "fontname")),
                    if i == 0 { "white" } else { "black" },
                    if i == 0 { " font-weight=\"bold\"" } else { "" },
                    encode(l)
                ));
            }
            body.push_str(&format!(
                "<g id=\"node{}\" class=\"node\"><title>{}</title>\n{svg}\n</g>\n",
                n + 1,
                encode(&g.nodes[n].name),
            ));
            continue;
        }
        let first_y = cy + fs * 0.35 - (lines.len().max(1) - 1) as f64 * fs * 1.2 / 2.0;
        let mut texts = String::new();
        for (i, l) in lines.iter().enumerate() {
            if i > 0 {
                texts.push('\n');
            }
            texts.push_str(&format!(
                "<text text-anchor=\"middle\" x=\"{cx:.2}\" y=\"{:.2}\" font-family=\"{}\" font-size=\"{fs:.2}\" fill=\"{fc}\">{}</text>",
                first_y + i as f64 * fs * 1.2,
                font(g.nattr(n, "fontname")),
                encode(l)
            ));
        }
        body.push_str(&format!(
            "<g id=\"node{}\" class=\"node\"><title>{}</title>\n{shape_svg}\n{texts}\n</g>\n",
            n + 1,
            encode(&g.nodes[n].name),
        ));
    }

    let bg = if g.gattr("style").unwrap_or("").contains("filled") {
        color_or(g.gattr("fillcolor"), "white")
    } else {
        "white".into()
    };
    svg.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"no\"?>\n");
    svg.push_str(&format!(
        "<svg width=\"{w:.0}pt\" height=\"{h:.0}pt\" viewBox=\"0.00 0.00 {w:.2} {h:.2}\" xmlns=\"http://www.w3.org/2000/svg\" xmlns:xlink=\"http://www.w3.org/1999/xlink\">\n",
        w = width,
        h = height
    ));
    svg.push_str(&format!(
        "<g id=\"graph0\" class=\"graph\"><title>{}</title>\n",
        encode(&g.name)
    ));
    svg.push_str(&format!("<rect x=\"0\" y=\"0\" width=\"{width:.2}\" height=\"{height:.2}\" fill=\"{bg}\" stroke=\"none\"/>\n"));
    if !title.is_empty() {
        svg.push_str(&format!(
            "<text text-anchor=\"middle\" x=\"{:.2}\" y=\"{:.2}\" font-family=\"{}\" font-size=\"{title_fs:.2}\">{}</text>\n",
            width / 2.0,
            MARGIN + title_fs,
            font(g.gattr("fontname")),
            encode(&title)
        ));
    }
    svg.push_str(&body);
    svg.push_str("</g>\n</svg>\n");
    svg
}

fn polygon(common: &str, pts: &[(f64, f64)]) -> String {
    let p: Vec<String> = pts.iter().map(|(x, y)| format!("{x:.2},{y:.2}")).collect();
    format!("<polygon {common} points=\"{}\"/>", p.join(" "))
}

/// Label lines: `<br/>` in HTML-like labels and `\\n` in plain labels
/// start a new line.
/// A "card" label: the first cell has a background colour and the header
/// text is white (Copilot Studio topic cards). Returns the header colour.
fn card_header(g: &Graph, n: usize) -> Option<String> {
    let h = g.nodes[n].html_label.as_ref()?;
    let l = h.to_lowercase();
    if !l.contains("<font color=\"white\"") {
        return None;
    }
    let start = l.find("<td")?;
    let end = start + l[start..].find('>')?;
    let tag = &h[start..end];
    let lt = &l[start..end];
    let i = lt.find(" bgcolor=\"")? + " bgcolor=\"".len();
    let j = lt[i..].find('"')? + i;
    Some(tag[i..j].to_string())
}

fn node_lines(g: &Graph, n: usize) -> Vec<String> {
    if card_header(g, n).is_some() {
        let h = g.nodes[n].html_label.as_ref().unwrap();
        let h = h
            .replace("<br/>", "\u{1}")
            .replace("<br />", "\u{1}")
            .replace("<BR/>", "\u{1}")
            .replace("</tr>", "\u{1}")
            .replace("</TR>", "\u{1}");
        return strip_tags(&h)
            .split('\u{1}')
            .map(|l| l.trim().to_string())
            .filter(|l| !l.is_empty())
            .collect();
    }
    let label = if let (Some(h), None) = (
        &g.nodes[n].html_label,
        g.nodes[n].attrs.iter().find(|a| a.0 == "label"),
    ) {
        let h = h
            .replace("<br/>", "\u{1}")
            .replace("<br />", "\u{1}")
            .replace("<BR/>", "\u{1}");
        strip_tags(&h).replace('\u{1}', "\n")
    } else {
        node_label(g, n)
    };
    label.split('\n').map(|l| l.trim().to_string()).collect()
}

struct HtmlTableStyle {
    color: Option<String>,
    bgcolor: Option<String>,
    border: Option<f64>,
    rounded: bool,
}

/// Outline of the first `<table>` of an HTML-like label.
fn html_table_style(g: &Graph, n: usize) -> Option<HtmlTableStyle> {
    let h = g.nodes[n].html_label.as_ref()?;
    let start = h.find("<table")?;
    let end = start + h[start..].find('>')?;
    let tag = &h[start..end];
    let attr = |name: &str| -> Option<String> {
        let key = format!(" {name}=\"");
        let i = tag.find(&key)? + key.len();
        let j = tag[i..].find('"')? + i;
        Some(tag[i..j].to_string())
    };
    Some(HtmlTableStyle {
        color: attr("color"),
        bgcolor: attr("bgcolor"),
        border: attr("border").and_then(|b| b.parse().ok()),
        rounded: attr("style").is_some_and(|s| s.contains("rounded")),
    })
}

fn strip_tags(h: &str) -> String {
    let mut t = String::new();
    let mut in_tag = false;
    for ch in h.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            _ if !in_tag => t.push(ch),
            _ => {}
        }
    }
    decode_entities(&t)
}

/// Decode the HTML entities that labels use (&amp; &lt; &gt; &quot; &apos;
/// and numeric ones such as &#39;).
fn decode_entities(t: &str) -> String {
    static RE: std::sync::LazyLock<regex::Regex> = std::sync::LazyLock::new(|| {
        regex::Regex::new(r"&(amp|lt|gt|quot|apos|nbsp|#[0-9]+|#x[0-9a-fA-F]+);").unwrap()
    });
    RE.replace_all(t, |c: &regex::Captures| {
        let e = &c[1];
        match e {
            "amp" => "&".to_string(),
            "lt" => "<".to_string(),
            "gt" => ">".to_string(),
            "quot" => "\"".to_string(),
            "apos" => "'".to_string(),
            "nbsp" => "\u{a0}".to_string(),
            _ => {
                let n = if let Some(h) = e.strip_prefix("#x") {
                    u32::from_str_radix(h, 16).ok()
                } else {
                    e[1..].parse().ok()
                };
                n.and_then(char::from_u32)
                    .map(|c| c.to_string())
                    .unwrap_or_else(|| c[0].to_string())
            }
        }
    })
    .into_owned()
}

fn node_label(g: &Graph, n: usize) -> String {
    if let (Some(h), None) = (
        &g.nodes[n].html_label,
        g.nodes[n].attrs.iter().find(|a| a.0 == "label"),
    ) {
        // Plain text of a simple HTML-like label.
        let mut t = String::new();
        let mut in_tag = false;
        for ch in h.chars() {
            match ch {
                '<' => in_tag = true,
                '>' => in_tag = false,
                _ if !in_tag => t.push(ch),
                _ => {}
            }
        }
        return t
            .replace("&amp;", "&")
            .replace("&lt;", "<")
            .replace("&gt;", ">");
    }
    match g.nattr(n, "label") {
        Some("\\N") | None => g.nodes[n].name.clone(),
        Some(l) => l.to_string(),
    }
}

fn color(c: &str) -> String {
    if c.is_empty() {
        "black".into()
    } else {
        c.to_string()
    }
}

fn color_or(c: Option<&str>, d: &str) -> String {
    match c {
        Some(v) if !v.is_empty() => v.to_string(),
        _ => d.to_string(),
    }
}

fn font(f: Option<&str>) -> String {
    match f {
        Some(f) if f.eq_ignore_ascii_case("helvetica") => "Helvetica,Arial,sans-serif".into(),
        Some(f) if !f.is_empty() => format!("{f},sans-serif"),
        _ => "Times,serif".into(),
    }
}
