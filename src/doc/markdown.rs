//! Markdown renderer. Output follows Grynwald.MarkdownGenerator (used by PowerDocu):
//! ATX headings, GFM tables, escaped text.

use super::*;

pub fn render(doc: &Doc) -> String {
    let mut out = String::new();
    for b in &doc.blocks {
        match b {
            Block::Heading { level, text, .. } => {
                out.push_str(&"#".repeat(*level as usize));
                out.push(' ');
                out.push_str(&escape(text));
                out.push_str("\n\n");
            }
            Block::Paragraph(spans) => {
                out.push_str(&inlines(spans, false));
                out.push_str("\n\n");
            }
            Block::Table { headers, rows } => {
                table(&mut out, headers, rows);
                out.push('\n');
            }
            Block::BulletList(items) => {
                for i in items {
                    out.push_str("- ");
                    out.push_str(&inlines(i, false));
                    out.push('\n');
                }
                out.push('\n');
            }
            Block::CodeBlock { code, lang } => {
                out.push_str("```");
                out.push_str(lang);
                out.push('\n');
                out.push_str(code);
                if !code.ends_with('\n') {
                    out.push('\n');
                }
                out.push_str("```\n\n");
            }
            Block::Raw { markdown, .. } => {
                out.push_str(markdown);
                if !markdown.ends_with('\n') {
                    out.push('\n');
                }
                out.push('\n');
            }
        }
    }
    while out.ends_with("\n\n") {
        out.pop();
    }
    out
}

fn table(out: &mut String, headers: &[String], rows: &[Vec<Cell>]) {
    let cols = headers
        .len()
        .max(rows.iter().map(Vec::len).max().unwrap_or(0));
    let mut cells: Vec<Vec<String>> = Vec::with_capacity(rows.len() + 1);
    let mut head: Vec<String> = headers.iter().map(|h| escape_cell(&escape(h))).collect();
    head.resize(cols, String::new());
    cells.push(head);
    for r in rows {
        let mut row: Vec<String> = r.iter().map(|c| escape_cell(&inlines(c, true))).collect();
        row.resize(cols, String::new());
        cells.push(row);
    }
    let widths: Vec<usize> = (0..cols)
        .map(|i| {
            cells
                .iter()
                .map(|r| r[i].chars().count())
                .max()
                .unwrap_or(0)
                .max(3)
        })
        .collect();
    for (ri, r) in cells.iter().enumerate() {
        out.push('|');
        for (i, c) in r.iter().enumerate() {
            out.push(' ');
            out.push_str(c);
            out.push_str(&" ".repeat(widths[i] - c.chars().count()));
            out.push_str(" |");
        }
        out.push('\n');
        if ri == 0 {
            out.push('|');
            for w in &widths {
                out.push(' ');
                out.push_str(&"-".repeat(*w));
                out.push_str(" |");
            }
            out.push('\n');
        }
    }
}

fn escape_cell(s: &str) -> String {
    s.replace("\r\n", "<br>").replace(['\n', '\r'], "<br>")
}

/// Escape Markdown special characters in plain text.
pub fn escape(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' | '`' | '*' | '_' | '[' | ']' | '#' | '|' | '<' | '>' => {
                o.push('\\');
                o.push(ch);
            }
            _ => o.push(ch),
        }
    }
    o
}

fn inlines(spans: &[Inline], in_table: bool) -> String {
    let mut o = String::new();
    for s in spans {
        match s {
            Inline::Text(x) => o.push_str(&escape(x)),
            Inline::Bold(x) => {
                o.push_str("**");
                o.push_str(&escape(x));
                o.push_str("**");
            }
            Inline::Italic(x) => {
                o.push('_');
                o.push_str(&escape(x));
                o.push('_');
            }
            Inline::Code(x) => {
                if in_table || x.contains('`') || x.contains('\n') {
                    o.push_str("<code>");
                    o.push_str(&html_encode(x).replace('\n', "<br>").replace('|', "&#124;"));
                    o.push_str("</code>");
                } else {
                    o.push('`');
                    o.push_str(x);
                    o.push('`');
                }
            }
            Inline::Link { text, href } => {
                o.push('[');
                o.push_str(&escape(text));
                o.push_str("](");
                o.push_str(&href.replace(' ', "%20"));
                o.push(')');
            }
            Inline::Image { alt, src } => {
                o.push_str("![");
                o.push_str(&escape(alt));
                o.push_str("](");
                o.push_str(&src.replace(' ', "%20"));
                o.push(')');
            }
            Inline::LineBreak => o.push_str(if in_table { "<br>" } else { "  \n" }),
            Inline::Html(h) => o.push_str(&if in_table {
                h.replace('|', "&#124;")
            } else {
                h.clone()
            }),
            Inline::Alt { md, .. } => o.push_str(&inlines(std::slice::from_ref(md), in_table)),
        }
    }
    o
}

pub fn html_encode(s: &str) -> String {
    super::html::encode(s)
}
