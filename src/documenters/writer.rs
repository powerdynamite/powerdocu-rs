//! Shared writer for documenters that write the same content as Markdown
//! (Grynwald.MarkdownGenerator style) and as HTML (HtmlBuilder style).

use std::collections::BTreeSet;

use crate::common::crossdoc::Fmt;
use crate::doc::html::encode;
use crate::doc::{Doc, Inline};
use crate::entities::customizations::AccessLevel;

/// One table cell.
pub enum C {
    T(String),
    Link(String, String),
    Img(String, String),
    Raw { md: Inline, html: String },
}

pub fn t(s: impl Into<String>) -> C {
    C::T(s.into())
}

pub struct Row {
    pub id: Option<String>,
    pub cells: Vec<C>,
}

pub fn row(cells: Vec<C>) -> Row {
    Row { id: None, cells }
}
pub fn trow<S: Into<String>>(cells: Vec<S>) -> Row {
    row(cells.into_iter().map(|s| C::T(s.into())).collect())
}

/// Output writer: a Markdown document or an HTML body.
pub struct W {
    pub html: bool,
    pub md: Doc,
    pub body: String,
    pub icons: BTreeSet<&'static str>,
}

impl W {
    pub fn new(html: bool) -> Self {
        W {
            html,
            md: Doc::default(),
            body: String::new(),
            icons: BTreeSet::new(),
        }
    }

    pub fn fmt(&self) -> Fmt {
        if self.html { Fmt::Html } else { Fmt::Md }
    }

    /// Heading. `id` is used for HTML only ("" = no id).
    pub fn h(&mut self, level: u8, text: &str, id: &str) {
        if self.html {
            if id.is_empty() {
                self.body
                    .push_str(&format!("<h{level}>{}</h{level}>\n", encode(text)));
            } else {
                self.body.push_str(&format!(
                    "<h{level} id=\"{}\">{}</h{level}>\n",
                    encode(id),
                    encode(text)
                ));
            }
        } else {
            self.md.h(level, text);
        }
    }

    pub fn p(&mut self, text: &str) {
        if self.html {
            self.body.push_str(&format!("<p>{}</p>\n", encode(text)));
        } else {
            self.md.p(text);
        }
    }

    pub fn p_cells(&mut self, spans: Vec<C>) {
        if self.html {
            let inner: String = spans.iter().map(cell_html).collect();
            self.body.push_str(&format!("<p>{inner}</p>\n"));
        } else {
            self.md.p_spans(spans.into_iter().map(cell_md).collect());
        }
    }

    pub fn table(&mut self, headers: &[&str], rows: Vec<Row>) {
        if self.html {
            let mut s = String::from("<table>\n<thead><tr>\n");
            for h in headers {
                s.push_str(&format!("  <th>{}</th>\n", encode(h)));
            }
            s.push_str("</tr></thead>\n<tbody>\n");
            for r in &rows {
                match &r.id {
                    Some(id) => s.push_str(&format!("<tr id=\"{}\">", encode(id))),
                    None => s.push_str("<tr>"),
                }
                for c in &r.cells {
                    s.push_str("<td>");
                    s.push_str(&cell_html(c));
                    s.push_str("</td>");
                }
                s.push_str("</tr>");
            }
            s.push_str("</tbody></table>\n");
            self.body.push_str(&s);
        } else {
            let rows = rows
                .into_iter()
                .map(|r| r.cells.into_iter().map(|c| vec![cell_md(c)]).collect())
                .collect();
            self.md.table_cells(headers, rows);
        }
    }

    pub fn raw_html(&mut self, s: &str) {
        self.body.push_str(s);
        self.body.push('\n');
    }

    pub fn access_icon(&mut self, level: AccessLevel) -> C {
        let file = level.icon_file();
        self.icons.insert(file);
        let src = format!("Resources/security-role-access-level-{file}");
        C::Raw {
            md: Inline::Image {
                alt: level.name().into(),
                src: src.clone(),
            },
            html: format!(
                "<img src=\"{}\" alt=\"{}\" class=\"icon-inline\" />",
                encode(&src),
                level.name()
            ),
        }
    }
}

pub fn cell_html(c: &C) -> String {
    match c {
        C::T(s) => encode(s),
        C::Link(text, href) => format!("<a href=\"{}\">{}</a>", encode(href), encode(text)),
        C::Img(alt, src) => format!("<img src=\"{}\" alt=\"{}\" />", encode(src), encode(alt)),
        C::Raw { html, .. } => html.clone(),
    }
}

pub fn cell_md(c: C) -> Inline {
    match c {
        C::T(s) => Inline::Text(s),
        C::Link(text, href) => Inline::Link { text, href },
        C::Img(alt, src) => Inline::Image { alt, src },
        C::Raw { md, .. } => md,
    }
}

/// "Solution: <link>" paragraph of the Markdown pages of model-driven apps,
/// BPFs and the other process types.
pub fn md_solution_line(w: &mut W, ctx: &crate::context::Context) {
    if w.html {
        return;
    }
    if let Some(s) = &ctx.solution {
        if ctx.config.documentSolution {
            w.p_cells(vec![
                t("Solution: "),
                C::Link(
                    s.unique_name.clone(),
                    format!(
                        "../{}",
                        crate::common::crossdoc::solution_doc(&s.unique_name, Fmt::Md)
                    ),
                ),
            ]);
        } else {
            w.p(&format!("Solution: {}", s.unique_name));
        }
    }
}

/// Write `<folder>/<stem>.md` or `<folder>/<stem>.html` (with style.css and a
/// navigation of in-page anchors).
pub fn save_page(
    w: W,
    ctx: &crate::context::Context,
    folder: &std::path::Path,
    stem: &str,
    title: &str,
    nav_title: &str,
    nav_items: &[(&str, &str)],
) -> anyhow::Result<()> {
    std::fs::create_dir_all(folder)?;
    let stem = stem.replace(' ', "-");
    if !w.html {
        std::fs::write(
            folder.join(format!("{stem}.md")),
            crate::doc::markdown::render(&w.md),
        )?;
        return Ok(());
    }
    std::fs::write(folder.join("style.css"), crate::doc::html::DEFAULT_CSS)?;
    let mut items: Vec<(String, String)> = Vec::new();
    if let Some(s) = &ctx.solution {
        if ctx.config.documentSolution {
            items.push((
                "Solution".into(),
                format!(
                    "../{}",
                    crate::common::crossdoc::solution_doc(&s.unique_name, Fmt::Html)
                ),
            ));
        } else {
            items.push((s.unique_name.clone(), String::new()));
        }
    }
    for (l, h) in nav_items {
        items.push((l.to_string(), h.to_string()));
    }
    let mut nav = format!(
        "<div class=\"nav-title\">{}</div>\n<ul class=\"nav-list\">\n",
        encode(nav_title)
    );
    for (l, h) in items {
        nav.push_str(&format!(
            "  <li><a href=\"{}\">{}</a></li>\n",
            encode(&h),
            encode(&l)
        ));
    }
    nav.push_str("</ul>\n");
    std::fs::write(
        folder.join(format!("{stem}.html")),
        crate::doc::html::wrap_page(title, &w.body, &nav, "style.css"),
    )?;
    Ok(())
}
