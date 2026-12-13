//! Port of AppWordDocBuilder: one main document and one document per screen.

use anyhow::Result;

use crate::common::charset::get_safe_name;
use crate::common::release::timestamp_with_version;
use crate::documenters::app::{
    COLOUR_PROPERTIES, CONTROL_PROPERTIES_TO_SKIP, Content, IMAGE_SCREEN_NAVIGATION,
    INFO_SCREEN_NAVIGATION, PROPERTIES_TO_SKIP, colour_of, resource_file_name,
};
use crate::documenters::app_defaults::{default_value, parse_color};
use crate::docx::{
    CELL_HEADER_BACKGROUND, Docx, E, Table, cell, header_row, merged_row, para, png_size, row, run,
    run_with_linebreaks, shading, table_block, text, wt,
};
use crate::entities::app::Rule;

use super::expression_table;

struct Opts {
    changes_only: bool,
    show_defaults: bool,
    sample_data: bool,
}

/// A colour for a cell fill: hex without '#'.
fn fill(colour: &str) -> String {
    colour.trim_start_matches('#').to_string()
}

pub fn write(c: &Content) -> Result<()> {
    let cfg = &c.ctx.config;
    let template = cfg.wordTemplate.as_deref().filter(|t| !t.is_empty());
    // AppDocumentationGenerator passes documentDefaultValuesCanvasApps for
    // "changes only" when there is no template.
    let o = Opts {
        changes_only: if template.is_none() {
            cfg.documentDefaultValuesCanvasApps
        } else {
            cfg.documentChangesOnlyCanvasApps
        },
        show_defaults: cfg.documentDefaultValuesCanvasApps,
        sample_data: cfg.documentSampleData,
    };
    std::fs::create_dir_all(&c.folder)?;
    let mut d = super::new_doc(c.ctx);
    if cfg.addTableOfContents {
        d.table_of_contents();
    }
    app_properties(c, &o, &mut d);
    variables(c, &mut d);
    data_sources(c, &o, &mut d);
    resources(c, &mut d);
    controls_overview(c, &mut d);
    d.save(&c.folder.join(&c.filename))?;

    for screen in c.screens() {
        let mut d = super::new_doc(c.ctx);
        d.heading(&c.header, "Heading1");
        let mut t = Table::new();
        t.push(row(&[text("App Name"), text(&c.app.name)]));
        t.push(row(&[
            text("Documentation generated at"),
            text(timestamp_with_version()),
        ]));
        d.table(&t);
        d.break_para();
        d.heading(c.name(screen), "Heading2");
        d.empty_para();
        controls_table(c, &o, &mut d, screen);
        for ctl in c.screen_controls(screen) {
            d.heading(c.name(ctl), "Heading3");
            d.empty_para();
            controls_table(c, &o, &mut d, ctl);
        }
        d.break_para();
        d.save(&c.folder.join(format!(
            "{} - {} Screen",
            c.filename,
            get_safe_name(c.name(screen))
        )))?;
    }
    Ok(())
}

/// An image at most `max` pixels wide.
fn limited_image(d: &mut Docx, data: &[u8], max: i64) -> Option<E> {
    let img = image::load_from_memory(data).ok()?;
    let (w, h) = (img.width() as i64, img.height() as i64);
    if w == 0 {
        return None;
    }
    let used = w.min(max);
    let (bytes, ext) = if png_size(data).is_some() {
        (data.to_vec(), "png")
    } else {
        let mut out = std::io::Cursor::new(Vec::new());
        img.write_to(&mut out, image::ImageFormat::Png).ok()?;
        (out.into_inner(), "png")
    };
    let id = d.add_image(bytes, ext);
    Some(d.image(&id, used, used * h / w))
}

fn app_properties(c: &Content, o: &Opts, d: &mut Docx) {
    let _ = o;
    d.heading(&c.header, "Heading1");
    d.empty_para();
    let mut t = Table::new();
    t.push(row(&[text("App Name"), text(&c.app.name)]));
    if let Some(s) = &c.ctx.solution {
        t.push(row(&[text("Solution"), text(&s.unique_name)]));
    }
    if let Some(logo) = c.logo.as_deref().filter(|l| !l.is_empty())
        && let Some(data) = c.app.resource_stream(logo)
        && let Some(icon) = limited_image(d, data, 400)
    {
        let bg = c
            .background
            .as_deref()
            .filter(|b| !b.is_empty())
            .and_then(parse_color);
        match bg {
            Some(colour) => {
                let E::Drawing(dr) = &icon else {
                    unreachable!()
                };
                t.push(format!(
                    "<w:tr>{}{}</w:tr>",
                    cell(
                        "<w:tcW w:w=\"900\" w:type=\"pct\"/>",
                        &para(&crate::docx::bold_run(&text("App Logo")))
                    ),
                    cell(&shading(&fill(&colour)), &para(&format!("<w:r>{dr}</w:r>")))
                ));
            }
            None => t.push(row(&[text("App Logo"), icon])),
        }
    }
    t.push(row(&[
        text("Documentation generated at"),
        text(timestamp_with_version()),
    ]));
    let mut st = Table::new();
    for (k, v) in &c.statistics {
        st.push(row(&[text(*k), text(v)]));
    }
    t.push(row(&[text("App Statistics"), E::Table(st)]));
    d.table(&t);
    d.break_para();

    d.heading("App Properties", "Heading1");
    d.empty_para();
    let mut t = Table::new();
    for p in &c.properties {
        if !PROPERTIES_TO_SKIP.contains(&p.operator.as_str()) {
            t = expression_table(Some(p), Some(t), 1.0, false, true);
        }
    }
    d.table(&t);
    d.break_para();

    d.heading("App Info", "Heading1");
    d.empty_para();
    if let Some(ai) = c.appinfo() {
        controls_table(c, o, d, ai);
    }
    d.heading("App Preview Flags", "Heading1");
    d.empty_para();
    let mut t = Table::new();
    if let Some(flags) = c.preview_flags {
        for f in flags.operands.iter().filter_map(|o| o.as_expr()) {
            t = expression_table(Some(f), Some(t), 1.0, false, true);
        }
    }
    d.table(&t);
    d.break_para();
}

fn variables(c: &Content, d: &mut Docx) {
    d.heading("Variables & Collections", "Heading1");
    d.text_para(&c.variables_info);
    for (head, list, kind) in [
        ("Global Variables", &c.global_variables, 0),
        ("Context Variables", &c.context_variables, 1),
        ("Collections", &c.collections, 2),
    ] {
        d.heading(head, "Heading2");
        let mut t = Table::new();
        t.push(header_row(&[
            text(if kind == 2 {
                "Collection Name"
            } else {
                "Variable Name"
            }),
            text("Used In"),
        ]));
        for var in list {
            let mut rt = Table::new();
            if let Some(refs) = c.reference_sorted(var) {
                rt.push(header_row(&[text("Control"), text("Property")]));
                for (ctl, prop) in refs {
                    let who = if kind == 0 && c.kind(ctl) == "appinfo" {
                        "App".to_string()
                    } else if kind == 2 {
                        c.name(ctl).to_string()
                    } else {
                        format!("{} ({})", c.name(ctl), c.screen_name(ctl))
                    };
                    rt.push(row(&[text(who), text(prop)]));
                }
            }
            t.push(row(&[text(var), E::Table(rt)]));
        }
        d.table(&t);
        d.break_para();
    }
}

fn data_sources(c: &Content, o: &Opts, d: &mut Docx) {
    d.heading("DataSources", "Heading1");
    d.text_para(&c.data_sources_info);
    for ds in &c.data_sources {
        if ds.is_sample() && !o.sample_data {
            continue;
        }
        d.heading(&ds.name, "Heading2");
        d.empty_para();
        let mut t = Table::new();
        t.push(row(&[text("Name"), text(&ds.name)]));
        t.push(row(&[text("Type"), text(&ds.kind)]));
        t.push(merged_row(
            &text("DataSource Properties"),
            2,
            CELL_HEADER_BACKGROUND,
        ));
        let standard = ds.is_standard_dataverse_table();
        let mut props: Vec<_> = ds.properties.iter().collect();
        props.sort_by(|a, b| crate::entities::table::culture_cmp(&a.operator, &b.operator));
        for e in props {
            if standard
                && (e.operator == "WadlMetadata"
                    || e.operator == "NativeCDSDataSourceInfoNameMapping")
            {
                continue;
            }
            if e.operator == "TableDefinition" {
                match crate::entities::app::TableDefinitionInfo::parse(e) {
                    Some(info) => {
                        t.push(merged_row(
                            &text("Table Definition"),
                            2,
                            CELL_HEADER_BACKGROUND,
                        ));
                        for (k, v) in info.summary() {
                            t.push(row(&[text(k), text(v)]));
                        }
                        if !info.privileges.is_empty() {
                            t.push(merged_row(&text("Privileges"), 2, CELL_HEADER_BACKGROUND));
                            for (n, ty) in &info.privileges {
                                t.push(row(&[text(n), text(ty)]));
                            }
                        }
                    }
                    None => t = expression_table(Some(e), Some(t), 1.0, true, false),
                }
            } else {
                t = expression_table(Some(e), Some(t), 1.0, true, false);
            }
        }
        d.table(&t);
        d.break_para();
    }
    d.break_para();
}

fn resources(c: &Content, d: &mut Docx) {
    d.heading("Resources", "Heading1");
    d.text_para(&c.resources_info);
    for r in &c.app.resources {
        if r.is_sample() {
            continue;
        }
        d.heading(&r.name, "Heading2");
        d.empty_para();
        let mut t = Table::new();
        t.push(row(&[text("Name"), text(&r.name)]));
        t.push(row(&[text("Content"), text(&r.content)]));
        t.push(row(&[text("Resource Kind"), text(&r.kind)]));
        if r.kind == "LocalFile"
            && let Some(data) = c.app.resource_stream(&r.name)
        {
            let file = resource_file_name(r).unwrap_or_default();
            let icon = if file.to_lowercase().ends_with("svg") {
                let svg = String::from_utf8_lossy(data).into_owned();
                Some(d.svg(&svg, 400, 400))
            } else {
                limited_image(d, data, 400)
            };
            t.push(row(&[
                text("Resource Preview"),
                icon.unwrap_or_else(|| {
                    text("Resource Preview is not available, media file is invalid.")
                }),
            ]));
        }
        t.push(merged_row(
            &text("Resource Properties"),
            2,
            CELL_HEADER_BACKGROUND,
        ));
        let mut props: Vec<_> = r.properties.iter().collect();
        props.sort_by(|a, b| crate::entities::table::culture_cmp(&a.operator, &b.operator));
        for e in props {
            t = expression_table(Some(e), Some(t), 1.0, true, false);
        }
        d.table(&t);
        d.break_para();
    }
    d.break_para();
}

fn controls_overview(c: &Content, d: &mut Docx) {
    d.heading("Controls Overview", "Heading1");
    d.text_para(&c.screens_info);
    d.text_para(&c.controls_info);
    for &ctl in &c.controls {
        if c.kind(ctl) == "appinfo" {
            continue;
        }
        d.heading(&format!("Screen: {}", c.name(ctl)), "Heading2");
        control_tree(c, d, ctl, 0);
        d.break_para();
    }
    d.break_para();
    d.heading("Screen Navigation", "Heading2");
    d.text_para(INFO_SCREEN_NAVIGATION);
    let base = c.folder.join(IMAGE_SCREEN_NAVIGATION);
    if let Ok(png) = std::fs::read(base.with_extension("png")) {
        let (w, h) = png_size(&png)
            .map(|(w, h)| (w as i64, h as i64))
            .unwrap_or((1, 1));
        let img = match std::fs::read(base.with_extension("svg")) {
            Ok(svg) => d.svg_and_png(svg, png, w, h),
            Err(_) => {
                let id = d.add_image(png, "png");
                d.image(&id, w, h)
            }
        };
        d.push(&para(&run(&img)));
    }
    d.break_para();
}

/// AppendControlTree: indented paragraphs with an icon.
fn control_tree(c: &Content, d: &mut Docx, ctl: usize, depth: usize) {
    let kind = c.kind(ctl).to_string();
    let icon = d.svg(crate::assets_icons::control_icon(&kind), 16, 16);
    let ppr = if depth > 0 {
        format!("<w:pPr><w:ind w:left=\"{}\"/></w:pPr>", depth * 360)
    } else {
        String::new()
    };
    d.push(&format!(
        "<w:p>{ppr}{}<w:r><w:t xml:space=\"preserve\"> </w:t></w:r><w:r>{}</w:r></w:p>",
        run(&icon),
        wt(&format!("{} [{kind}]", c.name(ctl)))
    ));
    for child in c.sorted_children(ctl) {
        control_tree(c, d, child, depth + 1);
    }
}

/// addAppControlsTable
fn controls_table(c: &Content, o: &Opts, d: &mut Docx, ctl: usize) {
    let kind = c.kind(ctl).to_string();
    let mut t = Table::new();
    let mut tt = Table::none();
    let icon = d.svg(crate::assets_icons::control_icon(&kind), 16, 16);
    tt.push(row(&[icon, text(&kind)]));
    t.push(row(&[text("Type"), E::Table(tt)]));
    let mut category = String::new();
    for rule in c.sorted_rules(ctl) {
        let default = default_value(&kind, &rule.property);
        if o.changes_only && default == rule.invariant_script {
            continue;
        }
        if COLOUR_PROPERTIES.contains(&rule.property.as_str()) {
            continue;
        }
        if rule.category != category {
            category = rule.category.clone();
            t.push(merged_row(&text(&category), 2, CELL_HEADER_BACKGROUND));
        }
        t.push(property_row(rule, default, o));
    }
    let mut header_added = false;
    for prop in COLOUR_PROPERTIES {
        let Some(rule) = c.app.controls[ctl]
            .rules
            .iter()
            .find(|r| r.property == prop)
        else {
            continue;
        };
        let default = default_value(&kind, &rule.property);
        if o.changes_only && default == rule.invariant_script {
            continue;
        }
        if !header_added {
            t.push(merged_row(
                &text("Color Properties"),
                2,
                CELL_HEADER_BACKGROUND,
            ));
            header_added = true;
        }
        t.push(property_row(rule, default, o));
    }
    let control = &c.app.controls[ctl];
    if !control.children.is_empty() || control.parent.is_some() {
        t.push(merged_row(
            &text("Child & Parent Controls"),
            2,
            CELL_HEADER_BACKGROUND,
        ));
        let mut ct = Table::none();
        for &ch in &control.children {
            ct.push(row(&[text(c.name(ch))]));
        }
        t.push(row(&[text("Child Controls"), E::Table(ct)]));
        if let Some(p) = control.parent {
            t.push(row(&[text("Parent Control"), text(c.name(p))]));
        }
    }
    d.table(&t);
    d.break_para();
}

fn property_row(rule: &Rule, default: &str, o: &Opts) -> String {
    if rule.invariant_script.starts_with("RGBA(") {
        colour_row(rule, default, o)
    } else {
        let changed = o.show_defaults
            && default != rule.invariant_script
            && !CONTROL_PROPERTIES_TO_SKIP.contains(&rule.property.as_str());
        if changed {
            let mut vt = Table::none();
            vt.push(changed_default_row(
                &para(&run(&run_with_linebreaks(&rule.invariant_script))),
                &para(&run(&text(default))),
            ));
            row(&[text(&rule.property), E::Table(vt)])
        } else {
            row(&[text(&rule.property), text(&rule.invariant_script)])
        }
    }
}

/// CreateChangedDefaultColourRow (cells with block content).
fn changed_default_row(first: &str, second: &str) -> String {
    let w = "<w:tcW w:w=\"2500\" w:type=\"pct\"/>";
    format!(
        "<w:tr>{}{}</w:tr>",
        cell(&format!("{w}{}", shading("ccffcc")), first),
        cell(&format!("{w}{}", shading("ffcccc")), second)
    )
}

/// CreateColorTable
fn colour_row(rule: &Rule, default: &str, o: &Opts) -> String {
    let mut ct = Table::none();
    ct.push(row(&[text(&rule.invariant_script)]));
    if let Some(col) = colour_of(&rule.invariant_script) {
        ct.push(merged_row(&text(""), 1, &fill(&col)));
    }
    if o.show_defaults
        && default != rule.invariant_script
        && !CONTROL_PROPERTIES_TO_SKIP.contains(&rule.property.as_str())
    {
        let mut dt = Table::none();
        dt.push(row(&[text(default)]));
        if let Some(col) = parse_color(default) {
            dt.push(merged_row(&text(""), 1, &fill(&col)));
        }
        let mut changes = Table::none();
        // CreateRow(firstTable, secondTable): the first cell gets width 900
        // and is made bold; then the shading and 50% width are applied.
        changes.push(changed_default_row(&table_block(&ct), &table_block(&dt)));
        return row(&[text(&rule.property), E::Table(changes)]);
    }
    row(&[text(&rule.property), E::Table(ct)])
}
