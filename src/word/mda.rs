//! Port of AppModuleWordDocBuilder.

use anyhow::Result;

use crate::common::release::timestamp_with_version;
use crate::documenters::mda::Content;
use crate::docx::{Table, header_row, row, text};
use crate::entities::table::culture_cmp;

fn bool_str(b: bool) -> &'static str {
    if b { "True" } else { "False" }
}

pub fn write(c: &Content) -> Result<()> {
    let m = c.m;
    let mut d = super::new_doc(c.ctx);

    // addOverview
    d.heading(&m.display_name(), "Heading1");
    d.empty_para();
    let mut t = Table::new();
    t.push(row(&[text("Unique Name"), text(&m.unique_name)]));
    if let Some(s) = &c.ctx.solution {
        t.push(row(&[text("Solution"), text(&s.unique_name)]));
    }
    t.push(row(&[text("Display Name"), text(m.display_name())]));
    t.push(row(&[text("Description"), text(m.description())]));
    t.push(row(&[text("Version"), text(&m.introduced_version)]));
    t.push(row(&[
        text("Status"),
        text(if m.is_active() { "Active" } else { "Inactive" }),
    ]));
    t.push(row(&[
        text("Form Factor"),
        text(m.form_factor_display_name()),
    ]));
    t.push(row(&[
        text("Client Type"),
        text(m.client_type_display_name()),
    ]));
    t.push(row(&[
        text("Documentation generated at"),
        text(timestamp_with_version()),
    ]));
    d.table(&t);
    d.break_para();
    if m.descriptions.len() > 1 {
        d.heading("Descriptions", "Heading2");
        d.empty_para();
        let mut t = Table::new();
        t.push(header_row(&[text("Language Code"), text("Description")]));
        for (k, v) in &m.descriptions {
            t.push(row(&[text(k), text(v)]));
        }
        d.table(&t);
        d.break_para();
    }

    // addSecurityRoles
    if !m.security_role_ids.is_empty() {
        d.heading("Security Roles", "Heading2");
        d.text_para(&format!(
            "This app has {} security role(s) assigned.",
            m.security_role_ids.len()
        ));
        let mut t = Table::new();
        t.push(header_row(&[text("Role Name"), text("Role ID")]));
        for id in &m.security_role_ids {
            t.push(row(&[text(c.role_name(id)), text(id)]));
        }
        d.table(&t);
        d.break_para();
    }

    // addNavigation
    if let Some(sm) = &m.site_map {
        d.heading("Navigation (Site Map)", "Heading2");
        d.empty_para();
        let mut t = Table::new();
        t.push(row(&[text("Show Home"), text(bool_str(sm.show_home))]));
        t.push(row(&[text("Show Pinned"), text(bool_str(sm.show_pinned))]));
        t.push(row(&[
            text("Show Recents"),
            text(bool_str(sm.show_recents)),
        ]));
        t.push(row(&[
            text("Collapsible Groups"),
            text(bool_str(sm.enable_collapsible_groups)),
        ]));
        d.table(&t);
        d.break_para();
        for area in &sm.areas {
            d.heading(&format!("Area: {}", area.title), "Heading3");
            for g in &area.groups {
                d.heading(&format!("Group: {}", g.title), "Heading4");
                if g.sub_areas.is_empty() {
                    continue;
                }
                let mut t = Table::new();
                t.push(header_row(&[text("Navigation Item"), text("Target")]));
                for s in &g.sub_areas {
                    t.push(row(&[text(s.title_or_id()), text(s.target_description())]));
                }
                d.table(&t);
                d.break_para();
            }
        }
    }

    // addTables
    let mut tables = m.tables();
    if !tables.is_empty() {
        tables.sort_by(|a, b| culture_cmp(&a.schema_name, &b.schema_name));
        d.heading("Tables", "Heading2");
        d.text_para(&format!("This app includes {} table(s).", tables.len()));
        let mut t = Table::new();
        t.push(header_row(&[text("Display Name"), text("Schema Name")]));
        for tb in &tables {
            t.push(row(&[
                text(c.table_display_name(&tb.schema_name)),
                text(&tb.schema_name),
            ]));
        }
        d.table(&t);
        d.break_para();
    }

    // addViews
    if !m.views().is_empty() {
        let views = c.sorted_views();
        d.heading("Views", "Heading2");
        d.text_para(&format!("This app includes {} view(s).", views.len()));
        let mut t = Table::new();
        t.push(header_row(&[
            text("Table"),
            text("View"),
            text("Query Type"),
            text("ID"),
        ]));
        for (id, (view, table, qt)) in views {
            t.push(row(&[text(table), text(view), text(qt), text(id)]));
        }
        d.table(&t);
        d.break_para();
    }

    // addCustomPages
    if !m.app_elements.is_empty() {
        d.heading("Custom Pages", "Heading2");
        d.text_para(&format!(
            "This app includes {} custom page(s) (embedded canvas apps).",
            m.app_elements.len()
        ));
        let mut t = Table::new();
        t.push(header_row(&[
            text("Display Name"),
            text("Unique Name"),
            text("Canvas App"),
        ]));
        for p in &m.app_elements {
            let app = c
                .canvas_app_for_page(p)
                .unwrap_or_else(|| p.canvas_app_name.clone());
            t.push(row(&[
                text(c.custom_page_display_name(p)),
                text(&p.unique_name),
                text(app),
            ]));
        }
        d.table(&t);
        d.break_para();
    }

    // addAppSettings
    if !m.app_settings.is_empty() {
        d.heading("App Settings", "Heading2");
        d.empty_para();
        let mut t = Table::new();
        t.push(header_row(&[
            text("Setting"),
            text("Value"),
            text("Customizable"),
        ]));
        for s in &m.app_settings {
            t.push(row(&[
                text(&s.setting_name),
                text(&s.value),
                text(if s.is_customizable { "Yes" } else { "No" }),
            ]));
        }
        d.table(&t);
        d.break_para();
    }

    d.save(&c.folder.join(&c.filename))?;
    Ok(())
}
