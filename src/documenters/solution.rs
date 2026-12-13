//! Port of SolutionMarkdownBuilder.cs and SolutionHtmlBuilder.cs: the
//! solution page (`solution-<name>.md` / `.html`).
//!
//! Both builders of PowerDocu have the same content with small differences
//! (anchors, navigation, some sort orders and labels). One function writes
//! both formats here, and `if html` marks each difference.

use std::collections::HashMap;
use std::path::Path;

use anyhow::Result;

use crate::common::charset::{get_safe_name, sanitize_anchor_id};
use crate::common::crossdoc::{self, Fmt};
use crate::common::release::timestamp_with_version;
use crate::context::Context;
use crate::doc::html::{encode, navigation_list, wrap_page};
use crate::doc::markdown;
use crate::doc::{bool_str, enabled, yes_no};
use crate::entities::customizations::AccessLevel;
use crate::entities::solution::SolutionComponent;
use crate::entities::table::culture_cmp;

use super::form_svg;
use super::writer::{C, Row, W, row, t, trow};

pub struct Options {
    pub document_default_columns: bool,
    /// Leave out publisher e-mail and postal addresses (not in PowerDocu).
    pub hide_publisher_contact: bool,
}

/// GetComponentSectionHeading (Markdown) / GetComponentSectionLabel (HTML).
fn section_label(kind: &str, html: bool) -> String {
    match kind {
        "EnvironmentVariable" => "Environment Variables",
        "Role" => "Security Roles",
        "Entity" => "Tables",
        "AI Project" => "AI Models",
        "Option Set" => "Option Sets",
        "Agent" => "Agents",
        "Dataflow" => "Dataflows",
        "Web Resource" => "Web Resources",
        "AppAction" => "Command Bar Buttons",
        "SettingDefinition" => "Setting Definitions",
        "FormulaDefinition" => {
            if html {
                "Formula Definitions"
            } else {
                "Formulas"
            }
        }
        o => o,
    }
    .to_string()
}

fn section_anchor(kind: &str) -> String {
    match kind {
        "EnvironmentVariable" => "environment-variables".into(),
        "Role" => "security-roles".into(),
        "Entity" => "tables".into(),
        "AI Project" => "ai-models".into(),
        "Option Set" => "option-sets".into(),
        "Agent" => "agents".into(),
        "Dataflow" => "dataflows".into(),
        "Web Resource" => "web-resources".into(),
        "AppAction" => "app-actions".into(),
        "SettingDefinition" => "setting-definitions".into(),
        "FormulaDefinition" => "formula-definitions".into(),
        o => sanitize_anchor_id(o),
    }
}

fn ci_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    a.to_uppercase().cmp(&b.to_uppercase())
}

pub fn file_name(ctx: &Context, html: bool) -> String {
    let s = ctx.solution.as_ref().unwrap();
    let safe = get_safe_name(&s.unique_name);
    if html {
        format!("solution-{safe}.html").replace(' ', "-")
    } else {
        format!("solution {safe}.md").replace(' ', "-")
    }
}

/// Write the solution page in one format into `folder`.
pub fn write(ctx: &Context, folder: &Path, html: bool, opts: &Options) -> Result<()> {
    std::fs::create_dir_all(folder)?;
    let solution = ctx.solution.as_ref().unwrap();
    let mut w = W::new(html);

    overview(ctx, &mut w, opts);
    components(ctx, &mut w, folder, opts)?;

    let fname = file_name(ctx, html);
    if html {
        std::fs::write(folder.join("style.css"), crate::doc::html::DEFAULT_CSS)?;
        let nav = format!(
            "<div class=\"nav-title\">{}</div>\n{}",
            encode(&solution.unique_name),
            navigation_list(&navigation(ctx, &fname))
        );
        let page = wrap_page(
            &format!("Solution - {}", solution.unique_name),
            &w.body,
            &nav,
            "style.css",
        );
        std::fs::write(folder.join(&fname), page)?;
    } else {
        std::fs::write(folder.join(&fname), markdown::render(&w.md))?;
        order_file(ctx, folder)?;
    }
    if !w.icons.is_empty() {
        let res = folder.join("Resources");
        std::fs::create_dir_all(&res)?;
        for icon in &w.icons {
            let path = res.join(format!("security-role-access-level-{icon}"));
            if !path.exists() {
                std::fs::write(path, crate::assets::access_level_icon(icon))?;
            }
        }
    }
    Ok(())
}

fn overview(ctx: &Context, w: &mut W, opts: &Options) {
    let s = ctx.solution.as_ref().unwrap();
    w.h(1, &s.unique_name, "");
    w.table(
        &["Property", "Details"],
        vec![
            trow(vec![
                "Status",
                if s.is_managed { "Managed" } else { "Unmanaged" },
            ]),
            trow(vec!["Version".to_string(), s.version.clone()]),
            trow(vec![
                "Documentation generated at".to_string(),
                timestamp_with_version(),
            ]),
        ],
    );

    // Publisher
    let p = &s.publisher;
    w.h(2, "Publisher Details", "publisher-details");
    let email = if opts.hide_publisher_contact {
        String::new()
    } else {
        p.email_address.clone()
    };
    w.table(
        &["Publisher", "Details"],
        vec![
            trow(vec!["Name".to_string(), p.unique_name.clone()]),
            trow(vec!["Email".to_string(), email]),
            trow(vec![
                "CustomizationPrefix".to_string(),
                p.customization_prefix.clone(),
            ]),
            trow(vec![
                "CustomizationOptionValuePrefix".to_string(),
                p.customization_option_value_prefix.clone(),
            ]),
            trow(vec![
                "SupportingWebsiteUrl".to_string(),
                p.supporting_website_url.clone(),
            ]),
        ],
    );
    if !p.descriptions.is_empty() {
        w.p("Descriptions:");
        let rows = p
            .descriptions
            .iter()
            .map(|(k, v)| trow(vec![k.clone(), v.clone()]))
            .collect();
        w.table(&["Language Code", "Description"], rows);
    }
    if !p.localized_names.is_empty() {
        w.p("Localized Names:");
        let rows = p
            .localized_names
            .iter()
            .map(|(k, v)| trow(vec![k.clone(), v.clone()]))
            .collect();
        w.table(&["Language Code", "Description"], rows);
    }
    if !p.addresses.is_empty() && !opts.hide_publisher_contact {
        w.p("Addresses:");
        for a in &p.addresses {
            let rows = a
                .iter()
                .filter(|(_, v)| !v.is_empty())
                .map(|(k, v)| trow(vec![k.to_string(), v.clone()]))
                .collect();
            w.table(&["Property", "Value"], rows);
        }
    }

    // Statistics
    w.h(2, "Statistics", "statistics");
    let mut entries: Vec<(String, usize, C)> = Vec::new();
    let html = w.html;
    let mut add = |kind: &str, count: usize| {
        let label = section_label(kind, html);
        let href = if html {
            format!("#{}", section_anchor(kind))
        } else {
            format!("#{}", label.to_lowercase().replace(' ', "-"))
        };
        // Markdown shows the component type name itself, HTML the section label.
        let shown = if html || is_extra_section(kind) {
            label.clone()
        } else {
            kind.to_string()
        };
        let name = shown.clone();
        entries.push((name, count, C::Link(shown, href)));
    };
    if !s.environment_variables.is_empty() {
        add("EnvironmentVariable", s.environment_variables.len());
    }
    if !ctx.agents.is_empty() {
        add("Agent", ctx.agents.len());
    }
    if !ctx.dataflows.is_empty() {
        add("Dataflow", ctx.dataflows.len());
    }
    if !s.app_actions.is_empty() {
        add("AppAction", s.app_actions.len());
    }
    if !s.setting_definitions.is_empty() {
        add("SettingDefinition", s.setting_definitions.len());
    }
    if !s.formula_definitions.is_empty() {
        add("FormulaDefinition", s.formula_definitions.len());
    }
    for kind in s.component_types() {
        let count = s.components.iter().filter(|c| c.kind == kind).count();
        add(&kind, count);
    }
    entries.sort_by(|a, b| ci_cmp(&a.0, &b.0));
    let rows: Vec<Row> = entries
        .into_iter()
        .map(|(_, n, link)| row(vec![link, t(n.to_string())]))
        .collect();
    if w.html || !rows.is_empty() {
        w.table(&["Component Type", "Number of Components"], rows);
    }
}

/// Sections that are not solution component types in solution.xml.
fn is_extra_section(kind: &str) -> bool {
    matches!(
        kind,
        "EnvironmentVariable"
            | "Agent"
            | "Dataflow"
            | "AppAction"
            | "SettingDefinition"
            | "FormulaDefinition"
    )
}

fn sections(ctx: &Context, html: bool) -> Vec<(String, String)> {
    let s = ctx.solution.as_ref().unwrap();
    let mut v: Vec<(String, String)> = Vec::new();
    let mut push = |k: &str| v.push((section_label(k, html), k.to_string()));
    if !s.environment_variables.is_empty() {
        push("EnvironmentVariable");
    }
    if !ctx.agents.is_empty() {
        push("Agent");
    }
    if !ctx.dataflows.is_empty() {
        push("Dataflow");
    }
    if !s.app_actions.is_empty() {
        push("AppAction");
    }
    if !s.setting_definitions.is_empty() {
        push("SettingDefinition");
    }
    if !s.formula_definitions.is_empty() {
        push("FormulaDefinition");
    }
    for k in s.component_types() {
        push(&k);
    }
    v.sort_by(|a, b| ci_cmp(&a.0, &b.0));
    v
}

fn components(ctx: &Context, w: &mut W, folder: &Path, opts: &Options) -> Result<()> {
    let s = ctx.solution.as_ref().unwrap();
    w.h(2, "Solution Components", "solution-components");
    w.p("This solution contains the following components");

    for (_, kind) in sections(ctx, w.html) {
        match kind.as_str() {
            "EnvironmentVariable" => environment_variables(ctx, w),
            "Role" => security_roles(ctx, w),
            "Entity" => entities(ctx, w, folder, opts)?,
            "Option Set" => option_sets(ctx, w),
            "Workflow" => workflows(ctx, w),
            "AI Project" => ai_models(ctx, w),
            "Agent" => agents(ctx, w),
            "Dataflow" => dataflows(ctx, w),
            "Web Resource" => web_resources(ctx, w),
            "AppAction" => app_actions(ctx, w),
            "SettingDefinition" => setting_definitions(ctx, w),
            "FormulaDefinition" => formula_definitions(ctx, w),
            _ => {
                w.h(3, &kind, &sanitize_anchor_id(&kind));
                let mut comps: Vec<(&SolutionComponent, String)> = s
                    .components
                    .iter()
                    .filter(|c| c.kind == kind)
                    .map(|c| (c, ctx.display_name_for_component(c)))
                    .collect();
                comps.sort_by(|a, b| ci_cmp(&a.1, &b.1));
                let rows: Vec<Row> = comps
                    .into_iter()
                    .map(|(c, name)| Row {
                        id: Some(sanitize_anchor_id(&format!("comp-{name}"))),
                        cells: vec![cross_doc_link(ctx, c, &name, w.fmt())],
                    })
                    .collect();
                if !rows.is_empty() {
                    w.table(&[kind.as_str()], rows);
                }
            }
        }
    }

    if !ctx.business_process_flows.is_empty() {
        w.h(2, "Business Process Flows", "business-process-flows");
        w.p(&format!(
            "This solution contains {} Business Process Flow(s).",
            ctx.business_process_flows.len()
        ));
        let mut bpfs: Vec<_> = ctx.business_process_flows.iter().collect();
        bpfs.sort_by(|a, b| ci_cmp(&a.display_name(), &b.display_name()));
        let rows = bpfs
            .into_iter()
            .map(|b| {
                trow(vec![
                    b.display_name(),
                    ctx.table_display_name(b.primary_entity.as_deref().unwrap_or("")),
                    b.stages.len().to_string(),
                    b.state_label().to_string(),
                ])
            })
            .collect();
        w.table(&["Name", "Primary Entity", "Stages", "State"], rows);
    }

    if folder.join("solution-components.svg").exists() {
        w.h(
            2,
            "Solution Component Relationships",
            "component-relationships",
        );
        w.p_cells(vec![C::Img(
            "Solution Component Relationships".into(),
            "solution-components.svg".into(),
        )]);
    }

    w.h(2, "Solution Component Dependencies", "dependencies");
    let mut deps: Vec<String> = s
        .dependencies
        .iter()
        .map(|d| d.required.reqdep_solution.clone())
        .collect();
    deps.sort_by(|a, b| culture_cmp(a, b));
    deps.dedup();
    if deps.is_empty() {
        w.p("This solution has no dependencies.");
        return Ok(());
    }
    w.p("This solution has the following dependencies: ");
    for sol in deps {
        w.h(
            3,
            &format!("Solution: {sol}"),
            &format!("dep-{}", sanitize_anchor_id(&sol)),
        );
        for d in s
            .dependencies
            .iter()
            .filter(|d| d.required.reqdep_solution == sol)
        {
            let (r, b) = (&d.required, &d.dependent);
            let pairs = [
                (
                    "Display Name",
                    &r.reqdep_display_name,
                    &b.reqdep_display_name,
                ),
                ("Type", &r.kind, &b.kind),
                ("Schema Name", &r.schema_name, &b.schema_name),
                ("Solution", &r.reqdep_solution, &b.reqdep_solution),
                ("ID", &r.id, &b.id),
                (
                    "ID Schema Name",
                    &r.reqdep_id_schema_name,
                    &b.reqdep_id_schema_name,
                ),
                (
                    "Parent Display Name",
                    &r.reqdep_parent_display_name,
                    &b.reqdep_parent_display_name,
                ),
                (
                    "Parent Schema Name",
                    &r.reqdep_parent_schema_name,
                    &b.reqdep_parent_schema_name,
                ),
            ];
            let rows: Vec<Row> = pairs
                .iter()
                .filter(|(_, a, b)| !a.is_empty() || !b.is_empty())
                .map(|(k, a, b)| trow(vec![k.to_string(), a.to_string(), b.to_string()]))
                .collect();
            if w.html || !rows.is_empty() {
                w.table(&["Property", "Required Component", "Required By"], rows);
            }
        }
    }
    Ok(())
}

fn cross_doc_link(ctx: &Context, c: &SolutionComponent, name: &str, fmt: Fmt) -> C {
    let cfg = &ctx.config;
    let path = match c.kind.as_str() {
        "Workflow" if cfg.documentFlows => ctx
            .flow_by_id(&c.id)
            .map(|f| crossdoc::flow_doc(&f.name, fmt)),
        "Canvas App" if cfg.documentApps => {
            let app_name = ctx.app_name_by_schema_name(&c.schema_name);
            ctx.app_by_name(&app_name)
                .map(|a| crossdoc::app_doc(a, fmt))
        }
        "Model-Driven App" if cfg.documentModelDrivenApps => ctx
            .app_modules
            .iter()
            .find(|m| m.unique_name.eq_ignore_ascii_case(&c.schema_name))
            .map(|m| crossdoc::mda_doc(&m.display_name(), fmt)),
        _ => None,
    };
    match path {
        Some(p) => C::Link(name.to_string(), p),
        None => t(name),
    }
}

fn environment_variables(ctx: &Context, w: &mut W) {
    let s = ctx.solution.as_ref().unwrap();
    w.h(3, "Environment Variables", "environment-variables");
    let mut vars: Vec<_> = s.environment_variables.iter().collect();
    vars.sort_by(|a, b| culture_cmp(&a.display_name, &b.display_name));
    for v in vars {
        w.h(
            4,
            &v.display_name,
            &sanitize_anchor_id(&format!("envvar-{}", v.name)),
        );
        let mut rows = vec![
            trow(vec!["Internal Name".to_string(), v.name.clone()]),
            trow(vec!["Type".to_string(), v.type_display_name()]),
            trow(vec![
                "Default Value".to_string(),
                v.default_value.clone().unwrap_or_default(),
            ]),
            trow(vec![
                "Description".to_string(),
                v.description_default.clone().unwrap_or_default(),
            ]),
        ];
        let req = trow(vec!["Is Required", yes_no(v.is_required)]);
        let cust = trow(vec!["Is Customizable", yes_no(v.is_customizable)]);
        let intro = trow(vec![
            "IntroducedVersion".to_string(),
            v.introduced_version.clone(),
        ]);
        if w.html {
            rows.extend([intro, req, cust]);
        } else {
            rows.extend([req, cust, intro]);
        }
        w.table(&["Property", "Value"], rows);
        if !v.localized_names.is_empty() || !v.descriptions.is_empty() {
            let mut langs: Vec<String> = v
                .localized_names
                .iter()
                .chain(v.descriptions.iter())
                .map(|(k, _)| k.clone())
                .collect();
            langs.sort_by(|a, b| culture_cmp(a, b));
            langs.dedup();
            let get = |m: &[(String, String)], k: &str| {
                m.iter()
                    .find(|(x, _)| x == k)
                    .map(|(_, v)| v.clone())
                    .unwrap_or_default()
            };
            let rows = langs
                .iter()
                .map(|l| {
                    trow(vec![
                        l.clone(),
                        get(&v.localized_names, l),
                        get(&v.descriptions, l),
                    ])
                })
                .collect();
            w.table(&["Language Code", "Name", "Description"], rows);
        }
    }
}

fn security_roles(ctx: &Context, w: &mut W) {
    w.h(3, "Security Roles", "security-roles");
    let mut roles = ctx.solution.as_ref().unwrap().customizations().roles();
    roles.sort_by(|a, b| culture_cmp(&a.name, &b.name));
    for role in roles {
        w.h(
            4,
            &format!("{} ({})", role.name, role.id),
            &sanitize_anchor_id(&format!("role-{}", role.name)),
        );
        let mut tables = role.tables.clone();
        tables.sort_by(|a, b| culture_cmp(&a.name, &b.name));
        let mut rows = Vec::new();
        for ta in &tables {
            let mut cells = vec![t(ta.name.clone())];
            for l in [
                ta.create,
                ta.read,
                ta.write,
                ta.delete,
                ta.append,
                ta.append_to,
                ta.assign,
                ta.share,
            ] {
                cells.push(w.access_icon(l));
            }
            rows.push(row(cells));
        }
        w.table(
            &[
                "Table",
                "Create",
                "Read",
                "Write",
                "Delete",
                "Append",
                "Append To",
                "Assign",
                "Share",
            ],
            rows,
        );
        if !role.miscellaneous_privileges.is_empty() {
            w.p("Miscellaneous Privileges associated with this role:");
            let mut rows = Vec::new();
            for (name, level) in &role.miscellaneous_privileges {
                let icon = w.access_icon(AccessLevel::parse(level));
                rows.push(row(vec![t(name.clone()), icon]));
            }
            w.table(&["Miscellaneous Privilege", "Level"], rows);
        }
    }
}

fn entities(ctx: &Context, w: &mut W, folder: &Path, opts: &Options) -> Result<()> {
    let cust = ctx.solution.as_ref().unwrap().customizations();
    w.h(3, "Tables", "tables");
    for te in cust.entities() {
        w.h(
            4,
            &format!("{} ({})", te.localized_name(), te.name()),
            &sanitize_anchor_id(&format!("table-{}", te.name())),
        );
        w.table(
            &["Property", "Value"],
            vec![
                trow(vec!["Primary Column".to_string(), te.primary_column()]),
                trow(vec!["Description".to_string(), te.description()]),
                trow(vec!["Entity Set Name".to_string(), te.entity_set_name()]),
                trow(vec!["Record Ownership".to_string(), te.ownership_type()]),
                trow(vec!["Auditing", enabled(te.is_audit_enabled())]),
                trow(vec!["Customizable", yes_no(te.is_customizable())]),
                trow(vec![
                    "Change Tracking",
                    enabled(te.is_change_tracking_enabled()),
                ]),
                trow(vec!["Is Activity", yes_no(te.is_activity())]),
                trow(vec!["Quick Create", enabled(te.is_quick_create_enabled())]),
                trow(vec!["Connections", enabled(te.is_connections_enabled())]),
                trow(vec![
                    "Duplicate Detection",
                    enabled(te.is_duplicate_check_supported()),
                ]),
                trow(vec!["Mobile Visible", yes_no(te.is_visible_in_mobile())]),
                trow(vec![
                    "Introduced Version".to_string(),
                    te.introduced_version(),
                ]),
            ],
        );

        let columns: Vec<_> = te
            .columns()
            .iter()
            .filter(|c| opts.document_default_columns || !c.is_default_column())
            .collect();
        if !columns.is_empty() {
            w.h(5, "Columns", "");
            let primary = |c: &crate::entities::table::ColumnEntity| {
                if c.display_mask().contains("PrimaryName") {
                    " (Primary name column)"
                } else {
                    ""
                }
            };
            let rows = columns
                .iter()
                .map(|c| {
                    trow(vec![
                        format!("{}{}", c.display_name(), primary(c)),
                        c.logical_name(),
                        c.name(),
                        c.data_type(),
                    ])
                })
                .collect();
            w.table(&["Display Name", "Logical Name", "Name", "Data type"], rows);
            for c in &columns {
                let heading = if c.display_name().is_empty() {
                    c.logical_name()
                } else {
                    format!("{} ({})", c.display_name(), c.logical_name())
                };
                w.h(6, &format!("{heading}{}", primary(c)), "");
                w.table(
                    &["Property", "Value"],
                    vec![
                        trow(vec!["Display Name".to_string(), c.display_name()]),
                        trow(vec!["Logical Name".to_string(), c.logical_name()]),
                        trow(vec!["Physical Name".to_string(), c.name()]),
                        trow(vec!["Data Type".to_string(), c.data_type()]),
                        trow(vec!["Custom Field", yes_no(c.is_custom_field())]),
                        trow(vec!["Auditing", enabled(c.is_audit_enabled())]),
                        trow(vec!["Customizable", bool_str(c.is_customizable())]),
                        trow(vec!["Required", bool_str(c.is_required())]),
                        trow(vec!["Searchable", bool_str(c.is_searchable())]),
                        trow(vec!["Secured", yes_no(c.is_secured())]),
                        trow(vec!["Filterable", yes_no(c.is_filterable())]),
                    ],
                );
            }
        }

        let names: HashMap<String, String> = te.column_display_names();
        let forms = te.forms();
        if !forms.is_empty() {
            w.h(5, "Forms", "");
            let rows = forms
                .iter()
                .map(|f| {
                    trow(vec![
                        f.form_name(),
                        f.form_type_display_name(),
                        yes_no(f.is_default()).into(),
                        if f.is_active() { "Active" } else { "Inactive" }.into(),
                        yes_no(f.is_customizable()).into(),
                    ])
                })
                .collect();
            w.table(&["Name", "Type", "Default", "State", "Customizable"], rows);
            let svgs = form_svg::generate_form_svgs(te, folder, &names)?;
            for f in &forms {
                if f.tabs().is_empty() {
                    continue;
                }
                let type_label = f.form_type_display_name();
                w.h(6, &format!("Form ({type_label}): {}", f.form_name()), "");
                if let Some(svg) = svgs.get(&format!("{}|{type_label}", f.form_name())) {
                    let alt = format!("Form layout: {}", f.form_name());
                    if w.html {
                        w.raw_html("<div class=\"form-svg-mockup\" style=\"margin: 12px 0; overflow-x: auto;\">");
                        w.raw_html(&format!(
                            "<img src=\"{}\" alt=\"{}\" style=\"max-width: 100%;\" />",
                            encode(svg),
                            encode(&alt)
                        ));
                        w.raw_html("</div>");
                    } else {
                        w.p_cells(vec![C::Img(alt, svg.clone())]);
                    }
                }
            }
        }

        let views = te.views();
        if !views.is_empty() {
            w.h(5, "Views", "");
            let rows = views
                .iter()
                .map(|v| {
                    trow(vec![
                        v.view_name(),
                        v.query_type_display_name(),
                        yes_no(v.is_default()).into(),
                        yes_no(v.is_customizable()).into(),
                    ])
                })
                .collect();
            w.table(&["Name", "Type", "Default", "Customizable"], rows);
            for v in &views {
                let cols = v.columns();
                if cols.is_empty() {
                    continue;
                }
                w.h(6, &format!("View: {}", v.view_name()), "");
                let rows = cols
                    .iter()
                    .map(|vc| {
                        let display = match names.get(&vc.name.to_lowercase()) {
                            Some(dn) if !dn.is_empty() => format!("{dn} ({})", vc.name),
                            _ => vc.name.clone(),
                        };
                        trow(vec![vc.order.to_string(), display, vc.width.clone()])
                    })
                    .collect();
                w.table(&["#", "Column", "Width"], rows);
                let sorts = v.sort_orders();
                let filter_text = v
                    .filter()
                    .map(|f| f.to_display_string(&names))
                    .unwrap_or_default();
                if !sorts.is_empty() || !filter_text.is_empty() {
                    let mut rows = Vec::new();
                    if !sorts.is_empty() {
                        let text: Vec<String> =
                            sorts.iter().map(|s| s.to_display_string(&names)).collect();
                        rows.push(trow(vec!["Sort by".to_string(), text.join(", ")]));
                    }
                    if !filter_text.is_empty() {
                        rows.push(trow(vec!["Filter".to_string(), filter_text]));
                    }
                    w.table(&["View Controls", "Details"], rows);
                }
            }
        }
    }

    let ribbons = cust.ribbon_customizations();
    if !ribbons.is_empty() {
        w.h(4, "Ribbon Customizations", "");
        let rows = ribbons
            .iter()
            .map(|r| {
                trow(vec![
                    r.entity_name.clone().unwrap_or_default(),
                    r.hidden_actions.len().to_string(),
                    r.command_definition_count.to_string(),
                    r.display_rule_count.to_string(),
                    r.enable_rule_count.to_string(),
                ])
            })
            .collect();
        w.table(
            &[
                "Table",
                "Hidden Actions",
                "Command Definitions",
                "Display Rules",
                "Enable Rules",
            ],
            rows,
        );
    }
    w.h(4, "Table Relationships", "");
    w.p_cells(vec![C::Img(
        "Dataverse Table Relationships".into(),
        "dataverse.svg".into(),
    )]);
    Ok(())
}

fn option_sets(ctx: &Context, w: &mut W) {
    w.h(3, "Option Sets", "option-sets");
    for os in ctx
        .solution
        .as_ref()
        .unwrap()
        .customizations()
        .option_sets()
    {
        w.h(
            4,
            &format!("{} ({})", os.display_name(), os.name),
            &sanitize_anchor_id(&format!("optionset-{}", os.name)),
        );
        let mut rows = vec![
            trow(vec![
                "Type".to_string(),
                os.option_set_type.clone().unwrap_or_default(),
            ]),
            trow(vec!["Is Global", yes_no(os.is_global)]),
            trow(vec!["Is Customizable", yes_no(os.is_customizable)]),
        ];
        if let Some(d) = os.description.as_ref().filter(|d| !d.is_empty()) {
            rows.push(trow(vec!["Description".to_string(), d.clone()]));
        }
        w.table(&["Property", "Value"], rows);
        if !os.options.is_empty() {
            w.p("Options:");
            let rows = os
                .options
                .iter()
                .map(|o| {
                    trow(vec![
                        o.value.clone().unwrap_or_default(),
                        o.label.clone().unwrap_or_default(),
                    ])
                })
                .collect();
            w.table(&["Value", "Label"], rows);
        }
    }
}

fn workflows(ctx: &Context, w: &mut W) {
    let s = ctx.solution.as_ref().unwrap();
    w.h(3, "Workflow", &sanitize_anchor_id("Workflow"));
    let mut comps: Vec<_> = s
        .components
        .iter()
        .filter(|c| c.kind == "Workflow")
        .map(|c| (c, ctx.workflow_display_parts(c)))
        .collect();
    if comps.is_empty() {
        return;
    }
    comps.sort_by(|a, b| ci_cmp(&a.1.0, &b.1.0));
    let fmt = w.fmt();
    let rows = comps
        .into_iter()
        .map(|(c, (name, trigger, kind))| Row {
            id: Some(sanitize_anchor_id(&format!("comp-{name}"))),
            cells: vec![cross_doc_link(ctx, c, &name, fmt), t(trigger), t(kind)],
        })
        .collect();
    w.table(&["Name", "Trigger Type", "Flow Type"], rows);
}

pub fn ai_model_names(ctx: &Context) -> Vec<String> {
    use crate::common::xml::NodeExt;
    let mut v: Vec<String> = ctx
        .solution
        .as_ref()
        .unwrap()
        .customizations()
        .ai_model_nodes()
        .iter()
        .map(|n| n.text_or_empty("msdyn_name"))
        .collect();
    v.sort_by(|a, b| culture_cmp(a, b));
    v
}

fn ai_models(ctx: &Context, w: &mut W) {
    w.h(3, "AI Models", "ai-models");
    let names = ai_model_names(ctx);
    if names.is_empty() {
        return;
    }
    let fmt = w.fmt();
    let rows = names
        .iter()
        .map(|n| Row {
            id: Some(sanitize_anchor_id(&format!("aimodel-{n}"))),
            cells: vec![C::Link(n.clone(), crossdoc::ai_model_doc(n, fmt))],
        })
        .collect();
    w.table(&["AI Model"], rows);
}

fn agents(ctx: &Context, w: &mut W) {
    w.h(3, "Agents", "agents");
    let mut agents: Vec<_> = ctx.agents.iter().map(|a| a.name.clone()).collect();
    agents.sort_by(|a, b| culture_cmp(a, b));
    let fmt = w.fmt();
    let rows = agents
        .iter()
        .map(|n| Row {
            id: Some(sanitize_anchor_id(&format!("agent-{n}"))),
            cells: vec![if ctx.config.documentAgents {
                C::Link(n.clone(), crossdoc::agent_doc(n, fmt))
            } else {
                t(n.clone())
            }],
        })
        .collect();
    w.table(&["Agent"], rows);
}

fn dataflows(ctx: &Context, w: &mut W) {
    w.h(3, "Dataflows", "dataflows");
    let mut dfs: Vec<_> = ctx.dataflows.iter().collect();
    dfs.sort_by(|a, b| culture_cmp(&a.display_name(), &b.display_name()));
    let fmt = w.fmt();
    let rows = dfs
        .iter()
        .map(|d| {
            let n = d.display_name();
            Row {
                id: Some(sanitize_anchor_id(&format!("dataflow-{n}"))),
                cells: vec![
                    if ctx.config.documentDataflows {
                        C::Link(n.clone(), crossdoc::dataflow_doc(&n, fmt))
                    } else {
                        t(n.clone())
                    },
                    t(d.queries.len().to_string()),
                    t(d.state_label()),
                ],
            }
        })
        .collect();
    w.table(&["Dataflow", "Queries", "State"], rows);
}

fn web_resources(ctx: &Context, w: &mut W) {
    let s = ctx.solution.as_ref().unwrap();
    w.h(3, "Web Resources", "web-resources");
    let wrs = s.customizations().web_resources();
    if wrs.is_empty() {
        return;
    }
    let fmt = w.fmt();
    let page = crossdoc::web_resource_doc(&s.unique_name, fmt);
    w.p_cells(vec![
        t("See the "),
        C::Link("dedicated Web Resources page".into(), page.clone()),
        t(" for full details, image previews, and source code."),
    ]);
    let rows = wrs
        .iter()
        .map(|wr| {
            let name = wr.name.clone().unwrap_or_default();
            let display = wr
                .display_name
                .clone()
                .filter(|d| !d.is_empty())
                .unwrap_or_else(|| name.clone());
            let first = if w.html && wr.is_text_type() {
                C::Link(display, crossdoc::web_resource_detail(&name, fmt))
            } else if w.html && wr.is_image_type() {
                C::Link(
                    display,
                    format!("{page}#{}", sanitize_anchor_id(&format!("wr-{name}"))),
                )
            } else {
                t(display)
            };
            row(vec![
                first,
                t(name),
                t(wr.type_display_name()),
                t(wr.introduced_version.clone().unwrap_or_default()),
            ])
        })
        .collect();
    w.table(
        &["Display Name", "Name", "Type", "Introduced Version"],
        rows,
    );
}

fn app_actions(ctx: &Context, w: &mut W) {
    let s = ctx.solution.as_ref().unwrap();
    w.h(3, "Command Bar Buttons", "app-actions");
    let html = w.html;
    let label = |a: &crate::entities::solution::AppAction| {
        a.button_label
            .clone()
            .or_else(|| {
                if html {
                    a.unique_name.clone()
                } else {
                    a.name.clone()
                }
            })
            .unwrap_or_default()
    };
    let mut actions: Vec<_> = s.app_actions.iter().collect();
    actions.sort_by(|a, b| culture_cmp(&label(a), &label(b)));
    let rows = actions
        .iter()
        .map(|a| {
            trow(vec![
                label(a),
                a.context_entity.clone().unwrap_or_default(),
                a.app_module_name.clone().unwrap_or_default(),
                a.font_icon.clone().unwrap_or_default(),
                yes_no(a.is_hidden).to_string(),
            ])
        })
        .collect();
    w.table(&["Label", "Table", "App Module", "Icon", "Hidden"], rows);
}

fn setting_definitions(ctx: &Context, w: &mut W) {
    let s = ctx.solution.as_ref().unwrap();
    w.h(3, "Setting Definitions", "setting-definitions");
    let name = |d: &crate::entities::solution::SettingDefinition| {
        d.display_name
            .clone()
            .or_else(|| d.unique_name.clone())
            .unwrap_or_default()
    };
    let mut defs: Vec<_> = s.setting_definitions.iter().collect();
    defs.sort_by(|a, b| culture_cmp(&name(a), &name(b)));
    for d in defs {
        let unique = d.unique_name.clone().unwrap_or_default();
        w.h(
            4,
            &name(d),
            &sanitize_anchor_id(&format!("setting-{unique}")),
        );
        w.table(
            &["Property", "Value"],
            vec![
                trow(vec!["Internal Name".to_string(), unique]),
                trow(vec!["Data Type".to_string(), d.data_type_display_name()]),
                trow(vec![
                    "Default Value".to_string(),
                    d.default_value.clone().unwrap_or_default(),
                ]),
                trow(vec![
                    "Description".to_string(),
                    d.description.clone().unwrap_or_default(),
                ]),
                trow(vec!["Is Customizable", yes_no(d.is_customizable)]),
                trow(vec!["Is Hidden", yes_no(d.is_hidden)]),
                trow(vec!["Is Overridable", yes_no(d.is_overridable)]),
            ],
        );
    }
}

fn formula_definitions(ctx: &Context, w: &mut W) {
    let s = ctx.solution.as_ref().unwrap();
    w.h(
        3,
        if w.html {
            "Formula Definitions"
        } else {
            "Formulas"
        },
        "formula-definitions",
    );
    let mut tables: Vec<String> = s
        .formula_definitions
        .iter()
        .map(|f| f.table_name.clone())
        .collect();
    if w.html {
        tables.sort_by(|a, b| ci_cmp(a, b));
    } else {
        tables.sort_by(|a, b| culture_cmp(a, b));
    }
    tables.dedup();
    for table in tables {
        w.h(
            4,
            &table,
            &sanitize_anchor_id(&format!("formula-table-{table}")),
        );
        let mut f: Vec<_> = s
            .formula_definitions
            .iter()
            .filter(|f| f.table_name == table)
            .collect();
        f.sort_by(|a, b| culture_cmp(&a.column_name, &b.column_name));
        let rows = f
            .iter()
            .map(|f| {
                trow(vec![
                    f.column_name.clone(),
                    f.kind.clone(),
                    f.content.clone().unwrap_or_default(),
                ])
            })
            .collect();
        w.table(&["Column", "Type", "Formula"], rows);
    }
}

/// SolutionHtmlBuilder.getNavigationHtml
fn navigation(ctx: &Context, f: &str) -> Vec<(String, String, u8)> {
    let s = ctx.solution.as_ref().unwrap();
    let mut nav: Vec<(String, String, u8)> = vec![
        ("Solution Overview".into(), f.to_string(), 0),
        (
            "Publisher Details".into(),
            format!("{f}#publisher-details"),
            0,
        ),
        ("Statistics".into(), format!("{f}#statistics"), 0),
        (
            "Solution Components".into(),
            format!("{f}#solution-components"),
            0,
        ),
    ];
    let a = |id: String| format!("{f}#{}", sanitize_anchor_id(&id));
    let mut groups: Vec<Vec<(String, String, u8)>> = Vec::new();

    if !s.environment_variables.is_empty() {
        let mut g = vec![(
            "Environment Variables".to_string(),
            format!("{f}#environment-variables"),
            1,
        )];
        let mut vars: Vec<_> = s.environment_variables.iter().collect();
        vars.sort_by(|x, y| culture_cmp(&x.display_name, &y.display_name));
        g.extend(
            vars.iter()
                .map(|v| (v.display_name.clone(), a(format!("envvar-{}", v.name)), 2)),
        );
        groups.push(g);
    }
    if !ctx.agents.is_empty() {
        let mut g = vec![("Agents".to_string(), format!("{f}#agents"), 1)];
        let mut v: Vec<_> = ctx.agents.iter().map(|a| a.name.clone()).collect();
        v.sort_by(|x, y| culture_cmp(x, y));
        g.extend(v.iter().map(|n| (n.clone(), a(format!("agent-{n}")), 2)));
        groups.push(g);
    }
    if !ctx.dataflows.is_empty() {
        let mut g = vec![("Dataflows".to_string(), format!("{f}#dataflows"), 1)];
        let mut v: Vec<_> = ctx.dataflows.iter().map(|x| x.display_name()).collect();
        v.sort_by(|x, y| culture_cmp(x, y));
        g.extend(v.iter().map(|n| (n.clone(), a(format!("dataflow-{n}")), 2)));
        groups.push(g);
    }
    if !s.app_actions.is_empty() {
        groups.push(vec![(
            "Command Bar Buttons".into(),
            format!("{f}#app-actions"),
            1,
        )]);
    }
    if !s.setting_definitions.is_empty() {
        groups.push(vec![(
            "Setting Definitions".into(),
            format!("{f}#setting-definitions"),
            1,
        )]);
    }
    if !s.formula_definitions.is_empty() {
        groups.push(vec![(
            "Formula Definitions".into(),
            format!("{f}#formula-definitions"),
            1,
        )]);
    }
    for kind in s.component_types() {
        let mut g = vec![(
            section_label(&kind, true),
            format!("{f}#{}", section_anchor(&kind)),
            1,
        )];
        match kind.as_str() {
            "Role" => {
                let mut roles = s.customizations().roles();
                roles.sort_by(|x, y| culture_cmp(&x.name, &y.name));
                g.extend(
                    roles
                        .iter()
                        .map(|r| (r.name.clone(), a(format!("role-{}", r.name)), 2)),
                );
            }
            "Entity" => {
                for te in s.customizations().entities() {
                    let mut n = te.localized_name();
                    if n.is_empty() {
                        n = te.name();
                    }
                    g.push((n, a(format!("table-{}", te.name())), 2));
                }
            }
            "Option Set" => {
                for os in s.customizations().option_sets() {
                    let mut n = os.display_name();
                    if n.is_empty() {
                        n = os.name.clone();
                    }
                    g.push((n, a(format!("optionset-{}", os.name)), 2));
                }
            }
            "AI Project" => {
                for n in ai_model_names(ctx) {
                    g.push((n.clone(), a(format!("aimodel-{n}")), 2));
                }
            }
            _ => {
                let mut names: Vec<String> = s
                    .components
                    .iter()
                    .filter(|c| c.kind == kind)
                    .map(|c| ctx.display_name_for_component(c))
                    .collect();
                names.sort_by(|x, y| ci_cmp(x, y));
                g.extend(names.into_iter().map(|n| {
                    let href = a(format!("comp-{n}"));
                    (n, href, 2)
                }));
            }
        }
        groups.push(g);
    }
    groups.sort_by(|x, y| ci_cmp(&x[0].0, &y[0].0));
    for g in groups {
        nav.extend(g);
    }
    nav.push((
        "Component Relationships".into(),
        format!("{f}#component-relationships"),
        0,
    ));
    nav.push(("Dependencies".into(), format!("{f}#dependencies"), 0));
    let mut deps: Vec<String> = s
        .dependencies
        .iter()
        .map(|d| d.required.reqdep_solution.clone())
        .collect();
    deps.sort_by(|x, y| culture_cmp(x, y));
    deps.dedup();
    for d in deps {
        nav.push((d.clone(), format!("{f}#dep-{}", sanitize_anchor_id(&d)), 1));
    }
    nav
}

/// SolutionMarkdownBuilder.createOrderFile
fn order_file(ctx: &Context, folder: &Path) -> Result<()> {
    let mut o = String::new();
    for f in &ctx.flows {
        o.push_str(&get_safe_name(&format!("FlowDoc {}", f.name)));
        o.push_str("\r\n");
    }
    for a in &ctx.apps {
        o.push_str(&get_safe_name(&format!("AppDoc {}", a.name)));
        o.push_str("\r\n");
    }
    for a in ctx.agents.iter().map(|a| &a.name) {
        o.push_str(&get_safe_name(&format!("AgentDoc {a}")));
        o.push_str("\r\n");
    }
    for d in &ctx.dataflows {
        o.push_str(&get_safe_name(&format!("DataflowDoc {}", d.display_name())));
        o.push_str("\r\n");
    }
    std::fs::write(folder.join(".order"), o)?;
    Ok(())
}
