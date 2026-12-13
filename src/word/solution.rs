//! Port of SolutionWordDocBuilder: `Solution - <name>.docx`.

use std::path::Path;

use anyhow::Result;

use crate::common::charset::get_safe_name;
use crate::common::release::timestamp_with_version;
use crate::context::Context;
use crate::documenters::form_svg;
use crate::documenters::solution::{Options, ai_model_names};
use crate::docx::{Docx, E, Table, header_row, para, para_center, row, run, text};
use crate::entities::customizations::AccessLevel;
use crate::entities::table::culture_cmp;

fn yes_no(b: bool) -> &'static str {
    if b { "Yes" } else { "No" }
}

fn enabled(b: bool) -> &'static str {
    if b { "Enabled" } else { "Disabled" }
}

/// `bool.ToString()` in C#.
fn bool_str(b: bool) -> &'static str {
    if b { "True" } else { "False" }
}

/// `StringComparer.OrdinalIgnoreCase`
fn ci_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    a.to_uppercase().cmp(&b.to_uppercase())
}

/// GetComponentSectionHeading
fn section_heading(kind: &str) -> String {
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
        "FormulaDefinition" => "Formulas",
        o => o,
    }
    .to_string()
}

/// `body.AppendChild(new Paragraph())`
fn bare_para(d: &mut Docx) {
    d.push("<w:p/>");
}

fn tr(cells: &[&str]) -> String {
    let v: Vec<E> = cells.iter().map(|c| text(*c)).collect();
    row(&v)
}

fn hr(cells: &[&str]) -> String {
    let v: Vec<E> = cells.iter().map(|c| text(*c)).collect();
    header_row(&v)
}

pub fn write(ctx: &Context, folder: &Path, opts: &Options) -> Result<()> {
    std::fs::create_dir_all(folder)?;
    let s = ctx.solution.as_ref().unwrap();
    let mut d = super::new_doc(ctx);
    metadata(ctx, &mut d, opts);
    if ctx.config.addTableOfContents {
        d.table_of_contents();
    }
    components(ctx, &mut d, folder, opts)?;
    d.save(&folder.join(format!("Solution - {}", get_safe_name(&s.unique_name))))?;
    Ok(())
}

/// addSolutionMetadata
fn metadata(ctx: &Context, d: &mut Docx, opts: &Options) {
    let s = ctx.solution.as_ref().unwrap();
    d.heading(&s.unique_name, "Heading1");
    d.empty_para();
    let mut t = Table::new();
    t.push(tr(&[
        "Status",
        if s.is_managed { "Managed" } else { "Unmanaged" },
    ]));
    t.push(tr(&["Version", &s.version]));
    t.push(row(&[
        text("Publisher"),
        E::Table(publisher_info(ctx, opts)),
    ]));
    t.push(tr(&[
        "Documentation generated at",
        &timestamp_with_version(),
    ]));
    d.table(&t);

    d.heading("Statistics", "Heading1");
    let mut t = Table::new();
    t.push(hr(&["Component Type", "Number of Components"]));
    let mut entries: Vec<(String, usize)> = Vec::new();
    let extra = [
        ("EnvironmentVariable", s.environment_variables.len()),
        ("Agent", ctx.agents.len()),
        ("Dataflow", ctx.dataflows.len()),
        ("AppAction", s.app_actions.len()),
        ("SettingDefinition", s.setting_definitions.len()),
        ("FormulaDefinition", s.formula_definitions.len()),
    ];
    for (k, n) in extra {
        if n > 0 {
            entries.push((section_heading(k), n));
        }
    }
    for kind in s.component_types() {
        let n = s.components.iter().filter(|c| c.kind == kind).count();
        entries.push((section_heading(&kind), n));
    }
    entries.sort_by(|a, b| ci_cmp(&a.0, &b.0));
    for (name, n) in entries {
        t.push(tr(&[&name, &n.to_string()]));
    }
    d.table(&t);
}

/// GetPublisherInfo
fn publisher_info(ctx: &Context, opts: &Options) -> Table {
    let p = &ctx.solution.as_ref().unwrap().publisher;
    let mut t = Table::new();
    t.push(tr(&["Name", &p.unique_name]));
    let email = if opts.hide_publisher_contact {
        ""
    } else {
        p.email_address.as_str()
    };
    t.push(tr(&["Email", email]));
    t.push(tr(&["CustomizationPrefix", &p.customization_prefix]));
    t.push(tr(&[
        "CustomizationOptionValuePrefix",
        &p.customization_option_value_prefix,
    ]));
    t.push(tr(&["SupportingWebsiteUrl", &p.supporting_website_url]));
    for (label, list) in [
        ("Descriptions", &p.descriptions),
        ("Localized Names", &p.localized_names),
    ] {
        if list.is_empty() {
            continue;
        }
        let mut inner = Table::new();
        inner.push(hr(&["Language Code", "Description"]));
        for (k, v) in list {
            inner.push(tr(&[k, v]));
        }
        t.push(row(&[text(label), E::Table(inner)]));
    }
    if !p.addresses.is_empty() && !opts.hide_publisher_contact {
        let mut all = Table::new();
        for a in &p.addresses {
            let mut at = Table::new();
            at.push(hr(&["Property", "Value"]));
            for (k, v) in a.iter().filter(|(_, v)| !v.is_empty()) {
                at.push(tr(&[k, v]));
            }
            all.push(row(&[E::Table(at)]));
        }
        t.push(row(&[text("Addresses"), E::Table(all)]));
    }
    t
}

/// addSolutionComponents
fn components(ctx: &Context, d: &mut Docx, folder: &Path, opts: &Options) -> Result<()> {
    let s = ctx.solution.as_ref().unwrap();
    d.heading("Solution Components", "Heading1");
    d.text_para("This solution contains the following components");

    let mut sections: Vec<(String, String)> = Vec::new();
    let extra = [
        ("EnvironmentVariable", !s.environment_variables.is_empty()),
        ("Agent", !ctx.agents.is_empty()),
        ("Dataflow", !ctx.dataflows.is_empty()),
        ("AppAction", !s.app_actions.is_empty()),
        ("SettingDefinition", !s.setting_definitions.is_empty()),
        ("FormulaDefinition", !s.formula_definitions.is_empty()),
    ];
    for (k, has) in extra {
        if has {
            sections.push((section_heading(k), k.to_string()));
        }
    }
    for k in s.component_types() {
        sections.push((section_heading(&k), k));
    }
    sections.sort_by(|a, b| ci_cmp(&a.0, &b.0));

    for (_, kind) in &sections {
        match kind.as_str() {
            "EnvironmentVariable" => environment_variables(ctx, d),
            "Role" => security_roles(ctx, d),
            "Entity" => entities(ctx, d, folder, opts)?,
            "AI Project" => {
                d.heading("AI Models", "Heading2");
                let mut t = Table::new();
                t.push(hr(&["AI Model"]));
                for n in ai_model_names(ctx) {
                    t.push(tr(&[&n]));
                }
                d.table(&t);
                d.empty_para();
            }
            "Option Set" => option_sets(ctx, d),
            "Workflow" => workflows(ctx, d),
            "Agent" => {
                d.heading("Agents", "Heading2");
                let mut names: Vec<&str> = ctx.agents.iter().map(|a| a.name.as_str()).collect();
                names.sort_by(|a, b| culture_cmp(a, b));
                let mut t = Table::new();
                t.push(hr(&["Agent"]));
                for n in names {
                    t.push(tr(&[n]));
                }
                d.table(&t);
                d.empty_para();
            }
            "Dataflow" => {
                d.heading("Dataflows", "Heading2");
                let mut dfs: Vec<_> = ctx.dataflows.iter().collect();
                dfs.sort_by(|a, b| culture_cmp(&a.display_name(), &b.display_name()));
                let mut t = Table::new();
                t.push(hr(&["Dataflow", "Queries", "State"]));
                for df in dfs {
                    t.push(tr(&[
                        &df.display_name(),
                        &df.queries.len().to_string(),
                        df.state_label(),
                    ]));
                }
                d.table(&t);
                d.empty_para();
            }
            "Web Resource" => web_resources(ctx, d),
            "AppAction" => app_actions(ctx, d),
            "SettingDefinition" => setting_definitions(ctx, d),
            "FormulaDefinition" => formula_definitions(ctx, d),
            _ => {
                d.heading(kind, "Heading2");
                let mut names: Vec<String> = s
                    .components
                    .iter()
                    .filter(|c| &c.kind == kind)
                    .map(|c| ctx.display_name_for_component(c))
                    .collect();
                names.sort_by(|a, b| ci_cmp(a, b));
                let mut t = Table::new();
                t.push(hr(&[kind]));
                for n in &names {
                    t.push(tr(&[n]));
                }
                d.table(&t);
                bare_para(d);
            }
        }
    }

    if !ctx.business_process_flows.is_empty() {
        d.heading("Business Process Flows", "Heading2");
        d.text_para(&format!(
            "This solution contains {} Business Process Flow(s).",
            ctx.business_process_flows.len()
        ));
        let mut t = Table::new();
        t.push(hr(&["Name", "Primary Entity", "Stages", "State"]));
        let mut bpfs: Vec<_> = ctx.business_process_flows.iter().collect();
        bpfs.sort_by(|a, b| ci_cmp(&a.display_name(), &b.display_name()));
        for b in bpfs {
            t.push(tr(&[
                &b.display_name(),
                &ctx.table_display_name(b.primary_entity.as_deref().unwrap_or("")),
                &b.stages.len().to_string(),
                b.state_label(),
            ]));
        }
        d.table(&t);
        bare_para(d);
    }

    let (png, svg) = (
        folder.join("solution-components.png"),
        folder.join("solution-components.svg"),
    );
    if png.exists() && svg.exists() {
        d.heading("Solution Component Relationships", "Heading1");
        if let Some(e) = svg_with_png(d, &svg, &png) {
            d.push(&para(&run(&e)));
        }
        d.empty_para();
    }

    d.heading("Solution Component Dependencies", "Heading1");
    let mut deps: Vec<String> = s
        .dependencies
        .iter()
        .map(|x| x.required.reqdep_solution.clone())
        .collect();
    deps.sort_by(|a, b| culture_cmp(a, b));
    deps.dedup();
    if deps.is_empty() {
        d.text_para("This solution has no dependencies.");
        return Ok(());
    }
    d.text_para("This solution has the following dependencies: ");
    for sol in deps {
        d.heading(&format!("Solution: {sol}"), "Heading2");
        for dep in s
            .dependencies
            .iter()
            .filter(|x| x.required.reqdep_solution == sol)
        {
            let (r, b) = (&dep.required, &dep.dependent);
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
            let mut t = Table::new();
            t.push(hr(&["Property", "Required Component", "Required By"]));
            for (k, a, b) in pairs {
                if !a.is_empty() || !b.is_empty() {
                    t.push(tr(&[k, a, b]));
                }
            }
            d.table(&t);
            d.empty_para();
        }
    }
    Ok(())
}

/// The SVG file with its PNG file (InsertSvgImage), at the PNG size.
fn svg_with_png(d: &mut Docx, svg: &Path, png: &Path) -> Option<E> {
    let png_bytes = std::fs::read(png).ok()?;
    let svg_bytes = std::fs::read(svg).ok()?;
    let (w, h) = crate::docx::png_size(&png_bytes)?;
    Some(d.svg_and_png(svg_bytes, png_bytes, w as i64, h as i64))
}

/// addEnvironmentVariables
fn environment_variables(ctx: &Context, d: &mut Docx) {
    let s = ctx.solution.as_ref().unwrap();
    d.heading("Environment Variables", "Heading2");
    bare_para(d);
    let mut vars: Vec<_> = s.environment_variables.iter().collect();
    vars.sort_by(|a, b| culture_cmp(&a.display_name, &b.display_name));
    for v in vars {
        d.heading(&v.display_name, "Heading3");
        let mut t = Table::new();
        t.push(hr(&["Property", "Value"]));
        t.push(tr(&["Internal Name", &v.name]));
        t.push(tr(&["Type", &v.type_display_name()]));
        t.push(tr(&[
            "Default Value",
            v.default_value.as_deref().unwrap_or(""),
        ]));
        t.push(tr(&[
            "Description",
            v.description_default.as_deref().unwrap_or(""),
        ]));
        t.push(tr(&["Is Required", yes_no(v.is_required)]));
        t.push(tr(&["Is Customizable", yes_no(v.is_customizable)]));
        t.push(tr(&["IntroducedVersion", &v.introduced_version]));
        d.table(&t);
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
            let mut t = Table::new();
            t.push(hr(&["Language Code", "Name", "Description"]));
            for l in &langs {
                t.push(tr(&[
                    l,
                    &get(&v.localized_names, l),
                    &get(&v.descriptions, l),
                ]));
            }
            d.table(&t);
        }
        bare_para(d);
    }
}

/// getAccessLevelIcon: a 12x12 picture.
fn access_icon(d: &mut Docx, level: AccessLevel) -> E {
    let data = crate::assets::access_level_icon(level.icon_file()).to_vec();
    let id = d.add_image(data, "png");
    d.image(&id, 12, 12)
}

/// renderSecurityRoles
fn security_roles(ctx: &Context, d: &mut Docx) {
    d.heading("Security Roles", "Heading2");
    let mut roles = ctx.solution.as_ref().unwrap().customizations().roles();
    roles.sort_by(|a, b| culture_cmp(&a.name, &b.name));
    for role in roles {
        d.heading(&format!("{} ({})", role.name, role.id), "Heading3");
        let mut t = Table::new();
        t.push(hr(&[
            "Table",
            "Create",
            "Read",
            "Write",
            "Delete",
            "Append",
            "Append To",
            "Assign",
            "Share",
        ]));
        let mut tables = role.tables.clone();
        tables.sort_by(|a, b| culture_cmp(&a.name, &b.name));
        for ta in &tables {
            let mut cells = vec![text(&ta.name)];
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
                let icon = access_icon(d, l);
                cells.push(E::Para(para_center(&run(&icon))));
            }
            t.push(row(&cells));
        }
        d.table(&t);
        if !role.miscellaneous_privileges.is_empty() {
            d.text_para("Miscellaneous Privileges associated with this role:");
            let mut t = Table::new();
            t.push(hr(&["Miscellaneous Privilege", "Level"]));
            for (name, level) in &role.miscellaneous_privileges {
                let icon = access_icon(d, AccessLevel::parse(level));
                t.push(row(&[text(name), icon]));
            }
            d.table(&t);
        }
        d.empty_para();
    }
}

/// renderEntities
fn entities(ctx: &Context, d: &mut Docx, folder: &Path, opts: &Options) -> Result<()> {
    let cust = ctx.solution.as_ref().unwrap().customizations();
    d.heading("Tables", "Heading2");
    let mut ents: Vec<_> = cust.entities().iter().collect();
    ents.sort_by(|a, b| culture_cmp(&a.localized_name(), &b.localized_name()));
    for te in ents {
        d.heading(
            &format!("{} ({})", te.localized_name(), te.name()),
            "Heading3",
        );
        let mut t = Table::new();
        t.push(tr(&["Primary Column", &te.primary_column()]));
        t.push(tr(&["Description", &te.description()]));
        t.push(tr(&["Entity Set Name", &te.entity_set_name()]));
        t.push(tr(&["Record Ownership", &te.ownership_type()]));
        t.push(tr(&["Auditing", enabled(te.is_audit_enabled())]));
        t.push(tr(&["Customizable", yes_no(te.is_customizable())]));
        t.push(tr(&[
            "Change Tracking",
            enabled(te.is_change_tracking_enabled()),
        ]));
        t.push(tr(&["Is Activity", yes_no(te.is_activity())]));
        t.push(tr(&["Quick Create", enabled(te.is_quick_create_enabled())]));
        t.push(tr(&["Connections", enabled(te.is_connections_enabled())]));
        t.push(tr(&[
            "Duplicate Detection",
            enabled(te.is_duplicate_check_supported()),
        ]));
        t.push(tr(&["Mobile Visible", yes_no(te.is_visible_in_mobile())]));
        t.push(tr(&["Introduced Version", &te.introduced_version()]));
        d.table(&t);
        d.empty_para();

        let columns: Vec<_> = te
            .columns()
            .iter()
            .filter(|c| opts.document_default_columns || !c.is_default_column())
            .cloned()
            .collect();
        if !columns.is_empty() {
            let primary = |c: &crate::entities::table::ColumnEntity| {
                if c.display_mask().contains("PrimaryName") {
                    " (Primary name column)"
                } else {
                    ""
                }
            };
            d.heading("Columns", "Heading4");
            let mut t = Table::new();
            t.push(hr(&["Display Name", "Logical Name", "Name", "Data type"]));
            for c in &columns {
                t.push(tr(&[
                    &format!("{}{}", c.display_name(), primary(c)),
                    &c.logical_name(),
                    &c.name(),
                    &c.data_type(),
                ]));
            }
            d.table(&t);
            d.empty_para();
            for c in &columns {
                let heading = if c.display_name().is_empty() {
                    c.logical_name()
                } else {
                    format!("{} ({})", c.display_name(), c.logical_name())
                };
                d.heading(&format!("{heading}{}", primary(c)), "Heading5");
                let mut t = Table::new();
                t.push(tr(&["Display Name", &c.display_name()]));
                t.push(tr(&["Logical Name", &c.logical_name()]));
                t.push(tr(&["Physical Name", &c.name()]));
                t.push(tr(&["Data Type", &c.data_type()]));
                t.push(tr(&["Custom Field", yes_no(c.is_custom_field())]));
                t.push(tr(&["Auditing", enabled(c.is_audit_enabled())]));
                t.push(tr(&["Customizable", bool_str(c.is_customizable())]));
                t.push(tr(&["Required", bool_str(c.is_required())]));
                t.push(tr(&["Searchable", bool_str(c.is_searchable())]));
                t.push(tr(&["Secured", yes_no(c.is_secured())]));
                t.push(tr(&["Filterable", yes_no(c.is_filterable())]));
                d.table(&t);
                d.empty_para();
            }
        }

        let names = te.column_display_names();
        let forms = te.forms();
        if !forms.is_empty() {
            d.heading("Forms", "Heading4");
            let mut t = Table::new();
            t.push(hr(&["Name", "Type", "Default", "State", "Customizable"]));
            for f in &forms {
                t.push(tr(&[
                    &f.form_name(),
                    &f.form_type_display_name(),
                    yes_no(f.is_default()),
                    if f.is_active() { "Active" } else { "Inactive" },
                    yes_no(f.is_customizable()),
                ]));
            }
            d.table(&t);
            d.empty_para();
            let svgs = form_svg::generate_form_svgs(te, folder, &names)?;
            for f in &forms {
                if f.tabs().is_empty() {
                    continue;
                }
                let type_label = f.form_type_display_name();
                d.heading(
                    &format!("Form ({type_label}): {}", f.form_name()),
                    "Heading5",
                );
                if let Some(rel) = svgs.get(&format!("{}|{type_label}", f.form_name())) {
                    let svg = folder.join(rel);
                    let png = svg.with_extension("png");
                    if svg.exists()
                        && png.exists()
                        && let Some(e) = svg_with_png(d, &svg, &png)
                    {
                        d.push(&para(&run(&e)));
                    }
                }
            }
        }

        let views = te.views();
        if !views.is_empty() {
            d.heading("Views", "Heading4");
            let mut t = Table::new();
            t.push(hr(&["Name", "Type", "Default", "Customizable"]));
            for v in &views {
                t.push(tr(&[
                    &v.view_name(),
                    &v.query_type_display_name(),
                    yes_no(v.is_default()),
                    yes_no(v.is_customizable()),
                ]));
            }
            d.table(&t);
            d.empty_para();
            for v in &views {
                let cols = v.columns();
                if cols.is_empty() {
                    continue;
                }
                d.heading(&format!("View: {}", v.view_name()), "Heading5");
                let mut t = Table::new();
                t.push(hr(&["#", "Column", "Width"]));
                for vc in &cols {
                    let display = match names.get(&vc.name.to_lowercase()) {
                        Some(dn) if !dn.is_empty() => format!("{dn} ({})", vc.name),
                        _ => vc.name.clone(),
                    };
                    t.push(tr(&[&vc.order.to_string(), &display, &vc.width]));
                }
                d.table(&t);
                let sorts = v.sort_orders();
                let filter_text = v
                    .filter()
                    .map(|f| f.to_display_string(&names))
                    .unwrap_or_default();
                if !sorts.is_empty() || !filter_text.is_empty() {
                    let mut t = Table::new();
                    t.push(hr(&["View Controls", "Details"]));
                    if !sorts.is_empty() {
                        let text: Vec<String> =
                            sorts.iter().map(|s| s.to_display_string(&names)).collect();
                        t.push(tr(&["Sort by", &text.join(", ")]));
                    }
                    if !filter_text.is_empty() {
                        t.push(tr(&["Filter", &filter_text]));
                    }
                    d.table(&t);
                }
                d.empty_para();
            }
        }
    }

    let ribbons = cust.ribbon_customizations();
    if !ribbons.is_empty() {
        d.heading("Ribbon Customizations", "Heading3");
        let mut t = Table::new();
        t.push(hr(&[
            "Table",
            "Hidden Actions",
            "Command Definitions",
            "Display Rules",
            "Enable Rules",
        ]));
        for r in &ribbons {
            t.push(tr(&[
                r.entity_name.as_deref().unwrap_or(""),
                &r.hidden_actions.len().to_string(),
                &r.command_definition_count.to_string(),
                &r.display_rule_count.to_string(),
                &r.enable_rule_count.to_string(),
            ]));
        }
        d.table(&t);
        d.empty_para();
    }
    d.heading("Table Relationships", "Heading3");
    if let Some(e) = svg_with_png(
        d,
        &folder.join("dataverse.svg"),
        &folder.join("dataverse.png"),
    ) {
        d.push(&para(&run(&e)));
    }
    d.empty_para();
    Ok(())
}

/// renderOptionSets
fn option_sets(ctx: &Context, d: &mut Docx) {
    d.heading("Option Sets", "Heading2");
    let mut sets = ctx
        .solution
        .as_ref()
        .unwrap()
        .customizations()
        .option_sets();
    sets.sort_by(|a, b| culture_cmp(&a.display_name(), &b.display_name()));
    for os in sets {
        d.heading(&format!("{} ({})", os.display_name(), os.name), "Heading3");
        let mut t = Table::new();
        t.push(tr(&["Type", os.option_set_type.as_deref().unwrap_or("")]));
        t.push(tr(&["Is Global", yes_no(os.is_global)]));
        t.push(tr(&["Is Customizable", yes_no(os.is_customizable)]));
        if let Some(desc) = os.description.as_ref().filter(|x| !x.is_empty()) {
            t.push(tr(&["Description", desc]));
        }
        d.table(&t);
        if !os.options.is_empty() {
            d.text_para("Options:");
            let mut t = Table::new();
            t.push(hr(&["Value", "Label"]));
            for o in &os.options {
                t.push(tr(&[
                    o.value.as_deref().unwrap_or(""),
                    o.label.as_deref().unwrap_or(""),
                ]));
            }
            d.table(&t);
        }
        d.empty_para();
    }
    d.empty_para();
}

/// renderWorkflows
fn workflows(ctx: &Context, d: &mut Docx) {
    let s = ctx.solution.as_ref().unwrap();
    d.heading("Workflow", "Heading2");
    let mut parts: Vec<(String, String, String)> = s
        .components
        .iter()
        .filter(|c| c.kind == "Workflow")
        .map(|c| ctx.workflow_display_parts(c))
        .collect();
    if parts.is_empty() {
        return;
    }
    parts.sort_by(|a, b| ci_cmp(&a.0, &b.0));
    let mut t = Table::new();
    t.push(hr(&["Name", "Trigger Type", "Flow Type"]));
    for (name, trigger, kind) in &parts {
        t.push(tr(&[name, trigger, kind]));
    }
    d.table(&t);
    bare_para(d);
}

/// renderWebResources
fn web_resources(ctx: &Context, d: &mut Docx) {
    d.heading("Web Resources", "Heading2");
    let wrs = ctx
        .solution
        .as_ref()
        .unwrap()
        .customizations()
        .web_resources();
    if !wrs.is_empty() {
        d.text_para(
            "See the separate Web Resources document for full details, image previews, and source code.",
        );
        let mut t = Table::new();
        t.push(hr(&["Display Name", "Name", "Type", "Introduced Version"]));
        for wr in wrs.iter() {
            let name = wr.name.clone().unwrap_or_default();
            let display = wr
                .display_name
                .clone()
                .filter(|x| !x.is_empty())
                .unwrap_or_else(|| name.clone());
            t.push(tr(&[
                &display,
                &name,
                &wr.type_display_name(),
                wr.introduced_version.as_deref().unwrap_or(""),
            ]));
        }
        d.table(&t);
    }
    d.empty_para();
}

/// renderAppActions
fn app_actions(ctx: &Context, d: &mut Docx) {
    let s = ctx.solution.as_ref().unwrap();
    d.heading("Command Bar Buttons", "Heading2");
    if !s.app_actions.is_empty() {
        let label = |a: &crate::entities::solution::AppAction| {
            a.button_label
                .clone()
                .or_else(|| a.name.clone())
                .unwrap_or_default()
        };
        let mut actions: Vec<_> = s.app_actions.iter().collect();
        actions.sort_by(|a, b| culture_cmp(&label(a), &label(b)));
        let mut t = Table::new();
        t.push(hr(&["Label", "Table", "App Module", "Icon", "Hidden"]));
        for a in actions {
            t.push(tr(&[
                &label(a),
                a.context_entity.as_deref().unwrap_or(""),
                a.app_module_name.as_deref().unwrap_or(""),
                a.font_icon.as_deref().unwrap_or(""),
                yes_no(a.is_hidden),
            ]));
        }
        d.table(&t);
    }
    d.empty_para();
}

/// renderSettingDefinitions
fn setting_definitions(ctx: &Context, d: &mut Docx) {
    let s = ctx.solution.as_ref().unwrap();
    d.heading("Setting Definitions", "Heading2");
    let name = |x: &crate::entities::solution::SettingDefinition| {
        x.display_name
            .clone()
            .or_else(|| x.unique_name.clone())
            .unwrap_or_default()
    };
    let mut defs: Vec<_> = s.setting_definitions.iter().collect();
    defs.sort_by(|a, b| culture_cmp(&name(a), &name(b)));
    for x in defs {
        d.heading(&name(x), "Heading3");
        let mut t = Table::new();
        t.push(hr(&["Property", "Value"]));
        t.push(tr(&[
            "Internal Name",
            x.unique_name.as_deref().unwrap_or(""),
        ]));
        t.push(tr(&["Data Type", &x.data_type_display_name()]));
        t.push(tr(&[
            "Default Value",
            x.default_value.as_deref().unwrap_or(""),
        ]));
        t.push(tr(&["Description", x.description.as_deref().unwrap_or("")]));
        t.push(tr(&["Is Customizable", yes_no(x.is_customizable)]));
        t.push(tr(&["Is Hidden", yes_no(x.is_hidden)]));
        t.push(tr(&["Is Overridable", yes_no(x.is_overridable)]));
        d.table(&t);
        bare_para(d);
    }
}

/// renderFormulaDefinitions
fn formula_definitions(ctx: &Context, d: &mut Docx) {
    let s = ctx.solution.as_ref().unwrap();
    d.heading("Formulas", "Heading2");
    let mut f: Vec<_> = s.formula_definitions.iter().collect();
    f.sort_by(|a, b| {
        culture_cmp(&a.table_name, &b.table_name)
            .then_with(|| culture_cmp(&a.column_name, &b.column_name))
    });
    let mut i = 0;
    while i < f.len() {
        let table = &f[i].table_name;
        d.heading(table, "Heading3");
        let mut t = Table::new();
        t.push(hr(&["Column", "Type", "Formula"]));
        while i < f.len() && &f[i].table_name == table {
            t.push(tr(&[
                &f[i].column_name,
                &f[i].kind,
                f[i].content.as_deref().unwrap_or(""),
            ]));
            i += 1;
        }
        d.table(&t);
        bare_para(d);
    }
}
