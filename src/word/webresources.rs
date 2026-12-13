//! Port of WebResourceWordDocBuilder.

use std::path::Path;

use anyhow::Result;

use crate::common::charset::get_safe_name;
use crate::context::Context;
use crate::docx::{Docx, Table, esc, header_row, para, row, run, text};
use crate::entities::customizations::WebResource;
use crate::entities::table::culture_cmp;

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

pub fn write(ctx: &Context, folder: &Path) -> Result<()> {
    let s = ctx.solution.as_ref().unwrap();
    let Some(cust) = s.customizations.as_ref() else {
        return Ok(());
    };
    let all = cust.web_resources();
    if all.is_empty() {
        return Ok(());
    }
    std::fs::create_dir_all(folder)?;
    // ExtractWebResourceContent
    let wr_dir = folder.join("WebResources");
    std::fs::create_dir_all(&wr_dir)?;
    for wr in all.iter().filter(|w| w.is_image_type()) {
        if let Some(c) = &wr.content {
            std::fs::write(wr_dir.join(image_file(wr)), c)?;
        }
    }
    let mut sorted: Vec<&WebResource> = all.iter().collect();
    sorted.sort_by(|a, b| culture_cmp(&a.label(), &b.label()));
    let name = |w: &WebResource| w.name.clone().unwrap_or_default();
    let version = |w: &WebResource| w.introduced_version.clone().unwrap_or_default();

    let mut d = super::new_doc(ctx);
    // BuildOverview
    d.heading(&format!("Web Resources - {}", s.unique_name), "Heading1");
    d.text_para(&format!(
        "This solution contains {} web resource(s).",
        all.len()
    ));
    d.heading("Overview", "Heading2");
    let mut t = Table::new();
    t.push(header_row(&[
        text("Display Name"),
        text("Name"),
        text("Type"),
        text("Version"),
    ]));
    for wr in &sorted {
        let shown = wr
            .display_name
            .clone()
            .filter(|n| !n.is_empty())
            .unwrap_or_else(|| name(wr));
        t.push(row(&[
            text(shown),
            text(name(wr)),
            text(wr.type_display_name()),
            text(version(wr)),
        ]));
    }
    d.table(&t);
    d.empty_para();

    // BuildImageSection
    let images: Vec<&WebResource> = sorted
        .iter()
        .copied()
        .filter(|w| w.is_image_type() && w.content.is_some())
        .collect();
    if !images.is_empty() {
        d.heading("Images", "Heading2");
        for wr in images {
            d.heading(&wr.label(), "Heading3");
            let mut t = Table::new();
            t.push(row(&[text("Name"), text(name(wr))]));
            t.push(row(&[text("Type"), text(wr.type_display_name())]));
            t.push(row(&[text("Version"), text(version(wr))]));
            t.push(row(&[
                text("File Size"),
                text(format_size(wr.content.as_ref().unwrap().len())),
            ]));
            d.table(&t);
            d.empty_para();
            insert_image(&mut d, wr, &wr_dir);
        }
    }

    // BuildTextResourceSections
    let texts: Vec<&WebResource> = sorted
        .iter()
        .copied()
        .filter(|w| w.is_text_type() && w.content.is_some())
        .collect();
    if !texts.is_empty() {
        d.heading("Scripts and Markup", "Heading2");
        for wr in texts {
            let content = wr.content.as_ref().unwrap();
            d.heading(&wr.label(), "Heading3");
            let mut t = Table::new();
            t.push(row(&[text("Internal Name"), text(name(wr))]));
            t.push(row(&[text("Type"), text(wr.type_display_name())]));
            t.push(row(&[text("Introduced Version"), text(version(wr))]));
            t.push(row(&[
                text("Is Customizable"),
                text(if wr.is_customizable { "Yes" } else { "No" }),
            ]));
            t.push(row(&[
                text("Is Hidden"),
                text(if wr.is_hidden { "Yes" } else { "No" }),
            ]));
            t.push(row(&[text("File Size"), text(format_size(content.len()))]));
            d.table(&t);
            d.empty_para();
            let mut code = String::from_utf8_lossy(content).into_owned();
            if code.encode_utf16().count() > 50000 {
                code = code.chars().take(50000).collect::<String>() + "\n... (truncated)";
            }
            source_code_block(&mut d, &code);
            if wr.is_image_type() {
                d.heading("Preview", "Heading4");
                insert_image(&mut d, wr, &wr_dir);
            }
        }
    }

    d.save(&folder.join(format!("WebResources - {}", get_safe_name(&s.unique_name))))?;
    Ok(())
}

/// InsertWebResourceImage
fn insert_image(d: &mut Docx, wr: &WebResource, wr_dir: &Path) {
    let Some(content) = &wr.content else { return };
    if !wr_dir.join(image_file(wr)).exists() {
        return;
    }
    if wr.web_resource_type.as_deref() == Some("11") {
        let svg = String::from_utf8_lossy(content).into_owned();
        let img = d.svg(&svg, 400, 300);
        d.push(&para(&run(&img)));
        d.empty_para();
        return;
    }
    let ext = match wr.web_resource_type.as_deref() {
        Some("6") => "jpg",
        Some("7") => "gif",
        _ => "png",
    };
    match image::load_from_memory(content) {
        Ok(img) => {
            let (w, h) = (img.width() as i64, img.height() as i64);
            let id = d.add_image(content.clone(), ext);
            let drawing = d.image(&id, w, h);
            d.push(&para(&run(&drawing)));
            d.empty_para();
        }
        Err(_) => d.text_para("[Image could not be embedded]"),
    }
}

/// AddSourceCodeBlock
fn source_code_block(d: &mut Docx, code: &str) {
    let code = code.replace("\r\n", "\n").replace('\r', "\n");
    for line in code.split('\n') {
        d.push(&para(&format!(
            "<w:r><w:rPr><w:rFonts w:ascii=\"Consolas\" w:hAnsi=\"Consolas\"/><w:sz w:val=\"16\"/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r>",
            esc(line)
        )));
    }
    d.empty_para();
}
