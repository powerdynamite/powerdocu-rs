//! A small document model. PowerDocu has three builders per component
//! (Markdown, HTML, Word) with the same content. Here each documenter builds
//! one `Doc`, and a renderer writes it in each output format.

pub mod html;
pub mod markdown;

#[derive(Debug, Clone)]
pub enum Inline {
    Text(String),
    Bold(String),
    Italic(String),
    Code(String),
    Link {
        text: String,
        href: String,
    },
    Image {
        alt: String,
        src: String,
    },
    LineBreak,
    /// Already-formatted HTML (used by Markdown and HTML; plain text in Word).
    Html(String),
    /// Different content per format.
    Alt {
        md: Box<Inline>,
        html: Box<Inline>,
    },
}

pub type Cell = Vec<Inline>;

#[derive(Debug, Clone)]
pub enum Block {
    Heading {
        level: u8,
        text: String,
        id: Option<String>,
        nav: Option<u8>,
    },
    Paragraph(Vec<Inline>),
    Table {
        headers: Vec<String>,
        rows: Vec<Vec<Cell>>,
    },
    BulletList(Vec<Vec<Inline>>),
    CodeBlock {
        code: String,
        lang: String,
    },
    /// Format-specific content.
    Raw {
        markdown: String,
        html: String,
    },
}

#[derive(Debug, Clone, Default)]
pub struct Doc {
    pub title: String,
    pub blocks: Vec<Block>,
    /// Extra navigation entries for HTML pages that come before the headings
    /// (label, href, level).
    pub nav_prefix: Vec<(String, String, u8)>,
    /// Navigation entries for raw blocks: (block index, label, id, level).
    pub nav_extra: Vec<(usize, String, String, u8)>,
    /// Extra navigation entries after the headings (label, href, level).
    pub nav_suffix: Vec<(String, String, u8)>,
    /// Title shown above the HTML navigation.
    pub nav_title: Option<String>,
}

pub fn alt(md: Inline, html: Inline) -> Inline {
    Inline::Alt {
        md: Box::new(md),
        html: Box::new(html),
    }
}

// ---------- builder helpers ----------

pub fn t(s: impl Into<String>) -> Inline {
    Inline::Text(s.into())
}
pub fn link(text: impl Into<String>, href: impl Into<String>) -> Inline {
    Inline::Link {
        text: text.into(),
        href: href.into(),
    }
}
pub fn img(alt: impl Into<String>, src: impl Into<String>) -> Inline {
    Inline::Image {
        alt: alt.into(),
        src: src.into(),
    }
}
/// A cell with plain text.
pub fn c(s: impl Into<String>) -> Cell {
    vec![Inline::Text(s.into())]
}
pub fn yes_no(b: bool) -> &'static str {
    if b { "Yes" } else { "No" }
}
pub fn enabled(b: bool) -> &'static str {
    if b { "Enabled" } else { "Disabled" }
}
/// C# bool.ToString()
pub fn bool_str(b: bool) -> &'static str {
    if b { "True" } else { "False" }
}

impl Doc {
    pub fn new(title: impl Into<String>) -> Self {
        Doc {
            title: title.into(),
            ..Default::default()
        }
    }

    pub fn h(&mut self, level: u8, text: impl Into<String>) -> &mut Self {
        self.blocks.push(Block::Heading {
            level,
            text: text.into(),
            id: None,
            nav: None,
        });
        self
    }

    /// Heading with an HTML anchor id and a level in the HTML side navigation.
    pub fn h_nav(
        &mut self,
        level: u8,
        text: impl Into<String>,
        id: impl Into<String>,
        nav: u8,
    ) -> &mut Self {
        self.blocks.push(Block::Heading {
            level,
            text: text.into(),
            id: Some(id.into()),
            nav: Some(nav),
        });
        self
    }

    pub fn h_id(&mut self, level: u8, text: impl Into<String>, id: impl Into<String>) -> &mut Self {
        self.blocks.push(Block::Heading {
            level,
            text: text.into(),
            id: Some(id.into()),
            nav: None,
        });
        self
    }

    pub fn p(&mut self, text: impl Into<String>) -> &mut Self {
        self.blocks.push(Block::Paragraph(vec![t(text)]));
        self
    }

    pub fn p_spans(&mut self, spans: Vec<Inline>) -> &mut Self {
        self.blocks.push(Block::Paragraph(spans));
        self
    }

    pub fn image(&mut self, alt: impl Into<String>, src: impl Into<String>) -> &mut Self {
        self.blocks.push(Block::Paragraph(vec![img(alt, src)]));
        self
    }

    /// Table with plain-text cells.
    pub fn table<S: AsRef<str>>(&mut self, headers: &[&str], rows: Vec<Vec<S>>) -> &mut Self {
        let rows = rows
            .into_iter()
            .map(|r| r.into_iter().map(|s| c(s.as_ref())).collect())
            .collect();
        self.table_cells(headers, rows)
    }

    pub fn table_cells(&mut self, headers: &[&str], rows: Vec<Vec<Cell>>) -> &mut Self {
        self.blocks.push(Block::Table {
            headers: headers.iter().map(|s| s.to_string()).collect(),
            rows,
        });
        self
    }

    /// Two-column "Property | Value" style table.
    pub fn kv<S: AsRef<str>>(&mut self, h1: &str, h2: &str, rows: Vec<(&str, S)>) -> &mut Self {
        let rows = rows
            .into_iter()
            .map(|(k, v)| vec![c(k), c(v.as_ref())])
            .collect();
        self.table_cells(&[h1, h2], rows)
    }

    pub fn code(&mut self, code: impl Into<String>, lang: impl Into<String>) -> &mut Self {
        self.blocks.push(Block::CodeBlock {
            code: code.into(),
            lang: lang.into(),
        });
        self
    }

    /// Heading whose text differs between Markdown and HTML.
    pub fn h_alt(
        &mut self,
        level: u8,
        md: &str,
        html: &str,
        id: &str,
        nav: Option<u8>,
    ) -> &mut Self {
        self.raw(
            format!("{} {}", "#".repeat(level as usize), markdown::escape(md)),
            format!(
                "<h{level} id=\"{}\">{}</h{level}>",
                html::encode(id),
                html::encode(html)
            ),
        );
        if let Some(n) = nav {
            self.nav_extra
                .push((self.blocks.len() - 1, html.to_string(), id.to_string(), n));
        }
        self
    }

    pub fn bullets(&mut self, items: Vec<Vec<Inline>>) -> &mut Self {
        self.blocks.push(Block::BulletList(items));
        self
    }

    pub fn raw(&mut self, markdown: impl Into<String>, html: impl Into<String>) -> &mut Self {
        self.blocks.push(Block::Raw {
            markdown: markdown.into(),
            html: html.into(),
        });
        self
    }
}
