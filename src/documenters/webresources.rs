//! Port of WebResourceMarkdownBuilder.cs and WebResourceHtmlBuilder.cs:
//! `webresources-<solution>.md/.html` and one page per text web resource
//! in `WebResources/`.

use std::path::Path;

use anyhow::Result;

use crate::common::charset::{get_safe_name, sanitize_anchor_id};
use crate::common::crossdoc::{self, Fmt};
use crate::context::Context;
use crate::doc::html::{DEFAULT_CSS, encode, navigation_list, wrap_page};
use crate::doc::markdown;
use crate::entities::customizations::WebResource;
use crate::entities::table::culture_cmp;

use super::writer::{C, W, row, t, trow};

fn format_size(bytes: usize) -> String {
    if bytes < 1024 {
        format!("{bytes} B")
    } else if bytes < 1024 * 1024 {
        format!("{:.1} KB", bytes as f64 / 1024.0)
    } else {
        format!("{:.1} MB", bytes as f64 / (1024.0 * 1024.0))
    }
}

fn image_file(wr: &WebResource) -> String {
    format!(
        "{}{}",
        get_safe_name(wr.name.as_deref().unwrap_or("")),
        wr.file_extension()
    )
}

pub fn write(ctx: &Context, folder: &Path, html: bool) -> Result<()> {
    let s = ctx.solution.as_ref().unwrap();
    let Some(cust) = s.customizations.as_ref() else {
        return Ok(());
    };
    let fmt = if html { Fmt::Html } else { Fmt::Md };
    std::fs::create_dir_all(folder)?;
    if html {
        std::fs::write(folder.join("style.css"), DEFAULT_CSS)?;
    }
    let all = cust.web_resources();
    if all.is_empty() {
        return Ok(());
    }
    let wr_dir = folder.join("WebResources");
    std::fs::create_dir_all(&wr_dir)?;
    for wr in all.iter().filter(|w| w.is_image_type()) {
        if let Some(c) = &wr.content {
            std::fs::write(wr_dir.join(image_file(wr)), c)?;
        }
    }

    let mut sorted: Vec<&WebResource> = all.iter().collect();
    sorted.sort_by(|a, b| culture_cmp(&a.label(), &b.label()));
    let index = crossdoc::web_resource_doc(&s.unique_name, fmt);
    let name = |w: &WebResource| w.name.clone().unwrap_or_default();
    let detail = |w: &WebResource| crossdoc::web_resource_detail(&name(w), fmt);
    let images: Vec<&WebResource> = sorted
        .iter()
        .copied()
        .filter(|w| w.is_image_type() && w.content.is_some())
        .collect();
    let texts: Vec<&WebResource> = sorted
        .iter()
        .copied()
        .filter(|w| w.is_text_type() && w.content.is_some() && !w.is_image_type())
        .collect();

    // Index page
    let mut w = W::new(html);
    w.h(1, "Web Resources", "");
    w.p(&format!(
        "This solution contains {} web resource(s).",
        all.len()
    ));
    w.h(2, "Overview", "overview");
    let rows = sorted
        .iter()
        .map(|wr| {
            let first = if wr.is_text_type() && wr.content.is_some() {
                C::Link(wr.label(), detail(wr))
            } else {
                t(wr.label())
            };
            row(vec![
                first,
                t(name(wr)),
                t(wr.type_display_name()),
                t(wr.introduced_version.clone().unwrap_or_default()),
            ])
        })
        .collect();
    w.table(&["Display Name", "Name", "Type", "Version"], rows);
    if !images.is_empty() {
        w.h(2, "Images", "images");
        for wr in &images {
            w.h(
                3,
                &wr.label(),
                &sanitize_anchor_id(&format!("wr-{}", name(wr))),
            );
            let mut rows = vec![
                trow(vec!["Name".to_string(), name(wr)]),
                trow(vec!["Type".to_string(), wr.type_display_name()]),
                trow(vec![
                    "Version".to_string(),
                    wr.introduced_version.clone().unwrap_or_default(),
                ]),
            ];
            if !html {
                rows.push(trow(vec![
                    "File Size".to_string(),
                    format_size(wr.content.as_ref().unwrap().len()),
                ]));
            }
            w.table(&["Property", "Value"], rows);
            let img = format!("WebResources/{}", image_file(wr));
            if html {
                w.raw_html("<div class=\"wr-image\" style=\"margin: 12px 0; padding: 12px; border: 1px solid #ddd; border-radius: 4px; background: #f9f9f9;\">");
                w.raw_html(&format!(
                    "  <img src=\"{}\" alt=\"{}\" style=\"max-width: 100%; max-height: 400px;\" />",
                    encode(&img),
                    encode(&wr.label())
                ));
                w.raw_html("</div>");
            } else {
                w.p_cells(vec![C::Img(wr.label(), img)]);
            }
        }
    }
    if !texts.is_empty() {
        w.h(2, "Scripts and Markup", "scripts-and-markup");
        let rows = texts
            .iter()
            .map(|wr| {
                row(vec![
                    C::Link(wr.label(), detail(wr)),
                    t(wr.type_display_name()),
                    t(format_size(wr.content.as_ref().unwrap().len())),
                ])
            })
            .collect();
        w.table(&["Name", "Type", "Size"], rows);
    }
    if html {
        let solution_page = crossdoc::solution_doc(&s.unique_name, Fmt::Html);
        let mut nav: Vec<(String, String, u8)> = vec![
            ("← Solution".into(), solution_page, 0),
            ("Overview".into(), format!("{index}#overview"), 0),
        ];
        if !images.is_empty() {
            nav.push(("Images".into(), format!("{index}#images"), 0));
            for wr in &images {
                nav.push((
                    wr.label(),
                    format!(
                        "{index}#{}",
                        sanitize_anchor_id(&format!("wr-{}", name(wr)))
                    ),
                    1,
                ));
            }
        }
        if !texts.is_empty() {
            nav.push((
                "Scripts and Markup".into(),
                format!("{index}#scripts-and-markup"),
                0,
            ));
            for wr in &texts {
                nav.push((wr.label(), detail(wr), 1));
            }
        }
        let navigation = format!(
            "<div class=\"nav-title\">Web Resources</div>\n{}",
            navigation_list(&nav)
        );
        let page = wrap_page(
            &format!("Web Resources - {}", s.unique_name),
            &w.body,
            &navigation,
            "style.css",
        );
        std::fs::write(folder.join(&index), page)?;
        std::fs::write(wr_dir.join("style.css"), DEFAULT_CSS)?;
    } else {
        std::fs::write(folder.join(&index), markdown::render(&w.md))?;
    }

    // Detail pages (in the original order, as PowerDocu)
    for wr in all
        .iter()
        .filter(|w| w.is_text_type() && w.content.is_some())
    {
        let content = wr.content.as_ref().unwrap();
        let mut w = W::new(html);
        let label = wr.label();
        w.h(1, &label, "");
        w.table(
            &["Property", "Value"],
            vec![
                trow(vec!["Internal Name".to_string(), name(wr)]),
                trow(vec!["Type".to_string(), wr.type_display_name()]),
                trow(vec![
                    "Introduced Version".to_string(),
                    wr.introduced_version.clone().unwrap_or_default(),
                ]),
                trow(vec![
                    "Is Customizable",
                    if wr.is_customizable { "Yes" } else { "No" },
                ]),
                trow(vec!["Is Hidden", if wr.is_hidden { "Yes" } else { "No" }]),
                trow(vec!["File Size".to_string(), format_size(content.len())]),
            ],
        );
        w.h(2, "Source Code", "source-code");
        let text = String::from_utf8_lossy(content).into_owned();
        if html {
            w.raw_html(&format!("<pre><code>{}</code></pre>", encode(&text)));
        } else {
            let text = if text.encode_utf16().count() > 50000 {
                let cut: String = text.chars().take(50000).collect();
                format!("{cut}\n... (truncated)")
            } else {
                text
            };
            w.md.code(text, wr.code_language());
        }
        if wr.is_image_type() {
            w.h(2, "Preview", "preview");
            if html {
                w.raw_html("<div style=\"margin: 12px 0; padding: 12px; border: 1px solid #ddd; border-radius: 4px; background: #f9f9f9;\">");
                w.raw_html(&format!(
                    "  <img src=\"{}\" alt=\"{}\" style=\"max-width: 100%; max-height: 400px;\" />",
                    encode(&image_file(wr)),
                    encode(&label)
                ));
                w.raw_html("</div>");
            } else {
                w.p_cells(vec![C::Img(label.clone(), image_file(wr))]);
            }
        }
        let path = folder.join(detail(wr));
        if html {
            let mut nav: Vec<(String, String, u8)> = vec![
                ("← Web Resources".into(), format!("../{index}"), 0),
                (
                    "← Solution".into(),
                    format!("../{}", crossdoc::solution_doc(&s.unique_name, Fmt::Html)),
                    0,
                ),
                ("Properties".into(), "#".into(), 0),
                ("Source Code".into(), "#source-code".into(), 0),
            ];
            if wr.is_image_type() {
                nav.push(("Preview".into(), "#preview".into(), 0));
            }
            let navigation = format!(
                "<div class=\"nav-title\">{}</div>\n{}",
                encode(&label),
                navigation_list(&nav)
            );
            let page = wrap_page(
                &format!("{label} - Web Resource"),
                &w.body,
                &navigation,
                "../style.css",
            );
            std::fs::write(path, page)?;
        } else {
            w.p_cells(vec![C::Link(
                "\u{2190} Back to Web Resources".into(),
                format!("../{index}"),
            )]);
            std::fs::write(path, markdown::render(&w.md))?;
        }
    }
    Ok(())
}
