//! Port of FormSvgBuilder.cs: a wireframe SVG (and PNG) of each table form.

use std::collections::HashMap;
use std::path::Path;

use anyhow::Result;

use crate::common::charset::get_safe_name;
use crate::doc::html::encode as esc;
use crate::entities::table::{FormEntity, FormSection, FormTab, TableEntity};

const FORM_WIDTH: i32 = 800;
const TAB_BAR_HEIGHT: i32 = 36;
const TAB_PADDING_H: i32 = 16;
const TAB_SPACING: i32 = 4;
const TAB_FONT_SIZE: i32 = 12;
const COLUMN_GAP: i32 = 8;
const SECTION_PADDING: i32 = 8;
const SECTION_HEADER_HEIGHT: i32 = 22;
const SECTION_SPACING: i32 = 8;
const CONTROL_ROW_HEIGHT: i32 = 28;
const CONTROL_PADDING_V: i32 = 4;
const FORM_PADDING: i32 = 12;
const FONT_SIZE: i32 = 11;
const SMALL_FONT_SIZE: i32 = 9;

const FORM_BORDER_COLOR: &str = "#d2d0ce";
const FORM_BG_COLOR: &str = "#ffffff";
const TAB_BAR_BG_COLOR: &str = "#f3f2f1";
const TAB_ACTIVE_BG_COLOR: &str = "#ffffff";
const TAB_ACTIVE_TEXT_COLOR: &str = "#0078d4";
const TAB_INACTIVE_TEXT_COLOR: &str = "#605e5c";
const TAB_ACTIVE_BORDER_COLOR: &str = "#0078d4";
const SECTION_BORDER_COLOR: &str = "#edebe9";
const SECTION_HEADER_BG_COLOR: &str = "#faf9f8";
const SECTION_HEADER_TEXT_COLOR: &str = "#323130";
const CONTROL_BG_COLOR: &str = "#ffffff";
const CONTROL_BORDER_COLOR: &str = "#8a8886";
const LABEL_TEXT_COLOR: &str = "#605e5c";
const CONTROL_TEXT_COLOR: &str = "#323130";
const HIDDEN_OVERLAY_COLOR: &str = "#f3f2f1";
const HIDDEN_TEXT_COLOR: &str = "#a19f9d";
const FORM_HEADER_COLOR: &str = "#0078d4";
const DISABLED_BG_COLOR: &str = "#f3f2f1";
const DISABLED_BORDER_COLOR: &str = "#c8c6c4";
const HIDDEN_CONTROL_BG_COLOR: &str = "#faf9f8";

/// Writes `Dataverse/<table>-form-<type>-<name>.svg/.png` for each form with
/// tabs. Returns "form name|form type" -> relative SVG path.
pub fn generate_form_svgs(
    table: &TableEntity,
    folder: &Path,
    names: &HashMap<String, String>,
) -> Result<HashMap<String, String>> {
    let mut out = HashMap::new();
    let dir = folder.join("Dataverse");
    std::fs::create_dir_all(&dir)?;
    for form in table.forms() {
        if form.tabs().is_empty() {
            continue;
        }
        let type_label = form.form_type_display_name();
        let safe = get_safe_name(&format!(
            "{}-form-{}-{}",
            table.name(),
            type_label,
            form.form_name()
        ))
        .replace(' ', "-");
        let file = format!("{safe}.svg");
        let path = dir.join(&file);
        if written().lock().unwrap().insert(path.clone()) {
            let svg = build_form_svg(&form, &table.localized_name(), names);
            std::fs::write(&path, &svg)?;
            if let Some(png) = crate::graph::png::svg_to_png(&svg) {
                std::fs::write(path.with_extension("png"), png)?;
            }
        }
        out.insert(
            format!("{}|{type_label}", form.form_name()),
            format!("Dataverse/{file}"),
        );
    }
    Ok(out)
}

fn written() -> &'static std::sync::Mutex<std::collections::HashSet<std::path::PathBuf>> {
    static W: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<std::path::PathBuf>>> =
        std::sync::OnceLock::new();
    W.get_or_init(Default::default)
}

struct ColMeasure {
    sections: Vec<(FormSection, i32)>,
    total: i32,
}

fn measure_section(s: &FormSection) -> i32 {
    let h = s.controls().len() as i32 * CONTROL_ROW_HEIGHT + CONTROL_PADDING_V * 2;
    SECTION_HEADER_HEIGHT + h.max(CONTROL_PADDING_V * 2)
}

fn measure_tab(tab: &FormTab) -> (i32, Vec<ColMeasure>) {
    let mut cols = Vec::new();
    let mut add = |sections: Vec<FormSection>| {
        let mut m = ColMeasure {
            sections: Vec::new(),
            total: 0,
        };
        for s in sections {
            let h = measure_section(&s);
            m.total += h + SECTION_SPACING;
            m.sections.push((s, h));
        }
        cols.push(m);
    };
    let fc = tab.columns();
    if fc.is_empty() {
        add(tab.sections());
    } else {
        for c in fc {
            add(c.sections());
        }
    }
    let mut total = cols.iter().map(|c| c.total).max().unwrap_or(0) + SECTION_PADDING * 2;
    if total < 40 {
        total = 40;
    }
    (total, cols)
}

fn utf16_len(s: &str) -> i32 {
    s.encode_utf16().count() as i32
}

pub fn build_form_svg(
    form: &FormEntity,
    table_display_name: &str,
    names: &HashMap<String, String>,
) -> String {
    let tabs = form.tabs();
    let header_h = 30;
    let measures: Vec<(i32, Vec<ColMeasure>)> = tabs.iter().map(measure_tab).collect();
    let mut y = header_h;
    for (h, _) in &measures {
        y += TAB_BAR_HEIGHT + h + FORM_PADDING;
    }
    let total_h = y + FORM_PADDING;
    let total_w = FORM_WIDTH + 2;
    let mut sb = String::new();
    let mut l = |s: String| {
        sb.push_str(&s);
        sb.push_str("\r\n");
    };
    l(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{total_w}\" height=\"{total_h}\" viewBox=\"0 0 {total_w} {total_h}\" font-family=\"Segoe UI, Helvetica, Arial, sans-serif\">"
    ));
    l("<defs>".into());
    l("  <style>".into());
    l(format!(
        "    .form-label {{ font-size: {SMALL_FONT_SIZE}px; fill: {LABEL_TEXT_COLOR}; }}"
    ));
    l(format!(
        "    .form-control-text {{ font-size: {FONT_SIZE}px; fill: {CONTROL_TEXT_COLOR}; }}"
    ));
    l(format!(
        "    .section-header-text {{ font-size: {FONT_SIZE}px; fill: {SECTION_HEADER_TEXT_COLOR}; font-weight: 600; }}"
    ));
    l(format!(
        "    .tab-text-active {{ font-size: {TAB_FONT_SIZE}px; fill: {TAB_ACTIVE_TEXT_COLOR}; font-weight: 600; }}"
    ));
    l(format!(
        "    .tab-text-inactive {{ font-size: {TAB_FONT_SIZE}px; fill: {TAB_INACTIVE_TEXT_COLOR}; }}"
    ));
    l("    .form-header-text { font-size: 14px; fill: #ffffff; font-weight: 600; }".into());
    l(format!(
        "    .hidden-text {{ font-size: {SMALL_FONT_SIZE}px; fill: {HIDDEN_TEXT_COLOR}; font-style: italic; }}"
    ));
    l("  </style>".into());
    l("</defs>".into());

    let mut cy = 0;
    l(format!(
        "<rect x=\"1\" y=\"{cy}\" width=\"{FORM_WIDTH}\" height=\"{header_h}\" rx=\"4\" ry=\"4\" fill=\"{FORM_HEADER_COLOR}\" />"
    ));
    l(format!(
        "<text x=\"{}\" y=\"{}\" class=\"form-header-text\">{} — {} ({})</text>",
        FORM_PADDING + 8,
        cy + 20,
        esc(&form.form_name()),
        esc(table_display_name),
        esc(&form.form_type_display_name())
    ));
    cy += header_h;

    for (ti, (content_h, cols)) in measures.iter().enumerate() {
        let start = cy;
        l(format!(
            "<rect x=\"1\" y=\"{start}\" width=\"{FORM_WIDTH}\" height=\"{TAB_BAR_HEIGHT}\" fill=\"{TAB_BAR_BG_COLOR}\" stroke=\"{FORM_BORDER_COLOR}\" stroke-width=\"1\" />"
        ));
        let mut tab_x = TAB_SPACING + 1;
        for (i, tab) in tabs.iter().enumerate() {
            let mut name = tab.name();
            if !tab.is_visible() {
                name.push_str(" 👁");
            }
            let w = utf16_len(&name) * 7 + TAB_PADDING_H * 2;
            let ty = start + TAB_BAR_HEIGHT / 2 + 4;
            if i == ti {
                l(format!(
                    "<rect x=\"{tab_x}\" y=\"{start}\" width=\"{w}\" height=\"{TAB_BAR_HEIGHT}\" fill=\"{TAB_ACTIVE_BG_COLOR}\" />"
                ));
                l(format!(
                    "<rect x=\"{tab_x}\" y=\"{}\" width=\"{w}\" height=\"3\" fill=\"{TAB_ACTIVE_BORDER_COLOR}\" />",
                    start + TAB_BAR_HEIGHT - 3
                ));
                l(format!(
                    "<text x=\"{}\" y=\"{ty}\" class=\"tab-text-active\">{}</text>",
                    tab_x + TAB_PADDING_H,
                    esc(&name)
                ));
            } else {
                l(format!(
                    "<text x=\"{}\" y=\"{ty}\" class=\"tab-text-inactive\">{}</text>",
                    tab_x + TAB_PADDING_H,
                    esc(&name)
                ));
            }
            tab_x += w + TAB_SPACING;
        }
        let content_y = start + TAB_BAR_HEIGHT;
        l(format!(
            "<rect x=\"1\" y=\"{content_y}\" width=\"{FORM_WIDTH}\" height=\"{content_h}\" fill=\"{FORM_BG_COLOR}\" stroke=\"{FORM_BORDER_COLOR}\" stroke-width=\"1\" />"
        ));
        if !tabs[ti].is_visible() {
            l(format!(
                "<rect x=\"1\" y=\"{content_y}\" width=\"{FORM_WIDTH}\" height=\"{content_h}\" fill=\"{HIDDEN_OVERLAY_COLOR}\" fill-opacity=\"0.5\" />"
            ));
            l(format!(
                "<text x=\"{}\" y=\"{}\" text-anchor=\"middle\" class=\"hidden-text\">(hidden tab)</text>",
                FORM_WIDTH / 2,
                content_y + 16
            ));
        }
        if !cols.is_empty() {
            let n = cols.len() as i32;
            let avail = FORM_WIDTH - FORM_PADDING * 2 - (n - 1) * COLUMN_GAP;
            let cw = avail / n;
            for (c, col) in cols.iter().enumerate() {
                let col_x = 1 + FORM_PADDING + c as i32 * (cw + COLUMN_GAP);
                let mut col_y = content_y + SECTION_PADDING;
                for (section, h) in &col.sections {
                    render_section(&mut l, section, col_x, col_y, cw, *h, names);
                    col_y += h + SECTION_SPACING;
                }
            }
        }
        cy += TAB_BAR_HEIGHT + content_h + FORM_PADDING;
    }
    l("</svg>".into());
    sb
}

fn render_section(
    l: &mut impl FnMut(String),
    s: &FormSection,
    x: i32,
    y: i32,
    width: i32,
    height: i32,
    names: &HashMap<String, String>,
) {
    l(format!(
        "<rect x=\"{x}\" y=\"{y}\" width=\"{width}\" height=\"{height}\" rx=\"2\" ry=\"2\" fill=\"{FORM_BG_COLOR}\" stroke=\"{SECTION_BORDER_COLOR}\" stroke-width=\"1\" />"
    ));
    l(format!(
        "<rect x=\"{x}\" y=\"{y}\" width=\"{width}\" height=\"{SECTION_HEADER_HEIGHT}\" rx=\"2\" ry=\"2\" fill=\"{SECTION_HEADER_BG_COLOR}\" />"
    ));
    let mut label = s.name();
    if !s.is_visible() {
        label.push_str(" (hidden)");
    }
    l(format!(
        "<text x=\"{}\" y=\"{}\" class=\"section-header-text\">{}</text>",
        x + SECTION_PADDING,
        y + 15,
        esc(&label)
    ));
    if !s.is_visible() {
        l(format!(
            "<rect x=\"{x}\" y=\"{}\" width=\"{width}\" height=\"{}\" fill=\"{HIDDEN_OVERLAY_COLOR}\" fill-opacity=\"0.4\" />",
            y + SECTION_HEADER_HEIGHT,
            height - SECTION_HEADER_HEIGHT
        ));
    }
    let mut cy = y + SECTION_HEADER_HEIGHT + CONTROL_PADDING_V;
    let w = width - SECTION_PADDING * 2;
    let x = x + SECTION_PADDING;
    for c in s.controls() {
        let field = c.data_field_name();
        let label = match names.get(&field.to_lowercase()) {
            Some(dn) if !field.is_empty() && !dn.is_empty() => format!("{dn} ({field})"),
            _ => c.display_label(),
        };
        let disabled = c.is_disabled();
        let hidden = !c.is_visible();
        let (mut bg, mut border) = if disabled {
            (DISABLED_BG_COLOR, DISABLED_BORDER_COLOR)
        } else {
            (CONTROL_BG_COLOR, CONTROL_BORDER_COLOR)
        };
        if hidden {
            bg = HIDDEN_CONTROL_BG_COLOR;
            border = DISABLED_BORDER_COLOR;
        }
        let suffix = if hidden { " (hidden)" } else { "" };
        if !c.is_label_hidden() {
            let class = if hidden { "hidden-text" } else { "form-label" };
            l(format!(
                "<text x=\"{}\" y=\"{}\" class=\"{class}\">{}</text>",
                x + 4,
                cy + 10,
                esc(&format!("{label}{suffix}"))
            ));
            let iy = cy + 12;
            l(format!(
                "<rect x=\"{}\" y=\"{iy}\" width=\"{}\" height=\"14\" rx=\"2\" ry=\"2\" fill=\"{bg}\" stroke=\"{border}\" stroke-width=\"0.5\" />",
                x + 2,
                w - 4
            ));
            if disabled && !hidden {
                l(format!(
                    "<text x=\"{}\" y=\"{}\" style=\"font-size: 9px; fill: {HIDDEN_TEXT_COLOR};\">🔒</text>",
                    x + w - 16,
                    iy + 11
                ));
            }
        } else {
            l(format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" rx=\"2\" ry=\"2\" fill=\"{bg}\" stroke=\"{border}\" stroke-width=\"0.5\" />",
                x + 2,
                cy + 2,
                w - 4,
                CONTROL_ROW_HEIGHT - 6
            ));
            let class = if hidden {
                "hidden-text"
            } else {
                "form-control-text"
            };
            l(format!(
                "<text x=\"{}\" y=\"{}\" class=\"{class}\">{}</text>",
                x + 8,
                cy + 16,
                esc(&format!("{label}{suffix}"))
            ));
        }
        cy += CONTROL_ROW_HEIGHT;
    }
}
