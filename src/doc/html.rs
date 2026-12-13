//! HTML renderer. Page frame, side navigation and stylesheet follow
//! PowerDocu.Common/HtmlBuilder.cs.

use super::*;

pub const DEFAULT_CSS: &str = include_str!("../../assets/style.css");

pub fn encode(s: &str) -> String {
    let mut o = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' => o.push_str("&quot;"),
            '\'' => o.push_str("&#39;"),
            _ => o.push(ch),
        }
    }
    o
}

/// Render a full page. `file_name` is the page's own file name (for nav links),
/// `css` the relative path of style.css.
pub fn render(doc: &Doc, file_name: &str, css: &str) -> String {
    let mut body = String::new();
    for b in &doc.blocks {
        match b {
            Block::Heading {
                level, text, id, ..
            } => match id {
                Some(id) => body.push_str(&format!(
                    "<h{level} id=\"{}\">{}</h{level}>\n",
                    encode(id),
                    encode(text)
                )),
                None => body.push_str(&format!("<h{level}>{}</h{level}>\n", encode(text))),
            },
            Block::Paragraph(spans) => {
                body.push_str("<p>");
                body.push_str(&inlines(spans));
                body.push_str("</p>\n");
            }
            Block::Table { headers, rows } => {
                body.push_str("<table>\n<thead><tr>\n");
                for h in headers {
                    body.push_str(&format!("  <th>{}</th>\n", encode(h)));
                }
                body.push_str("</tr></thead>\n<tbody>\n");
                for r in rows {
                    body.push_str("<tr>");
                    for c in r {
                        body.push_str("<td>");
                        body.push_str(&inlines(c));
                        body.push_str("</td>");
                    }
                    body.push_str("</tr>\n");
                }
                body.push_str("</tbody></table>\n");
            }
            Block::BulletList(items) => {
                body.push_str("<ul>");
                for i in items {
                    body.push_str("<li>");
                    body.push_str(&inlines(i));
                    body.push_str("</li>");
                }
                body.push_str("</ul>\n");
            }
            Block::CodeBlock { code, lang } => {
                let class = if lang.is_empty() {
                    String::new()
                } else {
                    format!(" class=\"language-{lang}\"")
                };
                body.push_str(&format!(
                    "<pre><code{class}>{}</code></pre>\n",
                    encode(code)
                ));
            }
            Block::Raw { html, .. } => {
                body.push_str(html);
                body.push('\n');
            }
        }
    }

    let mut nav: Vec<(String, String, u8)> = doc.nav_prefix.clone();
    for (i, b) in doc.blocks.iter().enumerate() {
        if let Block::Heading {
            text,
            id: Some(id),
            nav: Some(level),
            ..
        } = b
        {
            nav.push((text.clone(), format!("{file_name}#{id}"), *level));
        }
        for (_, label, id, level) in doc.nav_extra.iter().filter(|e| e.0 == i) {
            nav.push((label.clone(), format!("{file_name}#{id}"), *level));
        }
    }
    nav.extend(doc.nav_suffix.iter().cloned());
    let mut navigation = String::new();
    if let Some(t) = &doc.nav_title {
        navigation.push_str(&format!("<div class=\"nav-title\">{}</div>\n", encode(t)));
    }
    navigation.push_str(&navigation_list(&nav));
    wrap_page(&doc.title, &body, &navigation, css)
}

fn inlines(spans: &[Inline]) -> String {
    let mut o = String::new();
    for s in spans {
        match s {
            Inline::Text(x) => {
                o.push_str(&encode(x).replace("\r\n", "<br/>").replace('\n', "<br/>"))
            }
            Inline::Bold(x) => o.push_str(&format!("<strong>{}</strong>", encode(x))),
            Inline::Italic(x) => o.push_str(&format!("<em>{}</em>", encode(x))),
            Inline::Code(x) => {
                if x.contains('\n') {
                    o.push_str(&format!("<pre><code>{}</code></pre>", encode(x)))
                } else {
                    o.push_str(&format!("<code>{}</code>", encode(x)))
                }
            }
            Inline::Link { text, href } => o.push_str(&format!(
                "<a href=\"{}\">{}</a>",
                encode(href),
                encode(text)
            )),
            Inline::Image { alt, src } => o.push_str(&format!(
                "<img src=\"{}\" alt=\"{}\" />",
                encode(src),
                encode(alt)
            )),
            Inline::LineBreak => o.push_str("<br/>"),
            Inline::Html(h) => o.push_str(h),
            Inline::Alt { html, .. } => o.push_str(&inlines(std::slice::from_ref(html))),
        }
    }
    o
}

pub fn wrap_page(title: &str, body: &str, navigation: &str, css: &str) -> String {
    let mut sb = String::new();
    sb.push_str("<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n");
    sb.push_str("  <meta charset=\"UTF-8\">\n");
    sb.push_str("  <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">\n");
    sb.push_str(&format!("  <title>{}</title>\n", encode(title)));
    sb.push_str(&format!("  <link rel=\"stylesheet\" href=\"{css}\">\n"));
    sb.push_str("</head>\n<body>\n<div class=\"page-wrapper\">\n  <nav class=\"sidebar\">\n");
    sb.push_str(navigation);
    sb.push_str("\n  </nav>\n  <main class=\"content\">\n");
    sb.push_str(body);
    sb.push_str("\n  </main>\n</div>\n<script>\n");
    sb.push_str("document.querySelectorAll('.nav-toggle').forEach(function(btn){\n");
    sb.push_str("  btn.addEventListener('click',function(e){\n");
    sb.push_str("    e.preventDefault();\n");
    sb.push_str("    var parent=this.closest('.nav-parent');\n");
    sb.push_str("    parent.classList.toggle('collapsed');\n");
    sb.push_str("  });\n});\n</script>\n</body>\n</html>\n");
    sb
}

/// Port of HtmlBuilder.NavigationList(items with level): collapsible parents,
/// up to three levels.
pub fn navigation_list(list: &[(String, String, u8)]) -> String {
    let mut sb = String::from("<ul class=\"nav-list\">\n");
    let mut i = 0usize;
    while i < list.len() {
        let (label, href, level) = &list[i];
        let has_children = i + 1 < list.len() && list[i + 1].2 > *level;
        if has_children {
            sb.push_str("  <li class=\"nav-parent collapsed\">\n");
            sb.push_str(&format!(
                "    <div class=\"nav-parent-row\"><a href=\"{}\">{}</a><button class=\"nav-toggle\" aria-label=\"Toggle\">&#9662;</button></div>\n",
                encode(href),
                encode(label)
            ));
            let child_level = list[i + 1].2;
            sb.push_str("    <ul class=\"nav-children\">\n");
            i += 1;
            while i < list.len() && list[i].2 >= child_level {
                let (cl, ch, clev) = &list[i];
                let child_has_children = i + 1 < list.len() && list[i + 1].2 > *clev;
                if child_has_children && *clev == child_level {
                    sb.push_str("      <li class=\"nav-parent collapsed\">\n");
                    sb.push_str(&format!(
                        "        <div class=\"nav-parent-row\"><a href=\"{}\">{}</a><button class=\"nav-toggle\" aria-label=\"Toggle\">&#9662;</button></div>\n",
                        encode(ch),
                        encode(cl)
                    ));
                    let gc_level = list[i + 1].2;
                    sb.push_str("        <ul class=\"nav-children\">\n");
                    i += 1;
                    while i < list.len() && list[i].2 >= gc_level {
                        sb.push_str(&format!(
                            "          <li class=\"nav-sub-{}\"><a href=\"{}\">{}</a></li>\n",
                            list[i].2,
                            encode(&list[i].1),
                            encode(&list[i].0)
                        ));
                        i += 1;
                    }
                    sb.push_str("        </ul>\n      </li>\n");
                } else {
                    sb.push_str(&format!(
                        "      <li class=\"nav-sub-{clev}\"><a href=\"{}\">{}</a></li>\n",
                        encode(ch),
                        encode(cl)
                    ));
                    i += 1;
                }
            }
            sb.push_str("    </ul>\n  </li>\n");
        } else {
            sb.push_str(&format!(
                "  <li><a href=\"{}\">{}</a></li>\n",
                encode(href),
                encode(label)
            ));
            i += 1;
        }
    }
    sb.push_str("</ul>\n");
    sb
}
