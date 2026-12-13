//! Port of PowerDocu.AppModuleDocumenter: model-driven app pages (Markdown and
//! HTML) and the site map SVG.

use std::path::{Path, PathBuf};

use anyhow::Result;

use super::flow::{TABLE_END, hlink, table_row, table_row_raw};
use crate::common::charset::get_safe_name;
use crate::common::crossdoc::{self, Fmt};
use crate::common::release::timestamp_with_version;
use crate::context::Context;
use crate::doc::html::{DEFAULT_CSS, encode, wrap_page};
use crate::doc::{Doc, Inline, markdown};
use crate::entities::app_module::{AppElement, AppModule, SiteMap, ootb_role_name};
use crate::entities::table::culture_cmp;

const HEADER_SECURITY_ROLES: &str = "Security Roles";
const HEADER_NAVIGATION: &str = "Navigation (Site Map)";
const HEADER_TABLES: &str = "Tables";
const HEADER_VIEWS: &str = "Views";
const HEADER_CUSTOM_PAGES: &str = "Custom Pages";
const HEADER_APP_SETTINGS: &str = "App Settings";
const HEADER_DOC_GENERATED: &str = "Documentation generated at";

pub fn mda_folder(base: &Path, display_name: &str) -> PathBuf {
    let safe = get_safe_name(&format!("\\MDADoc {display_name}\\"));
    base.join(safe.trim_matches('\\'))
}

pub struct Content<'a> {
    pub ctx: &'a Context,
    pub m: &'a AppModule,
    pub folder: PathBuf,
    pub filename: String,
}

fn bool_str(b: bool) -> &'static str {
    if b { "True" } else { "False" }
}

impl<'a> Content<'a> {
    pub fn new(ctx: &'a Context, m: &'a AppModule, base: &Path) -> Self {
        Content {
            ctx,
            m,
            folder: mda_folder(base, &m.display_name()),
            filename: get_safe_name(&m.display_name()),
        }
    }

    fn can_link_solution(&self) -> bool {
        self.ctx.config.documentSolution && self.ctx.solution.is_some()
    }
    fn solution_doc(&self, fmt: Fmt) -> String {
        self.ctx
            .solution
            .as_ref()
            .map(|s| crossdoc::solution_doc(&s.unique_name, fmt))
            .unwrap_or_default()
    }

    /// GetRoleNameById
    pub fn role_name(&self, id: &str) -> String {
        if id.is_empty() {
            return id.to_string();
        }
        let want = id.trim_matches(|c| c == '{' || c == '}');
        if let Some(c) = self
            .ctx
            .solution
            .as_ref()
            .and_then(|s| s.customizations.as_ref())
            && let Some(r) = c.roles().into_iter().find(|r| {
                r.id.trim_matches(|c| c == '{' || c == '}')
                    .eq_ignore_ascii_case(want)
            })
        {
            return r.name;
        }
        ootb_role_name(id)
            .map(str::to_string)
            .unwrap_or_else(|| id.to_string())
    }

    /// GetTableDisplayName
    pub fn table_display_name(&self, schema: &str) -> String {
        if schema.is_empty() {
            return String::new();
        }
        match self
            .ctx
            .tables()
            .iter()
            .find(|t| t.name().eq_ignore_ascii_case(schema))
        {
            Some(t) if !t.localized_name().is_empty() => t.localized_name(),
            _ => schema.to_string(),
        }
    }

    /// GetViewDetails: (view name, table name, query type)
    pub fn view_details(&self, view_id: &str) -> (String, String, String) {
        if view_id.is_empty() {
            return (String::new(), String::new(), String::new());
        }
        let want = view_id.trim_matches(|c| c == '{' || c == '}');
        for t in self.ctx.tables() {
            for v in t.views() {
                if v.view_id()
                    .trim_matches(|c| c == '{' || c == '}')
                    .eq_ignore_ascii_case(want)
                {
                    let name = v.view_name();
                    let table = if t.localized_name().is_empty() {
                        t.name()
                    } else {
                        t.localized_name()
                    };
                    return (
                        if name.is_empty() {
                            view_id.to_string()
                        } else {
                            name
                        },
                        table,
                        v.query_type_display_name(),
                    );
                }
            }
        }
        (view_id.to_string(), String::new(), String::new())
    }

    pub(crate) fn sorted_views(&self) -> Vec<(String, (String, String, String))> {
        let mut v: Vec<(String, (String, String, String))> = self
            .m
            .views()
            .into_iter()
            .map(|c| (c.id.clone(), self.view_details(&c.id)))
            .collect();
        v.sort_by(|a, b| culture_cmp(&a.1.1, &b.1.1).then_with(|| culture_cmp(&a.1.0, &b.1.0)));
        v
    }

    /// GetCustomPageDisplayName
    pub fn custom_page_display_name(&self, page: &AppElement) -> String {
        if !page.canvas_app_name.is_empty()
            && let Some(resolved) = self
                .ctx
                .solution
                .as_ref()
                .and_then(|s| s.customizations.as_ref())
                .and_then(|c| c.app_name_by_schema_name(&page.canvas_app_name))
                .filter(|r| !r.is_empty())
        {
            return self
                .ctx
                .apps
                .iter()
                .find(|a| a.name.eq_ignore_ascii_case(&resolved))
                .map(|a| a.name.clone())
                .unwrap_or(resolved);
        }
        if page.canvas_app_name.is_empty() {
            page.unique_name.clone()
        } else {
            page.canvas_app_name.clone()
        }
    }

    pub(crate) fn canvas_app_for_page(&self, page: &AppElement) -> Option<String> {
        let d = self.custom_page_display_name(page);
        self.ctx
            .apps
            .iter()
            .find(|a| a.name.eq_ignore_ascii_case(&d))
            .map(|a| a.name.clone())
    }

    fn sitemap_file(&self) -> String {
        format!("sitemap-{}.svg", self.filename.replace(' ', "-"))
    }
}

// ---------------------------------------------------------------------------
// Site map SVG (SiteMapSvgBuilder)
// ---------------------------------------------------------------------------

const CANVAS_PADDING: i64 = 20;
const AREA_SPACING: i64 = 16;
const AREA_MIN_WIDTH: i64 = 240;
const GROUP_SPACING: i64 = 12;
const SUB_AREA_ROW_HEIGHT: i64 = 38;
const GROUP_HEADER_HEIGHT: i64 = 28;
const GROUP_PADDING: i64 = 8;
const AREA_HEADER_HEIGHT: i64 = 36;
const AREA_PADDING: i64 = 10;
const CHARS_PER_PIXEL_TITLE: f64 = 6.5;
const CHARS_PER_PIXEL_DETAIL: f64 = 5.5;
const ICON_AND_PADDING_WIDTH: i64 = 28;
const BG: &str = "#ffffff";
const AREA_HEADER_BG: &str = "#0078d4";
const AREA_BORDER: &str = "#d2d0ce";
const GROUP_HEADER_BG: &str = "#f3f2f1";
const GROUP_BORDER: &str = "#edebe9";
const SUB_AREA_DETAIL: &str = "#605e5c";

fn clen(s: &str) -> usize {
    s.encode_utf16().count()
}

fn area_width(area: &crate::entities::app_module::SiteMapArea) -> i64 {
    let mut max = 0i64;
    for g in &area.groups {
        max = max.max((clen(&g.title) as f64 * CHARS_PER_PIXEL_TITLE) as i64 + GROUP_PADDING * 2);
        for s in &g.sub_areas {
            let title = s.title_or_id();
            let detail = s.target_description();
            let tw = (clen(title) as f64 * CHARS_PER_PIXEL_TITLE) as i64 + ICON_AND_PADDING_WIDTH;
            let dw = if detail.is_empty() {
                0
            } else {
                (clen(&detail) as f64 * CHARS_PER_PIXEL_DETAIL) as i64 + ICON_AND_PADDING_WIDTH
            };
            max = max.max(tw.max(dw));
        }
    }
    AREA_MIN_WIDTH.max(max + AREA_PADDING * 2 + GROUP_PADDING * 2)
}

fn truncate(text: &str, max_px: i64, cpp: f64) -> String {
    let max_chars = ((max_px as f64 / cpp) as i64).max(4) as usize;
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max_chars {
        return text.to_string();
    }
    let mut s: String = chars[..max_chars - 3].iter().collect();
    s.push_str("...");
    s
}

pub fn site_map_svg(sm: &SiteMap) -> Option<String> {
    if sm.areas.is_empty() {
        return None;
    }
    let measures: Vec<(i64, i64)> = sm
        .areas
        .iter()
        .map(|a| {
            let mut h = AREA_HEADER_HEIGHT + AREA_PADDING;
            for g in &a.groups {
                h += GROUP_HEADER_HEIGHT
                    + g.sub_areas.len() as i64 * SUB_AREA_ROW_HEIGHT
                    + GROUP_PADDING * 2
                    + GROUP_SPACING;
            }
            (h, area_width(a))
        })
        .collect();
    let total_h = measures.iter().map(|m| m.0).max().unwrap_or(0) + CANVAS_PADDING * 2;
    let total_w = CANVAS_PADDING * 2
        + measures.iter().map(|m| m.1).sum::<i64>()
        + (measures.len() as i64 - 1) * AREA_SPACING;
    let mut sb = String::new();
    let line = |sb: &mut String, s: String| {
        sb.push_str(&s);
        sb.push('\n');
    };
    line(
        &mut sb,
        format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {total_w} {total_h}\" width=\"{total_w}\" height=\"{total_h}\">"
        ),
    );
    line(&mut sb, "<defs>".into());
    line(&mut sb, "  <style>".into());
    line(&mut sb, "    .area-header { font-family: 'Segoe UI', sans-serif; font-size: 14px; font-weight: 600; fill: #ffffff; }".into());
    line(&mut sb, "    .group-header { font-family: 'Segoe UI', sans-serif; font-size: 12px; font-weight: 600; fill: #323130; }".into());
    line(&mut sb, "    .subarea-title { font-family: 'Segoe UI', sans-serif; font-size: 11px; fill: #323130; }".into());
    line(&mut sb, "    .subarea-detail { font-family: 'Segoe UI', sans-serif; font-size: 9px; fill: #605e5c; }".into());
    line(&mut sb, "  </style>".into());
    line(&mut sb, "</defs>".into());
    line(
        &mut sb,
        format!("<rect width=\"{total_w}\" height=\"{total_h}\" fill=\"{BG}\" rx=\"4\" />"),
    );
    let mut x = CANVAS_PADDING;
    for (area, (ah, aw)) in sm.areas.iter().zip(&measures) {
        let mut y = CANVAS_PADDING;
        line(
            &mut sb,
            format!(
                "<rect x=\"{x}\" y=\"{y}\" width=\"{aw}\" height=\"{ah}\" rx=\"4\" fill=\"none\" stroke=\"{AREA_BORDER}\" stroke-width=\"1\" />"
            ),
        );
        line(
            &mut sb,
            format!(
                "<rect x=\"{x}\" y=\"{y}\" width=\"{aw}\" height=\"{AREA_HEADER_HEIGHT}\" rx=\"4\" fill=\"{AREA_HEADER_BG}\" />"
            ),
        );
        line(
            &mut sb,
            format!(
                "<rect x=\"{x}\" y=\"{}\" width=\"{aw}\" height=\"4\" fill=\"{AREA_HEADER_BG}\" />",
                y + AREA_HEADER_HEIGHT - 4
            ),
        );
        line(
            &mut sb,
            format!(
                "<text x=\"{}\" y=\"{}\" class=\"area-header\">{}</text>",
                x + AREA_PADDING,
                y + AREA_HEADER_HEIGHT / 2 + 5,
                encode(&area.title)
            ),
        );
        y += AREA_HEADER_HEIGHT + AREA_PADDING;
        for g in &area.groups {
            let gx = x + AREA_PADDING;
            let gw = aw - AREA_PADDING * 2;
            let gh = GROUP_HEADER_HEIGHT
                + g.sub_areas.len() as i64 * SUB_AREA_ROW_HEIGHT
                + GROUP_PADDING;
            line(
                &mut sb,
                format!(
                    "<rect x=\"{gx}\" y=\"{y}\" width=\"{gw}\" height=\"{gh}\" rx=\"2\" fill=\"none\" stroke=\"{GROUP_BORDER}\" stroke-width=\"1\" />"
                ),
            );
            line(
                &mut sb,
                format!(
                    "<rect x=\"{gx}\" y=\"{y}\" width=\"{gw}\" height=\"{GROUP_HEADER_HEIGHT}\" rx=\"2\" fill=\"{GROUP_HEADER_BG}\" />"
                ),
            );
            line(
                &mut sb,
                format!(
                    "<rect x=\"{gx}\" y=\"{}\" width=\"{gw}\" height=\"2\" fill=\"{GROUP_HEADER_BG}\" />",
                    y + GROUP_HEADER_HEIGHT - 2
                ),
            );
            line(
                &mut sb,
                format!(
                    "<text x=\"{}\" y=\"{}\" class=\"group-header\">{}</text>",
                    gx + GROUP_PADDING,
                    y + GROUP_HEADER_HEIGHT / 2 + 4,
                    encode(&g.title)
                ),
            );
            y += GROUP_HEADER_HEIGHT;
            for s in &g.sub_areas {
                let title = s.title_or_id();
                let detail = s.target_description();
                line(
                    &mut sb,
                    format!(
                        "<rect x=\"{}\" y=\"{y}\" width=\"{}\" height=\"{SUB_AREA_ROW_HEIGHT}\" fill=\"{BG}\" />",
                        gx + 1,
                        gw - 2
                    ),
                );
                let ix = gx + GROUP_PADDING;
                let ty = y + 14;
                line(
                    &mut sb,
                    format!(
                        "<path d=\"M{ix},{} L{},{ty} L{ix},{}\" fill=\"{SUB_AREA_DETAIL}\" />",
                        ty - 4,
                        ix + 6,
                        ty + 4
                    ),
                );
                let tx = ix + 12;
                let max_w = gw - GROUP_PADDING * 2 - 12;
                line(
                    &mut sb,
                    format!(
                        "<text x=\"{tx}\" y=\"{ty}\" class=\"subarea-title\">{}</text>",
                        encode(&truncate(title, max_w, CHARS_PER_PIXEL_TITLE))
                    ),
                );
                if !detail.is_empty() {
                    line(
                        &mut sb,
                        format!(
                            "<text x=\"{tx}\" y=\"{}\" class=\"subarea-detail\">{}</text>",
                            y + 28,
                            encode(&truncate(&detail, max_w, CHARS_PER_PIXEL_DETAIL))
                        ),
                    );
                }
                y += SUB_AREA_ROW_HEIGHT;
            }
            y += GROUP_PADDING + GROUP_SPACING;
        }
        x += aw + AREA_SPACING;
    }
    line(&mut sb, "</svg>".into());
    Some(sb)
}

/// AppModuleDocumentationGenerator.GenerateOutput for one app (full documentation).
pub fn write(c: &Content) -> Result<()> {
    std::fs::create_dir_all(&c.folder)?;
    if let Some(sm) = &c.m.site_map
        && let Some(svg) = site_map_svg(sm)
    {
        std::fs::write(c.folder.join(c.sitemap_file()), svg)?;
    }
    if c.ctx.config.word() {
        crate::word::mda::write(c)?;
    }
    if c.ctx.config.markdown() {
        write_markdown(c)?;
    }
    if c.ctx.config.html() {
        write_html(c)?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// Markdown
// ---------------------------------------------------------------------------

fn tx(s: impl Into<String>) -> Vec<Inline> {
    vec![Inline::Text(s.into())]
}
fn lk(text: impl Into<String>, href: impl Into<String>) -> Vec<Inline> {
    vec![Inline::Link {
        text: text.into(),
        href: href.into(),
    }]
}

fn overview_rows(m: &AppModule) -> Vec<(&'static str, String)> {
    vec![
        ("Unique Name", m.unique_name.clone()),
        ("Display Name", m.display_name()),
        ("Description", m.description()),
        ("Version", m.introduced_version.clone()),
        (
            "Status",
            if m.is_active() { "Active" } else { "Inactive" }.into(),
        ),
        ("Form Factor", m.form_factor_display_name()),
        ("Client Type", m.client_type_display_name()),
        (HEADER_DOC_GENERATED, timestamp_with_version()),
    ]
}

pub fn write_markdown(c: &Content) -> Result<()> {
    let m = c.m;
    let link_sol = c.can_link_solution();
    let sol_md = c.solution_doc(Fmt::Md);
    let mut d = Doc::new(m.display_name());
    d.h(1, m.display_name());
    if let Some(s) = &c.ctx.solution {
        if c.ctx.config.documentSolution {
            d.p_spans(vec![
                Inline::Text("Solution: ".into()),
                Inline::Link {
                    text: s.unique_name.clone(),
                    href: format!("../{sol_md}"),
                },
            ]);
        } else {
            d.p(format!("Solution: {}", s.unique_name));
        }
    }
    d.table(
        &["Property", "Value"],
        overview_rows(m)
            .into_iter()
            .map(|(k, v)| vec![k.to_string(), v])
            .collect(),
    );
    if m.descriptions.len() > 1 {
        d.h(2, "Descriptions");
        d.table(
            &["Language Code", "Description"],
            m.descriptions
                .iter()
                .map(|(k, v)| vec![k.clone(), v.clone()])
                .collect(),
        );
    }
    // security roles
    if !m.security_role_ids.is_empty() {
        d.h(2, HEADER_SECURITY_ROLES);
        d.p(format!(
            "This app has {} security role(s) assigned.",
            m.security_role_ids.len()
        ));
        let rows = m
            .security_role_ids
            .iter()
            .map(|id| {
                let name = c.role_name(id);
                let cell = if link_sol {
                    lk(
                        name.clone(),
                        format!(
                            "../{sol_md}{}",
                            crossdoc::solution_role_md_anchor(&name, id)
                        ),
                    )
                } else {
                    tx(name)
                };
                vec![cell, tx(id.clone())]
            })
            .collect();
        d.table_cells(&["Role Name", "Role ID"], rows);
    }
    // navigation
    if let Some(sm) = &m.site_map {
        d.h(2, HEADER_NAVIGATION);
        d.table(
            &["Property", "Value"],
            vec![
                vec!["Show Home".into(), bool_str(sm.show_home).into()],
                vec!["Show Pinned".into(), bool_str(sm.show_pinned).into()],
                vec!["Show Recents".into(), bool_str(sm.show_recents).into()],
                vec![
                    "Collapsible Groups".to_string(),
                    bool_str(sm.enable_collapsible_groups).to_string(),
                ],
            ],
        );
        if c.folder.join(c.sitemap_file()).exists() {
            d.p_spans(vec![Inline::Image {
                alt: "Site Map".into(),
                src: c.sitemap_file(),
            }]);
        }
        for area in &sm.areas {
            d.h(3, format!("Area: {}", area.title));
            for g in &area.groups {
                d.h(4, format!("Group: {}", g.title));
                if g.sub_areas.is_empty() {
                    continue;
                }
                let rows = g
                    .sub_areas
                    .iter()
                    .map(|s| {
                        let target = s.target_description();
                        let cell = if link_sol && !s.entity.is_empty() {
                            let display = c.table_display_name(&s.entity);
                            lk(
                                target,
                                format!(
                                    "../{sol_md}{}",
                                    crossdoc::solution_table_md_anchor(&display, &s.entity)
                                ),
                            )
                        } else {
                            tx(target)
                        };
                        vec![tx(s.title_or_id()), cell]
                    })
                    .collect();
                d.table_cells(&["Navigation Item", "Target"], rows);
            }
        }
    }
    // tables
    let mut tables = m.tables();
    if !tables.is_empty() {
        tables.sort_by(|a, b| culture_cmp(&a.schema_name, &b.schema_name));
        d.h(2, HEADER_TABLES);
        d.p(format!("This app includes {} table(s).", tables.len()));
        let rows = tables
            .iter()
            .map(|t| {
                let display = c.table_display_name(&t.schema_name);
                let cell = if link_sol {
                    lk(
                        display.clone(),
                        format!(
                            "../{sol_md}{}",
                            crossdoc::solution_table_md_anchor(&display, &t.schema_name)
                        ),
                    )
                } else {
                    tx(display)
                };
                vec![cell, tx(t.schema_name.clone())]
            })
            .collect();
        d.table_cells(&["Display Name", "Schema Name"], rows);
    }
    // views
    if !m.views().is_empty() {
        let views = c.sorted_views();
        d.h(2, HEADER_VIEWS);
        d.p(format!("This app includes {} view(s).", views.len()));
        let rows = views
            .into_iter()
            .map(|(id, (view, table, qt))| {
                let entity = if link_sol && !table.is_empty() {
                    c.ctx
                        .tables()
                        .iter()
                        .find(|t| t.localized_name().eq_ignore_ascii_case(&table))
                } else {
                    None
                };
                let cell = match entity {
                    Some(t) => lk(
                        table.clone(),
                        format!(
                            "../{sol_md}{}",
                            crossdoc::solution_table_md_anchor(&t.localized_name(), &t.name())
                        ),
                    ),
                    None => tx(table),
                };
                vec![cell, tx(view), tx(qt), tx(id)]
            })
            .collect();
        d.table_cells(&["Table", "View", "Query Type", "ID"], rows);
    }
    // custom pages
    if !m.app_elements.is_empty() {
        d.h(2, HEADER_CUSTOM_PAGES);
        d.p(format!(
            "This app includes {} custom page(s) (embedded canvas apps).",
            m.app_elements.len()
        ));
        let rows = m
            .app_elements
            .iter()
            .map(|p| {
                let display = c.custom_page_display_name(p);
                let app_cell = match c.canvas_app_for_page(p) {
                    Some(name) if c.ctx.config.documentApps => {
                        let index = format!("index-{}.md", get_safe_name(&name)).replace(' ', "-");
                        let href = format!("../AppDoc {}/{index}", get_safe_name(&name))
                            .replace(' ', "%20");
                        vec![Inline::Html(format!("[{name}]({href})"))]
                    }
                    _ => tx(p.canvas_app_name.clone()),
                };
                vec![tx(display), tx(p.unique_name.clone()), app_cell]
            })
            .collect();
        d.table_cells(&["Display Name", "Unique Name", "Canvas App"], rows);
    }
    // app settings
    if !m.app_settings.is_empty() {
        d.h(2, HEADER_APP_SETTINGS);
        d.table(
            &["Setting", "Value", "Customizable"],
            m.app_settings
                .iter()
                .map(|s| {
                    vec![
                        s.setting_name.clone(),
                        s.value.clone(),
                        if s.is_customizable { "Yes" } else { "No" }.to_string(),
                    ]
                })
                .collect(),
        );
    }
    let file = format!("mda-{}.md", c.filename).replace(' ', "-");
    std::fs::write(c.folder.join(file), markdown::render(&d))?;
    Ok(())
}

// ---------------------------------------------------------------------------
// HTML
// ---------------------------------------------------------------------------

fn table_start_n(headers: &[&str]) -> String {
    super::flow::table_start(headers)
}

pub fn write_html(c: &Content) -> Result<()> {
    let m = c.m;
    std::fs::write(c.folder.join("style.css"), DEFAULT_CSS)?;
    let link_sol = c.can_link_solution();
    let sol_html = c.solution_doc(Fmt::Html);
    let nav = {
        let mut items: Vec<(String, String)> = Vec::new();
        if let Some(s) = &c.ctx.solution {
            if c.ctx.config.documentSolution {
                items.push(("Solution".into(), format!("../{sol_html}")));
            } else {
                items.push((s.unique_name.clone(), String::new()));
            }
        }
        for (l, h) in [
            ("Overview", "#overview"),
            ("Security Roles", "#security-roles"),
            ("Navigation", "#navigation"),
            ("Tables", "#tables"),
            ("Views", "#views"),
            ("Custom Pages", "#custom-pages"),
            ("App Settings", "#app-settings"),
        ] {
            items.push((l.into(), h.into()));
        }
        let mut sb = format!(
            "<div class=\"nav-title\">{}</div>\n<ul class=\"nav-list\">\n",
            encode(&m.display_name())
        );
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
    let h_id = |level: u8, text: &str, id: &str| {
        format!(
            "<h{level} id=\"{}\">{}</h{level}>\n",
            encode(id),
            encode(text)
        )
    };
    let h = |level: u8, text: &str| format!("<h{level}>{}</h{level}>\n", encode(text));
    let p = |text: &str| format!("<p>{}</p>\n", encode(text));

    let mut b = h_id(1, &m.display_name(), "overview");
    b.push_str(&table_start_n(&["Property", "Value"]));
    for (k, v) in overview_rows(m) {
        b.push_str(&table_row(&[k, &v]));
    }
    b.push_str(TABLE_END);
    b.push('\n');
    if m.descriptions.len() > 1 {
        b.push_str(&h(2, "Descriptions"));
        b.push_str(&table_start_n(&["Language Code", "Description"]));
        for (k, v) in &m.descriptions {
            b.push_str(&table_row(&[k, v]));
        }
        b.push_str(TABLE_END);
        b.push('\n');
    }
    if !m.security_role_ids.is_empty() {
        b.push_str(&h_id(2, HEADER_SECURITY_ROLES, "security-roles"));
        b.push_str(&p(&format!(
            "This app has {} security role(s) assigned.",
            m.security_role_ids.len()
        )));
        b.push_str(&table_start_n(&["Role Name", "Role ID"]));
        for id in &m.security_role_ids {
            let name = c.role_name(id);
            if link_sol {
                let link = hlink(
                    &name,
                    &format!(
                        "../{sol_html}{}",
                        crossdoc::solution_role_html_anchor(&name)
                    ),
                );
                b.push_str(&table_row_raw(&[&link, &encode(id)]));
            } else {
                b.push_str(&table_row(&[&name, id]));
            }
        }
        b.push_str(TABLE_END);
        b.push('\n');
    }
    if let Some(sm) = &m.site_map {
        b.push_str(&h_id(2, HEADER_NAVIGATION, "navigation"));
        b.push_str(&table_start_n(&["Property", "Value"]));
        b.push_str(&table_row(&["Show Home", bool_str(sm.show_home)]));
        b.push_str(&table_row(&["Show Pinned", bool_str(sm.show_pinned)]));
        b.push_str(&table_row(&["Show Recents", bool_str(sm.show_recents)]));
        b.push_str(&table_row(&[
            "Collapsible Groups",
            bool_str(sm.enable_collapsible_groups),
        ]));
        b.push_str(TABLE_END);
        b.push('\n');
        let svg = c.sitemap_file();
        if c.folder.join(&svg).exists() {
            b.push_str(&format!(
                "<img src=\"{}\" alt=\"Site Map\" class=\"sitemap-diagram\" />\n",
                encode(&svg)
            ));
        }
        for area in &sm.areas {
            b.push_str(&h(3, &format!("Area: {}", area.title)));
            for g in &area.groups {
                b.push_str(&h(4, &format!("Group: {}", g.title)));
                if g.sub_areas.is_empty() {
                    continue;
                }
                b.push_str(&table_start_n(&["Navigation Item", "Target"]));
                for s in &g.sub_areas {
                    let target = s.target_description();
                    if link_sol && !s.entity.is_empty() {
                        let link = hlink(
                            &target,
                            &format!(
                                "../{sol_html}{}",
                                crossdoc::solution_table_html_anchor(&s.entity)
                            ),
                        );
                        b.push_str(&table_row_raw(&[&encode(s.title_or_id()), &link]));
                    } else {
                        b.push_str(&table_row(&[s.title_or_id(), &target]));
                    }
                }
                b.push_str(TABLE_END);
                b.push('\n');
            }
        }
    }
    let mut tables = m.tables();
    if !tables.is_empty() {
        tables.sort_by(|a, b| culture_cmp(&a.schema_name, &b.schema_name));
        b.push_str(&h_id(2, HEADER_TABLES, "tables"));
        b.push_str(&p(&format!("This app includes {} table(s).", tables.len())));
        b.push_str(&table_start_n(&["Display Name", "Schema Name"]));
        for t in tables {
            let display = c.table_display_name(&t.schema_name);
            if link_sol {
                let link = hlink(
                    &display,
                    &format!(
                        "../{sol_html}{}",
                        crossdoc::solution_table_html_anchor(&t.schema_name)
                    ),
                );
                b.push_str(&table_row_raw(&[&link, &encode(&t.schema_name)]));
            } else {
                b.push_str(&table_row(&[&display, &t.schema_name]));
            }
        }
        b.push_str(TABLE_END);
        b.push('\n');
    }
    if !m.views().is_empty() {
        let views = c.sorted_views();
        b.push_str(&h_id(2, HEADER_VIEWS, "views"));
        b.push_str(&p(&format!("This app includes {} view(s).", views.len())));
        b.push_str(&table_start_n(&["Table", "View", "Query Type", "ID"]));
        for (id, (view, table, qt)) in views {
            let entity = if link_sol && !table.is_empty() {
                c.ctx.tables().iter().find(|t| {
                    let n = if t.localized_name().is_empty() {
                        t.name()
                    } else {
                        t.localized_name()
                    };
                    n.eq_ignore_ascii_case(&table)
                })
            } else {
                None
            };
            match entity {
                Some(t) => {
                    let link = hlink(
                        &table,
                        &format!(
                            "../{sol_html}{}",
                            crossdoc::solution_table_html_anchor(&t.name())
                        ),
                    );
                    b.push_str(&table_row_raw(&[
                        &link,
                        &encode(&view),
                        &encode(&qt),
                        &encode(&id),
                    ]));
                }
                None => b.push_str(&table_row(&[&table, &view, &qt, &id])),
            }
        }
        b.push_str(TABLE_END);
        b.push('\n');
    }
    if !m.app_elements.is_empty() {
        b.push_str(&h_id(2, HEADER_CUSTOM_PAGES, "custom-pages"));
        b.push_str(&p(&format!(
            "This app includes {} custom page(s) (embedded canvas apps).",
            m.app_elements.len()
        )));
        b.push_str(&table_start_n(&[
            "Display Name",
            "Unique Name",
            "Canvas App",
        ]));
        for page in &m.app_elements {
            let display = c.custom_page_display_name(page);
            let app = c.canvas_app_for_page(page);
            let cell = match &app {
                Some(name) if c.ctx.config.documentApps => {
                    hlink(name, &format!("../{}", crossdoc::app_doc(name, Fmt::Html)))
                }
                Some(name) => encode(name),
                None => encode(&page.canvas_app_name),
            };
            b.push_str(&table_row_raw(&[
                &encode(&display),
                &encode(&page.unique_name),
                &cell,
            ]));
        }
        b.push_str(TABLE_END);
        b.push('\n');
    }
    if !m.app_settings.is_empty() {
        b.push_str(&h_id(2, HEADER_APP_SETTINGS, "app-settings"));
        b.push_str(&table_start_n(&["Setting", "Value", "Customizable"]));
        for s in &m.app_settings {
            b.push_str(&table_row(&[
                &s.setting_name,
                &s.value,
                if s.is_customizable { "Yes" } else { "No" },
            ]));
        }
        b.push_str(TABLE_END);
        b.push('\n');
    }
    let file = format!("mda-{}.html", c.filename).replace(' ', "-");
    std::fs::write(
        c.folder.join(file),
        wrap_page(
            &format!("Model-Driven App - {}", m.display_name()),
            &b,
            &nav,
            "style.css",
        ),
    )?;
    Ok(())
}
