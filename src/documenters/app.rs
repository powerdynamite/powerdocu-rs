//! Port of PowerDocu.AppDocumenter: AppDocumentationContent,
//! AppMarkdownBuilder, AppHtmlBuilder and the screen navigation graph of
//! AppDocumentationGenerator.

use std::cell::RefCell;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

use anyhow::Result;

use super::app_defaults::{default_value, parse_color};
use super::expr_html::ExprFmt;
use super::flow::{TABLE_END, heading, hlink, table_row, table_row_raw, table_start};
use crate::common::charset::{get_safe_name, sanitize_anchor_id};
use crate::common::crossdoc::{self, Fmt};
use crate::common::release::timestamp_with_version;
use crate::context::Context;
use crate::doc::html::{DEFAULT_CSS, encode, wrap_page};
use crate::doc::markdown::{self, escape};
use crate::doc::{Doc, Inline};
use crate::entities::app::{App, DataSource, Rule};
use crate::entities::expression::Expression;
use crate::entities::table::culture_cmp;
use crate::graph::Graph;

/// App properties that are colours.
pub const COLOUR_PROPERTIES: [&str; 17] = [
    "BorderColor",
    "Color",
    "DisabledBorderColor",
    "DisabledColor",
    "DisabledFill",
    "DisabledSectionColor",
    "DisabledSelectionFill",
    "Fill",
    "FocusedBorderColor",
    "HoverBorderColor",
    "HoverColor",
    "HoverFill",
    "PressedBorderColor",
    "PressedColor",
    "PressedFill",
    "SelectionColor",
    "SelectionFill",
];
pub(crate) const PROPERTIES_TO_SKIP: [&str; 2] = ["AppPreviewFlagsMap", "ControlCount"];
pub(crate) const CONTROL_PROPERTIES_TO_SKIP: [&str; 3] = ["X", "Y", "ZIndex"];
const APP_LOGO_WIDTH: u32 = 250;

const HEADER_APP_PROPERTIES: &str = "App Properties";
const HEADER_APP_INFO: &str = "App Info";
const HEADER_APP_STATISTICS: &str = "App Statistics";
const HEADER_APP_PREVIEW_FLAGS: &str = "App Preview Flags";
const HEADER_DOC_GENERATED: &str = "Documentation generated at";
const HEADER_VARIABLES: &str = "Variables & Collections";
const HEADER_GLOBAL_VARIABLES: &str = "Global Variables";
const HEADER_CONTEXT_VARIABLES: &str = "Context Variables";
const HEADER_COLLECTIONS: &str = "Collections";
const HEADER_DATASOURCES: &str = "DataSources";
const HEADER_RESOURCES: &str = "Resources";
const HEADER_CONTROLS_OVERVIEW: &str = "Controls Overview";
const HEADER_SCREEN_NAVIGATION: &str = "Screen Navigation";
pub(crate) const INFO_SCREEN_NAVIGATION: &str =
    "The following diagram shows the navigation between the different screens.";
pub(crate) const IMAGE_SCREEN_NAVIGATION: &str = "ScreenNavigation";

/// `<base>/AppDoc <name>`: GetSafeName(@"\AppDoc " + name + @"\")
pub fn app_folder(base: &Path, app_name: &str) -> PathBuf {
    let safe = get_safe_name(&format!("\\AppDoc {app_name}\\"));
    base.join(safe.trim_matches('\\'))
}

pub struct Content<'a> {
    pub ctx: &'a Context,
    pub app: &'a App,
    pub folder: PathBuf,
    pub filename: String,
    pub header: String,
    pub(crate) logo: Option<String>,
    pub(crate) background: Option<String>,
    pub(crate) statistics: Vec<(&'static str, String)>,
    pub(crate) properties: Vec<&'a Expression>,
    pub(crate) preview_flags: Option<&'a Expression>,
    pub(crate) variables_info: String,
    pub(crate) global_variables: Vec<String>,
    pub(crate) context_variables: Vec<String>,
    pub(crate) collections: Vec<String>,
    pub(crate) data_sources: Vec<&'a DataSource>,
    pub(crate) data_sources_info: String,
    pub(crate) resources_info: String,
    /// Top-level controls, sorted by name.
    pub(crate) controls: Vec<usize>,
    /// Top-level controls and all their children.
    pub(crate) all_controls: Vec<usize>,
    pub(crate) screens_info: String,
    pub(crate) controls_info: String,
    pub(crate) rendered_icons: RefCell<HashSet<String>>,
}

fn sorted(v: &[String]) -> Vec<String> {
    let mut v = v.to_vec();
    v.sort_by(|a, b| culture_cmp(a, b));
    v.dedup();
    v
}

impl<'a> Content<'a> {
    pub fn new(ctx: &'a Context, app: &'a App, base: &Path) -> Self {
        let folder = app_folder(base, &app.name);
        let prop = |n: &str| {
            app.properties
                .iter()
                .find(|p| p.operator == n)
                .and_then(|e| e.operands.first())
                .map(|o| o.display())
        };
        let screens = app
            .top
            .iter()
            .filter(|&&c| app.controls[c].kind == "screen")
            .count();
        let mut all_unsorted = 0usize;
        for &c in &app.top {
            all_unsorted += 1 + app.all_children(c).len();
        }
        let non_aux: Vec<&DataSource> = app
            .data_sources
            .iter()
            .filter(|d| !d.is_auxiliary())
            .collect();
        let statistics = vec![
            ("Screens", screens.to_string()),
            (
                "Controls (excluding Screens)",
                (all_unsorted - screens).to_string(),
            ),
            (
                "Variables",
                (app.global_variables.len() + app.context_variables.len()).to_string(),
            ),
            ("Collections", app.collections.len().to_string()),
            ("Data Sources", non_aux.len().to_string()),
            ("Resources", app.resources.len().to_string()),
        ];
        let mut properties: Vec<&Expression> = app.properties.iter().collect();
        properties.sort_by(|a, b| culture_cmp(&a.operator, &b.operator));
        let mut data_sources = non_aux;
        data_sources.sort_by(|a, b| culture_cmp(&a.name, &b.name));
        let mut controls = app.top.clone();
        controls.sort_by(|&a, &b| culture_cmp(&app.controls[a].name, &app.controls[b].name));
        let mut all_controls = Vec::new();
        for &c in &controls {
            all_controls.push(c);
            all_controls.extend(app.all_children(c));
        }
        let top_screens = controls
            .iter()
            .filter(|&&c| app.controls[c].kind == "screen")
            .count();
        Content {
            ctx,
            app,
            filename: get_safe_name(&app.name),
            header: format!("Power App Documentation - {}", app.name),
            logo: prop("LogoFileName"),
            background: prop("BackgroundColor"),
            statistics,
            preview_flags: app
                .properties
                .iter()
                .find(|p| p.operator == "AppPreviewFlagsMap"),
            properties,
            variables_info: format!(
                "There are {} Global Variables, {} Context Variables and {} Collections.",
                app.global_variables.len(),
                app.context_variables.len(),
                app.collections.len()
            ),
            global_variables: sorted(&app.global_variables),
            context_variables: sorted(&app.context_variables),
            collections: sorted(&app.collections),
            data_sources_info: format!(
                "A total of {} DataSources are located in the app:",
                data_sources.len()
            ),
            data_sources,
            resources_info: format!(
                "A total of {} Resources are located in the app:",
                app.resources.iter().filter(|r| !r.is_sample()).count()
            ),
            screens_info: format!("A total of {top_screens} Screens are located in the app."),
            controls_info: format!(
                "A total of {} Controls are located in the app.",
                all_controls.len()
            ),
            controls,
            all_controls,
            folder,
            rendered_icons: RefCell::new(HashSet::new()),
        }
    }

    pub(crate) fn kind(&self, c: usize) -> &str {
        &self.app.controls[c].kind
    }
    pub(crate) fn name(&self, c: usize) -> &str {
        &self.app.controls[c].name
    }
    pub(crate) fn screen_name(&self, c: usize) -> String {
        self.app
            .screen_of(c)
            .map(|s| self.app.controls[s].name.clone())
            .unwrap_or_default()
    }
    pub(crate) fn screens(&self) -> Vec<usize> {
        self.controls
            .iter()
            .copied()
            .filter(|&c| self.kind(c) == "screen")
            .collect()
    }
    pub(crate) fn appinfo(&self) -> Option<usize> {
        self.controls
            .iter()
            .copied()
            .find(|&c| self.kind(c) == "appinfo")
    }
    /// Controls of a screen (not the screen itself), sorted by name.
    pub(crate) fn screen_controls(&self, screen: usize) -> Vec<usize> {
        let mut v: Vec<usize> = self
            .all_controls
            .iter()
            .copied()
            .filter(|&c| {
                self.kind(c) != "appinfo"
                    && self.kind(c) != "screen"
                    && self.app.screen_of(c) == Some(screen)
            })
            .collect();
        v.sort_by(|&a, &b| culture_cmp(self.name(a), self.name(b)));
        v
    }
    pub(crate) fn sorted_rules(&self, c: usize) -> Vec<&Rule> {
        let mut rules: Vec<&Rule> = self.app.controls[c].rules.iter().collect();
        rules.sort_by(|a, b| {
            culture_cmp(&a.category, &b.category)
                .then_with(|| culture_cmp(&a.property, &b.property))
        });
        rules
    }
    pub(crate) fn sorted_children(&self, c: usize) -> Vec<usize> {
        let mut v = self.app.controls[c].children.clone();
        v.sort_by(|&a, &b| culture_cmp(self.name(a), self.name(b)));
        v
    }

    /// EnsureControlIconSaved: resources/<type>.png, 16 px wide.
    pub(crate) fn ensure_icon(&self, kind: &str) {
        if !self.rendered_icons.borrow_mut().insert(kind.to_string()) {
            return;
        }
        let svg = crate::assets_icons::control_icon(kind);
        if let Some(png) = crate::graph::png::svg_to_png_width(svg, 16) {
            let _ = std::fs::write(
                self.folder.join("resources").join(format!("{kind}.png")),
                png,
            );
        }
    }

    /// Writes resources/applogo.png (and applogoSmall.png when the logo is wider
    /// than 250 px). Returns the image to show.
    pub(crate) fn write_logo(&self) -> Option<String> {
        let logo = self.logo.as_deref().filter(|l| !l.is_empty())?;
        let data = self.app.resource_stream(logo)?;
        let res = self.folder.join("resources");
        let decoded = image::load_from_memory(data).ok();
        let bg = self
            .background
            .as_deref()
            .filter(|b| !b.is_empty())
            .map(parse_color);
        let final_img = match (bg, decoded) {
            (Some(colour), Some(img)) => {
                // G.Clear(colour) then draw the logo on top.
                let (r, g, b, a) = match colour.as_deref() {
                    Some(hex) => (
                        u8::from_str_radix(&hex[1..3], 16).unwrap_or(0),
                        u8::from_str_radix(&hex[3..5], 16).unwrap_or(0),
                        u8::from_str_radix(&hex[5..7], 16).unwrap_or(0),
                        255,
                    ),
                    None => (0, 0, 0, 0),
                };
                let mut canvas = image::RgbaImage::from_pixel(
                    img.width(),
                    img.height(),
                    image::Rgba([r, g, b, a]),
                );
                image::imageops::overlay(&mut canvas, &img.to_rgba8(), 0, 0);
                let out = image::DynamicImage::ImageRgba8(canvas);
                out.save_with_format(res.join("applogo.png"), image::ImageFormat::Png)
                    .ok()?;
                Some(out)
            }
            (_, decoded) => {
                std::fs::write(res.join("applogo.png"), data).ok()?;
                decoded
            }
        };
        if let Some(img) = final_img
            && img.width() > APP_LOGO_WIDTH
        {
            let h = APP_LOGO_WIDTH * img.height() / img.width();
            let small = img.resize_exact(
                APP_LOGO_WIDTH,
                h.max(1),
                image::imageops::FilterType::Triangle,
            );
            if small
                .save_with_format(res.join("applogoSmall.png"), image::ImageFormat::Png)
                .is_ok()
            {
                return Some("resources/applogoSmall.png".into());
            }
        }
        Some("resources/applogo.png".into())
    }

    /// Writes LocalFile resources to resources/<FileName>; returns the file name.
    pub(crate) fn write_resource(&self, name: &str, file_name: Option<String>) -> Option<String> {
        let data = self.app.resource_stream(name)?;
        let file = file_name?;
        std::fs::write(self.folder.join("resources").join(&file), data).ok()?;
        Some(file)
    }

    pub(crate) fn reference_sorted(&self, var: &str) -> Option<Vec<(usize, String)>> {
        let mut refs = self.app.references_of(var)?.clone();
        refs.sort_by(|a, b| {
            culture_cmp(self.name(a.0), self.name(b.0)).then_with(|| culture_cmp(&a.1, &b.1))
        });
        Some(refs)
    }
}

pub(crate) fn resource_file_name(r: &crate::entities::app::Resource) -> Option<String> {
    r.properties
        .iter()
        .find(|p| p.operator == "FileName")
        .and_then(|e| e.operands.first())
        .map(|o| o.display())
}

pub(crate) fn first_operand(e: &Expression) -> String {
    e.operands.first().map(|o| o.display()).unwrap_or_default()
}

/// Colour part of an RGBA(...) script: InvariantScript[..(IndexOf(')') + 1)]
pub(crate) fn colour_of(script: &str) -> Option<String> {
    let end = script.find(')').map(|i| i + 1).unwrap_or(0);
    parse_color(&script[..end])
}

// ---------------------------------------------------------------------------
// Screen navigation graph
// ---------------------------------------------------------------------------

fn label(text: &str) -> String {
    format!(
        "<table border=\"0\"><tr><td>{}</td></tr></table>",
        encode(text)
    )
}

pub fn build_screen_navigation(app: &App, folder: &Path) -> Result<()> {
    std::fs::create_dir_all(folder)?;
    let mut g = Graph::new(true, &get_safe_name(&app.name));
    g.graph_attr("compound", "true");
    g.graph_attr("fontname", "helvetica");
    g.node_default("shape", "rectangle");
    g.node_default("fontname", "helvetica");
    let screens: Vec<usize> = app
        .top
        .iter()
        .copied()
        .filter(|&c| app.controls[c].kind == "screen")
        .collect();
    let add = |g: &mut Graph, from: &str, to: &str, key: String, oval: bool| {
        let s = g.node(None, from);
        g.node_html_label(s, &label(from));
        if oval {
            g.node_attr(s, "shape", "oval");
        }
        let d = g.node(None, to);
        g.node_html_label(d, &label(to));
        g.edge(s, d, &key);
    };
    for (ce, destinations) in &app.screen_navigations {
        for destination in destinations {
            if !destination.contains('(') && !destination.contains(',') {
                if let Some(screen) = app.screen_of(*ce) {
                    let sn = &app.controls[screen].name;
                    add(
                        &mut g,
                        &get_safe_name(sn),
                        &get_safe_name(destination),
                        format!("{sn}-{destination}"),
                        false,
                    );
                } else if app.controls[*ce].kind == "appinfo" {
                    add(
                        &mut g,
                        "App",
                        &get_safe_name(destination),
                        format!("App -{destination}"),
                        true,
                    );
                }
            } else {
                for &screen in &screens {
                    let target = &app.controls[screen].name;
                    if destination.contains(target.as_str()) {
                        let sn = app
                            .screen_of(*ce)
                            .map(|s| app.controls[s].name.clone())
                            .unwrap_or_default();
                        add(
                            &mut g,
                            &get_safe_name(&sn),
                            &get_safe_name(target),
                            format!("{sn}-{target}"),
                            false,
                        );
                    }
                }
            }
        }
    }
    g.write_files(&folder.join(IMAGE_SCREEN_NAVIGATION))
}

// ---------------------------------------------------------------------------
// Markdown
// ---------------------------------------------------------------------------

fn md_name(prefix: &str, filename: &str) -> String {
    format!("{prefix} {filename}.md").replace(' ', "-")
}

fn md_link(text: &str, href: &str) -> String {
    format!("[{}]({})", escape(text), href.replace(' ', "%20"))
}

fn md_img(alt: &str, src: &str) -> String {
    format!("![{}]({})", escape(alt), src.replace(' ', "%20"))
}

pub fn write_markdown(c: &Content) -> Result<()> {
    std::fs::create_dir_all(c.folder.join("resources"))?;
    let fmt = ExprFmt { html: false };
    let main = md_name("index", &c.filename);
    let details = md_name("appdetails", &c.filename);
    let variables = md_name("variables", &c.filename);
    let datasources = md_name("datasources", &c.filename);
    let resources = md_name("resources", &c.filename);
    let controls = md_name("controls", &c.filename);
    let screen_file = |screen: &str| format!("screen {screen} {}.md", c.filename).replace(' ', "-");
    let ds_file = |name: &str| {
        format!("datasource-{}-{}.md", get_safe_name(name), c.filename).replace(' ', "-")
    };

    // Common start of every document: header, metadata table, navigation.
    let mut metadata: Vec<Vec<Vec<Inline>>> = vec![vec![
        vec![Inline::Text("App Name".into())],
        vec![Inline::Text(c.app.name.clone())],
    ]];
    if let Some(logo) = c.write_logo() {
        metadata.push(vec![
            vec![Inline::Text("App Logo".into())],
            vec![Inline::Image {
                alt: "App Logo".into(),
                src: logo,
            }],
        ]);
    }
    metadata.push(vec![
        vec![Inline::Text(HEADER_DOC_GENERATED.into())],
        vec![Inline::Text(timestamp_with_version())],
    ]);
    let mut nav: Vec<Vec<Inline>> = Vec::new();
    if let Some(s) = &c.ctx.solution {
        if c.ctx.config.documentSolution {
            nav.push(vec![Inline::Link {
                text: "Solution".into(),
                href: format!("../{}", crossdoc::solution_doc(&s.unique_name, Fmt::Md)),
            }]);
        } else {
            nav.push(vec![Inline::Text(s.unique_name.clone())]);
        }
    }
    for (l, f) in [
        ("Overview", &main),
        ("App Details", &details),
        ("Variables", &variables),
        ("DataSources", &datasources),
        ("Resources", &resources),
        ("Controls", &controls),
    ] {
        nav.push(vec![Inline::Link {
            text: l.into(),
            href: f.clone(),
        }]);
    }
    let start = || {
        let mut d = Doc::new(c.header.clone());
        d.h(1, c.header.clone());
        d.table_cells(&["Property", "Value"], metadata.clone());
        d.bullets(nav.clone());
        d
    };
    let mut files: Vec<(String, Doc)> = Vec::new();

    // index
    let mut d = start();
    d.h(2, HEADER_APP_STATISTICS);
    d.table(
        &["Component Type", "Count"],
        c.statistics
            .iter()
            .map(|(k, v)| vec![k.to_string(), v.clone()])
            .collect(),
    );
    files.push((main.clone(), d));

    // app details
    let mut d = start();
    d.h(2, HEADER_APP_PROPERTIES);
    let rows: Vec<Vec<String>> = c
        .properties
        .iter()
        .filter(|p| !PROPERTIES_TO_SKIP.contains(&p.operator.as_str()))
        .map(|p| vec![p.operator.clone(), first_operand(p)])
        .collect();
    if !rows.is_empty() {
        d.table(&["App Property", "Value"], rows);
    }
    d.h(2, HEADER_APP_INFO);
    if let Some(ai) = c.appinfo() {
        md_control_table(c, ai, &mut d, &fmt);
    }
    d.h(2, HEADER_APP_PREVIEW_FLAGS);
    if let Some(flags) = c.preview_flags {
        let rows: Vec<Vec<String>> = flags
            .operands
            .iter()
            .filter_map(|o| o.as_expr())
            .map(|e| vec![e.operator.clone(), first_operand(e)])
            .collect();
        if !rows.is_empty() {
            d.table(&["Preview Flag", "Value"], rows);
        }
    }
    files.push((details.clone(), d));

    // variables
    let mut d = start();
    d.h(2, HEADER_VARIABLES);
    d.p(c.variables_info.clone());
    for (head, list, used) in [
        (
            HEADER_GLOBAL_VARIABLES,
            &c.global_variables,
            "Variable used in:",
        ),
        (
            HEADER_CONTEXT_VARIABLES,
            &c.context_variables,
            "Variable used in:",
        ),
        (HEADER_COLLECTIONS, &c.collections, "Collection used in:"),
    ] {
        d.h(3, head);
        for var in list {
            d.h(4, var.clone());
            if let Some(refs) = c.reference_sorted(var) {
                d.p(used);
                let rows = refs
                    .iter()
                    .map(|(ctl, prop)| {
                        let link = if c.kind(*ctl) == "appinfo" {
                            Inline::Link {
                                text: "App".into(),
                                href: details.clone(),
                            }
                        } else {
                            let sn = c.screen_name(*ctl);
                            Inline::Link {
                                text: format!("{} ({sn})", c.name(*ctl)),
                                href: screen_file(&sn),
                            }
                        };
                        vec![vec![link], vec![Inline::Text(prop.clone())]]
                    })
                    .collect();
                d.table_cells(&["Control", "Property"], rows);
            }
        }
    }
    files.push((variables, d));

    // datasources (overview + one document for each)
    let mut d = start();
    d.h(2, HEADER_DATASOURCES);
    d.p(c.data_sources_info.clone());
    let mut ds_docs: Vec<(String, Doc)> = c
        .data_sources
        .iter()
        .map(|ds| (ds_file(&ds.name), start()))
        .collect();
    for (i, ds) in c.data_sources.iter().enumerate() {
        // AppMarkdownBuilder is created with its defaults (documentSampleData = false).
        if ds.is_sample() {
            continue;
        }
        d.raw(format!("### {}", md_link(&ds.name, &ds_file(&ds.name))), "");
        let dd = &mut ds_docs[i].1;
        dd.h(3, ds.name.clone());
        dd.table(
            &["Property", "Value"],
            vec![
                vec!["Name".to_string(), ds.name.clone()],
                vec!["Type".to_string(), ds.kind.clone()],
            ],
        );
        dd.h(4, "DataSource Properties");
        let standard = ds.is_standard_dataverse_table();
        let mut props: Vec<&Expression> = ds.properties.iter().collect();
        props.sort_by(|a, b| culture_cmp(&a.operator, &b.operator));
        let mut rows: Vec<Vec<Vec<Inline>>> = Vec::new();
        for e in props {
            if e.operator == "TableDefinition"
                || (standard
                    && (e.operator == "WadlMetadata"
                        || e.operator == "NativeCDSDataSourceInfoNameMapping"))
            {
                continue;
            }
            let value = if e.operands.len() > 1 {
                Inline::Html(fmt.details(std::slice::from_ref(e)))
            } else {
                Inline::Text(first_operand(e))
            };
            rows.push(vec![vec![Inline::Text(e.operator.clone())], vec![value]]);
        }
        dd.table_cells(&["Property", "Value"], rows);
        if let Some(td) = ds.table_definition() {
            dd.h(4, "Table Definition");
            dd.table(
                &["Property", "Value"],
                td.summary()
                    .into_iter()
                    .map(|(k, v)| vec![k.to_string(), v])
                    .collect(),
            );
            if c.ctx.config.documentSolution
                && let (Some(s), Some(logical)) = (&c.ctx.solution, &td.logical_name)
                && !logical.is_empty()
            {
                let display = td.display_name.clone().unwrap_or_else(|| logical.clone());
                let link = format!(
                    "../{}{}",
                    crossdoc::solution_doc(&s.unique_name, Fmt::Md),
                    crossdoc::solution_table_md_anchor(&display, logical)
                );
                dd.p_spans(vec![
                    Inline::Text("See ".into()),
                    Inline::Link {
                        text: "full table documentation in the solution".into(),
                        href: link,
                    },
                ]);
            }
        }
    }
    files.push((datasources, d));
    files.extend(ds_docs);

    // resources
    let mut d = start();
    d.h(2, HEADER_RESOURCES);
    d.p(c.resources_info.clone());
    for r in &c.app.resources {
        if r.is_sample() {
            continue;
        }
        d.h(3, r.name.clone());
        let mut rows: Vec<Vec<Vec<Inline>>> = vec![
            vec![
                vec![Inline::Text("Name".into())],
                vec![Inline::Text(r.name.clone())],
            ],
            vec![
                vec![Inline::Text("Content".into())],
                vec![Inline::Text(r.content.clone())],
            ],
            vec![
                vec![Inline::Text("Resource Kind".into())],
                vec![Inline::Text(r.kind.clone())],
            ],
        ];
        if r.kind == "LocalFile"
            && let Some(file) = c.write_resource(&r.name, resource_file_name(r))
        {
            rows.push(vec![
                vec![Inline::Text("Resource Preview".into())],
                vec![Inline::Image {
                    alt: r.name.clone(),
                    src: format!("resources/{file}"),
                }],
            ]);
        }
        let mut props: Vec<&Expression> = r.properties.iter().collect();
        props.sort_by(|a, b| culture_cmp(&a.operator, &b.operator));
        for e in props {
            rows.push(vec![
                vec![Inline::Text(e.operator.clone())],
                vec![Inline::Text(first_operand(e))],
            ]);
        }
        d.table_cells(&["Property", "Value"], rows);
    }
    files.push((resources, d));

    // controls overview
    let mut d = start();
    d.h(2, HEADER_CONTROLS_OVERVIEW);
    d.p(c.screens_info.clone());
    d.p(c.controls_info.clone());
    for &ctl in &c.controls {
        if c.kind(ctl) == "appinfo" {
            continue;
        }
        d.raw(
            format!(
                "### {}",
                md_link(
                    &format!("Screen: {}", c.name(ctl)),
                    &screen_file(c.name(ctl))
                )
            ),
            "",
        );
        let mut lines = Vec::new();
        md_control_list(c, ctl, &screen_file, &mut lines);
        d.raw(lines.join("\n"), "");
    }
    d.h(2, HEADER_SCREEN_NAVIGATION);
    d.p(INFO_SCREEN_NAVIGATION);
    d.p_spans(vec![Inline::Image {
        alt: HEADER_SCREEN_NAVIGATION.into(),
        src: format!("{IMAGE_SCREEN_NAVIGATION}.svg"),
    }]);
    files.push((controls, d));

    // one document for each screen
    for screen in c.screens() {
        let mut d = start();
        d.h(2, c.name(screen).to_string());
        md_control_table(c, screen, &mut d, &fmt);
        for ctl in c.screen_controls(screen) {
            d.h(2, c.name(ctl).to_string());
            md_control_table(c, ctl, &mut d, &fmt);
        }
        files.push((screen_file(c.name(screen)), d));
    }

    for (name, d) in files {
        std::fs::write(c.folder.join(&name), markdown::render(&d))?;
    }
    Ok(())
}

/// CreateControlList: Grynwald renders a nested list item as "- " + the inner list.
fn md_control_list(
    c: &Content,
    ctl: usize,
    screen_file: &dyn Fn(&str) -> String,
    out: &mut Vec<String>,
) {
    c.ensure_icon(c.kind(ctl));
    let anchor = c.name(ctl).to_lowercase().replace(' ', "-");
    let mut lines = vec![format!(
        "- [{} {}]({}#{})",
        md_img(c.kind(ctl), &format!("resources/{}.png", c.kind(ctl))),
        escape(c.name(ctl)),
        screen_file(&c.screen_name(ctl)),
        anchor
    )];
    for child in c.sorted_children(ctl) {
        let mut inner = Vec::new();
        md_control_list(c, child, screen_file, &mut inner);
        for (i, l) in inner.into_iter().enumerate() {
            lines.push(if i == 0 {
                format!("- {l}")
            } else {
                format!("  {l}")
            });
        }
    }
    out.extend(lines);
}

fn md_control_table(c: &Content, ctl: usize, d: &mut Doc, fmt: &ExprFmt) {
    let kind = c.kind(ctl).to_string();
    let changes_only = false; // AppMarkdownBuilder is created with its defaults
    let show_defaults = true;
    c.ensure_icon(&kind);
    let mut rows: Vec<Vec<Vec<Inline>>> = vec![vec![
        vec![Inline::Image {
            alt: kind.clone(),
            src: format!("resources/{kind}.png"),
        }],
        vec![Inline::Text(format!("Type: {kind}"))],
    ]];
    let mut category = String::new();
    for rule in c.sorted_rules(ctl) {
        let default = default_value(&kind, &rule.property);
        if changes_only && default == rule.invariant_script {
            continue;
        }
        if COLOUR_PROPERTIES.contains(&rule.property.as_str()) {
            continue;
        }
        if rule.category != category {
            if !rows.is_empty() {
                d.table_cells(&["Property", "Value"], std::mem::take(&mut rows));
            }
            category = rule.category.clone();
            d.h(3, category.clone());
        }
        let value = if rule.invariant_script.starts_with("RGBA(") {
            md_colour_cell(rule, default, show_defaults)
        } else if show_defaults
            && default != rule.invariant_script
            && !CONTROL_PROPERTIES_TO_SKIP.contains(&rule.property.as_str())
        {
            format!(
                "<table border=\"0\"><tr><td style=\"background-color:#ccffcc; width:50%;\">{}<td style=\"background-color:#ffcccc; width:50%;\">{}</td></tr></table>",
                fmt.code(&rule.invariant_script),
                default
            )
        } else {
            fmt.code(&rule.invariant_script)
        };
        rows.push(vec![
            vec![Inline::Text(rule.property.clone())],
            vec![Inline::Html(value)],
        ]);
    }
    if !rows.is_empty() {
        d.table_cells(&["Property", "Value"], std::mem::take(&mut rows));
    }
    // colour properties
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
        if changes_only && default == rule.invariant_script {
            continue;
        }
        if !header_added {
            d.h(3, "Color Properties");
            header_added = true;
        }
        let value = if rule.invariant_script.starts_with("RGBA(") {
            md_colour_cell(rule, default, show_defaults)
        } else {
            fmt.code(&rule.invariant_script)
        };
        rows.push(vec![
            vec![Inline::Text(rule.property.clone())],
            vec![Inline::Html(value)],
        ]);
    }
    if !rows.is_empty() {
        d.table_cells(&["Property", "Value"], std::mem::take(&mut rows));
    }
    let control = &c.app.controls[ctl];
    if !control.children.is_empty() || control.parent.is_some() {
        d.h(3, "Child & Parent Controls");
        let mut rows: Vec<Vec<String>> = control
            .children
            .iter()
            .map(|&ch| vec!["Child Control".to_string(), c.name(ch).to_string()])
            .collect();
        if let Some(p) = control.parent {
            rows.push(vec!["Parent Control".into(), c.name(p).to_string()]);
        }
        if !rows.is_empty() {
            d.table(&["Property", "Value"], rows);
        }
    }
}

fn md_colour_cell(rule: &Rule, default: &str, show_defaults: bool) -> String {
    let mut t = format!(
        "<table border=\"0\"><tr><td>{}</td></tr>",
        rule.invariant_script
    );
    if let Some(col) = colour_of(&rule.invariant_script) {
        t.push_str(&format!(
            "<tr><td style=\"background-color:{col}\"></td></tr>"
        ));
    }
    t.push_str("</table>");
    if show_defaults
        && default != rule.invariant_script
        && !CONTROL_PROPERTIES_TO_SKIP.contains(&rule.property.as_str())
    {
        let mut dt = format!("<table border=\"0\"><tr><td>{default}</td></tr>");
        if let Some(col) = parse_color(default) {
            dt.push_str(&format!(
                "<tr><td style=\"background-color:{col}\"></td></tr>"
            ));
        }
        dt.push_str("</table>");
        return format!(
            "<table border=\"0\"><tr><td style=\"width:50%; background-color:#ccffcc; color:black;\">{t}</td><td style=\"width:50%; background-color:#ffcccc; color:black;\">{dt}</td></tr></table>"
        );
    }
    t
}

// ---------------------------------------------------------------------------
// HTML
// ---------------------------------------------------------------------------

fn img(alt: &str, src: &str) -> String {
    format!("<img src=\"{}\" alt=\"{}\" />", encode(src), encode(alt))
}

fn para(text: &str) -> String {
    format!("<p>{}</p>\n", encode(text))
}

pub fn write_html(c: &Content) -> Result<()> {
    std::fs::create_dir_all(c.folder.join("resources"))?;
    std::fs::write(c.folder.join("style.css"), DEFAULT_CSS)?;
    let cfg = &c.ctx.config;
    let changes_only = cfg.documentChangesOnlyCanvasApps;
    let show_defaults = cfg.documentDefaultValuesCanvasApps;
    let sample_data = cfg.documentSampleData;
    let fmt = ExprFmt { html: true };
    let f = |p: &str| format!("{p}-{}.html", c.filename).replace(' ', "-");
    let (main, details, variables, datasources, resources, controls) = (
        f("index"),
        f("appdetails"),
        f("variables"),
        f("datasources"),
        f("resources"),
        f("controls"),
    );
    let ds_file = |name: &str| {
        format!("datasource-{}-{}.html", get_safe_name(name), c.filename).replace(' ', "-")
    };
    let screens = c.screens();
    let screen_file = |name: &str| -> Option<String> {
        screens.iter().any(|&s| c.name(s) == name).then(|| {
            format!("screen-{}-{}.html", get_safe_name(name), c.filename).replace(' ', "-")
        })
    };

    let nav = {
        let mut items: Vec<(String, String)> = Vec::new();
        if let Some(s) = &c.ctx.solution {
            if cfg.documentSolution {
                items.push((
                    "Solution".into(),
                    format!("../{}", crossdoc::solution_doc(&s.unique_name, Fmt::Html)),
                ));
            } else {
                items.push((s.unique_name.clone(), String::new()));
            }
        }
        for (l, file) in [
            ("Overview", &main),
            ("App Details", &details),
            ("Variables", &variables),
            ("DataSources", &datasources),
            ("Resources", &resources),
            ("Controls", &controls),
        ] {
            items.push((l.into(), file.clone()));
        }
        let mut sb = format!("<div class=\"nav-title\">{}</div>\n", encode(&c.app.name));
        sb.push_str("<ul class=\"nav-list\">\n");
        for (l, h) in items {
            sb.push_str(&format!(
                "  <li><a href=\"{}\">{}</a></li>\n",
                encode(&h),
                encode(&l)
            ));
        }
        sb.push_str("</ul>\n");
        sb
    };
    let metadata = {
        let mut sb = table_start(&["Property", "Value"]);
        sb.push_str(&table_row(&["App Name", &c.app.name]));
        if let Some(logo) = c.write_logo() {
            sb.push_str(&table_row_raw(&["App Logo", &img("App Logo", &logo)]));
        }
        sb.push_str(&table_row(&[
            HEADER_DOC_GENERATED,
            &timestamp_with_version(),
        ]));
        sb.push_str(TABLE_END);
        sb
    };
    let start = || format!("{}{metadata}\n", heading(1, &c.header));
    let save = |file: &str, title: &str, body: &str| -> Result<()> {
        std::fs::write(
            c.folder.join(file),
            wrap_page(title, body, &nav, "style.css"),
        )?;
        Ok(())
    };
    let opts = HtmlOpts {
        changes_only,
        show_defaults,
        fmt: &fmt,
    };

    // index
    let mut b = start();
    b.push_str(&heading(2, HEADER_APP_STATISTICS));
    b.push_str(&table_start(&["Component Type", "Count"]));
    for (k, v) in &c.statistics {
        b.push_str(&table_row(&[k, v]));
    }
    b.push_str(TABLE_END);
    b.push('\n');
    save(&main, &c.header, &b)?;

    // app details
    let mut b = start();
    b.push_str(&heading(2, HEADER_APP_PROPERTIES));
    b.push_str(&table_start(&["App Property", "Value"]));
    for p in &c.properties {
        if !PROPERTIES_TO_SKIP.contains(&p.operator.as_str()) {
            b.push_str(&table_row(&[&p.operator, &first_operand(p)]));
        }
    }
    b.push_str(TABLE_END);
    b.push('\n');
    b.push_str(&heading(2, HEADER_APP_INFO));
    if let Some(ai) = c.appinfo() {
        b.push_str(&html_control_table(c, ai, &opts));
    }
    b.push_str(&heading(2, HEADER_APP_PREVIEW_FLAGS));
    if let Some(flags) = c.preview_flags {
        b.push_str(&table_start(&["Preview Flag", "Value"]));
        for e in flags.operands.iter().filter_map(|o| o.as_expr()) {
            b.push_str(&table_row(&[&e.operator, &first_operand(e)]));
        }
        b.push_str(TABLE_END);
        b.push('\n');
    }
    save(&details, &format!("App Details - {}", c.app.name), &b)?;

    // variables
    let mut b = start();
    b.push_str(&heading(2, HEADER_VARIABLES));
    b.push_str(&para(&c.variables_info));
    for (head, list, used) in [
        (
            HEADER_GLOBAL_VARIABLES,
            &c.global_variables,
            "Variable used in:",
        ),
        (
            HEADER_CONTEXT_VARIABLES,
            &c.context_variables,
            "Variable used in:",
        ),
        (HEADER_COLLECTIONS, &c.collections, "Collection used in:"),
    ] {
        b.push_str(&heading(3, head));
        for var in list {
            b.push_str(&heading(4, var));
            if let Some(refs) = c.reference_sorted(var) {
                b.push_str(&para(used));
                b.push_str(&table_start(&["Control", "Property"]));
                for (ctl, prop) in refs {
                    let link = if c.kind(ctl) == "appinfo" {
                        hlink(c.name(ctl), &details)
                    } else {
                        let sn = c.screen_name(ctl);
                        let file = screen_file(&sn).unwrap_or_else(|| "#".into());
                        hlink(
                            &format!("{} ({sn})", c.name(ctl)),
                            &format!("{file}#{}", sanitize_anchor_id(c.name(ctl))),
                        )
                    };
                    b.push_str(&table_row_raw(&[&link, &encode(&prop)]));
                }
                b.push_str(TABLE_END);
                b.push('\n');
            }
        }
    }
    save(&variables, &format!("Variables - {}", c.app.name), &b)?;

    // datasources
    let mut b = start();
    b.push_str(&heading(2, HEADER_DATASOURCES));
    b.push_str(&para(&c.data_sources_info));
    for ds in &c.data_sources {
        if ds.is_sample() && !sample_data {
            continue;
        }
        let file = ds_file(&ds.name);
        b.push_str(&format!("<h3>{}</h3>\n", hlink(&ds.name, &file)));
        let mut d = start();
        d.push_str(&heading(3, &ds.name));
        d.push_str(&table_start(&["Property", "Value"]));
        d.push_str(&table_row(&["Name", &ds.name]));
        d.push_str(&table_row(&["Type", &ds.kind]));
        d.push_str(TABLE_END);
        d.push('\n');
        d.push_str(&heading(4, "DataSource Properties"));
        d.push_str(&table_start(&["Property", "Value"]));
        let standard = ds.is_standard_dataverse_table();
        let mut props: Vec<&Expression> = ds.properties.iter().collect();
        props.sort_by(|a, b| culture_cmp(&a.operator, &b.operator));
        for e in props {
            if e.operator == "TableDefinition"
                || (standard
                    && (e.operator == "WadlMetadata"
                        || e.operator == "NativeCDSDataSourceInfoNameMapping"))
            {
                continue;
            }
            if e.operands.len() > 1 {
                d.push_str(&table_row_raw(&[
                    &encode(&e.operator),
                    &fmt.details(std::slice::from_ref(e)),
                ]));
            } else {
                d.push_str(&table_row(&[&e.operator, &first_operand(e)]));
            }
        }
        d.push_str(TABLE_END);
        d.push('\n');
        if let Some(td) = ds.table_definition() {
            d.push_str(&heading(4, "Table Definition"));
            d.push_str(&table_start(&["Property", "Value"]));
            for (k, v) in td.summary() {
                d.push_str(&table_row(&[k, &v]));
            }
            d.push_str(TABLE_END);
            d.push('\n');
            if cfg.documentSolution
                && let (Some(s), Some(logical)) = (&c.ctx.solution, &td.logical_name)
                && !logical.is_empty()
            {
                let link = format!(
                    "../{}{}",
                    crossdoc::solution_doc(&s.unique_name, Fmt::Html),
                    crossdoc::solution_table_html_anchor(logical)
                );
                d.push_str(&format!(
                    "<p>See {}</p>\n",
                    hlink("full table documentation in the solution", &link)
                ));
            }
        }
        save(&file, &format!("DataSource - {}", ds.name), &d)?;
    }
    save(&datasources, &format!("DataSources - {}", c.app.name), &b)?;

    // resources
    let mut b = start();
    b.push_str(&heading(2, HEADER_RESOURCES));
    b.push_str(&para(&c.resources_info));
    for r in &c.app.resources {
        if r.is_sample() {
            continue;
        }
        b.push_str(&heading(3, &r.name));
        b.push_str(&table_start(&["Property", "Value"]));
        b.push_str(&table_row(&["Name", &r.name]));
        b.push_str(&table_row(&["Content", &r.content]));
        b.push_str(&table_row(&["Resource Kind", &r.kind]));
        if r.kind == "LocalFile"
            && let Some(file) = c.write_resource(&r.name, resource_file_name(r))
        {
            b.push_str(&table_row_raw(&[
                "Resource Preview",
                &img(&r.name, &format!("resources/{file}")),
            ]));
        }
        let mut props: Vec<&Expression> = r.properties.iter().collect();
        props.sort_by(|a, b| culture_cmp(&a.operator, &b.operator));
        for e in props {
            b.push_str(&table_row(&[&e.operator, &first_operand(e)]));
        }
        b.push_str(TABLE_END);
        b.push('\n');
    }
    save(&resources, &format!("Resources - {}", c.app.name), &b)?;

    // controls overview
    let mut b = start();
    b.push_str(&heading(2, HEADER_CONTROLS_OVERVIEW));
    b.push_str(&para(&c.screens_info));
    b.push_str(&para(&c.controls_info));
    for &ctl in &c.controls {
        if c.kind(ctl) == "appinfo" {
            continue;
        }
        let file = screen_file(c.name(ctl)).unwrap_or_else(|| "#".into());
        b.push_str(&format!(
            "<h3>{}</h3>\n",
            hlink(&format!("Screen: {}", c.name(ctl)), &file)
        ));
        b.push_str(&html_control_list(c, ctl, &screen_file));
    }
    b.push_str(&heading(2, HEADER_SCREEN_NAVIGATION));
    b.push_str(&para(INFO_SCREEN_NAVIGATION));
    b.push_str(&format!(
        "<p>{}</p>\n",
        img(
            HEADER_SCREEN_NAVIGATION,
            &format!("{IMAGE_SCREEN_NAVIGATION}.svg")
        )
    ));
    save(&controls, &format!("Controls - {}", c.app.name), &b)?;

    // one page for each screen
    for &screen in &screens {
        let mut b = start();
        b.push_str(&format!(
            "<h2 id=\"{}\">{}</h2>\n",
            encode(&sanitize_anchor_id(c.name(screen))),
            encode(c.name(screen))
        ));
        b.push_str(&html_control_table(c, screen, &opts));
        for ctl in c.screen_controls(screen) {
            b.push_str(&format!(
                "<h2 id=\"{}\">{}</h2>\n",
                encode(&sanitize_anchor_id(c.name(ctl))),
                encode(c.name(ctl))
            ));
            b.push_str(&html_control_table(c, ctl, &opts));
        }
        let file = screen_file(c.name(screen)).unwrap_or_default();
        save(
            &file,
            &format!("Screen: {} - {}", c.name(screen), c.app.name),
            &b,
        )?;
    }
    Ok(())
}

struct HtmlOpts<'f> {
    changes_only: bool,
    show_defaults: bool,
    fmt: &'f ExprFmt,
}

fn html_control_list(
    c: &Content,
    ctl: usize,
    screen_file: &dyn Fn(&str) -> Option<String>,
) -> String {
    let kind = c.kind(ctl);
    c.ensure_icon(kind);
    let file = screen_file(&c.screen_name(ctl)).unwrap_or_else(|| "#".into());
    let mut sb = String::from("<ul><li>");
    sb.push_str(&format!(
        "<a href=\"{}#{}\"><img src=\"{}\" alt=\"{}\" class=\"icon-inline\" /> {}</a>",
        encode(&file),
        sanitize_anchor_id(c.name(ctl)),
        encode(&format!("resources/{kind}.png")),
        encode(kind),
        encode(c.name(ctl))
    ));
    for child in c.sorted_children(ctl) {
        sb.push_str(&html_control_list(c, child, screen_file));
    }
    sb.push_str("</li></ul>");
    sb
}

fn html_control_table(c: &Content, ctl: usize, o: &HtmlOpts) -> String {
    let kind = c.kind(ctl).to_string();
    c.ensure_icon(&kind);
    let mut sb = table_start(&["Property", "Value"]);
    sb.push_str(&table_row_raw(&[
        &img(&kind, &format!("resources/{kind}.png")),
        &format!("Type: {}", encode(&kind)),
    ]));
    // PowerDocu leaves this first table open when the first category starts;
    // it is closed here so that the page stays valid HTML.
    let mut category: Option<String> = None;
    for rule in c.sorted_rules(ctl) {
        let default = default_value(&kind, &rule.property);
        if o.changes_only && default == rule.invariant_script {
            continue;
        }
        if COLOUR_PROPERTIES.contains(&rule.property.as_str()) {
            continue;
        }
        if category.as_deref() != Some(rule.category.as_str()) {
            sb.push_str(TABLE_END);
            sb.push('\n');
            category = Some(rule.category.clone());
            sb.push_str(&heading(3, &rule.category));
            sb.push_str(&table_start(&["Property", "Value"]));
        }
        if rule.invariant_script.starts_with("RGBA(") {
            sb.push_str(&html_colour_row(rule, default, o.show_defaults));
        } else if o.show_defaults
            && default != rule.invariant_script
            && !CONTROL_PROPERTIES_TO_SKIP.contains(&rule.property.as_str())
        {
            sb.push_str(&table_row_raw(&[
                &encode(&rule.property),
                &format!(
                    "<span class=\"changed-value\">{}</span> <span class=\"default-value\">{}</span>",
                    o.fmt.code(&rule.invariant_script),
                    encode(default)
                ),
            ]));
        } else {
            sb.push_str(&table_row_raw(&[
                &encode(&rule.property),
                &o.fmt.code(&rule.invariant_script),
            ]));
        }
    }
    sb.push_str(TABLE_END);
    sb.push('\n');

    let mut colour = String::new();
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
        if colour.is_empty() {
            colour.push_str(&heading(3, "Color Properties"));
            colour.push_str(&table_start(&["Property", "Value"]));
        }
        if rule.invariant_script.starts_with("RGBA(") {
            colour.push_str(&html_colour_row(rule, default, o.show_defaults));
        } else {
            colour.push_str(&table_row_raw(&[
                &encode(&rule.property),
                &o.fmt.code(&rule.invariant_script),
            ]));
        }
    }
    if !colour.is_empty() {
        colour.push_str(TABLE_END);
        colour.push('\n');
        sb.push_str(&colour);
    }

    let control = &c.app.controls[ctl];
    if !control.children.is_empty() || control.parent.is_some() {
        sb.push_str(&heading(3, "Child & Parent Controls"));
        sb.push_str(&table_start(&["Property", "Value"]));
        for &ch in &control.children {
            sb.push_str(&table_row(&["Child Control", c.name(ch)]));
        }
        if let Some(p) = control.parent {
            sb.push_str(&table_row(&["Parent Control", c.name(p)]));
        }
        sb.push_str(TABLE_END);
        sb.push('\n');
    }
    sb
}

fn html_colour_row(rule: &Rule, default: &str, show_defaults: bool) -> String {
    let mut v = encode(&rule.invariant_script);
    if let Some(col) = colour_of(&rule.invariant_script) {
        v.push_str(&format!(
            " <span class=\"color-swatch\" style=\"background-color:{col}\"></span>"
        ));
    }
    if show_defaults
        && default != rule.invariant_script
        && !CONTROL_PROPERTIES_TO_SKIP.contains(&rule.property.as_str())
    {
        v.push_str(&format!(
            "<br/><span class=\"changed-value\">{}</span> <span class=\"default-value\">{}</span>",
            encode(&rule.invariant_script),
            encode(default)
        ));
    }
    table_row_raw(&[&encode(&rule.property), &v])
}
