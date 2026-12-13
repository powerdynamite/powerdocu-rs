//! Port of DataflowWordDocBuilder.

use std::path::Path;

use anyhow::Result;

use crate::common::charset::get_safe_name;
use crate::common::release::timestamp_with_version;
use crate::context::Context;
use crate::documenters::dataflow::dataflow_folder;
use crate::docx::{Table, esc, header_row, para, row, text};
use crate::entities::dataflow::Dataflow;
use crate::entities::table::culture_cmp;

fn yes_no(b: bool) -> &'static str {
    if b { "Yes" } else { "No" }
}

fn ne(s: &Option<String>) -> Option<&str> {
    s.as_deref().filter(|s| !s.is_empty())
}

fn opt(s: &Option<String>) -> String {
    s.clone().unwrap_or_default()
}

pub fn write(ctx: &Context, df: &Dataflow, base: &Path) -> Result<()> {
    let name = df.display_name();
    let folder = dataflow_folder(base, &name);
    let mut d = super::new_doc(ctx);

    // addOverview
    d.heading(&name, "Heading1");
    d.empty_para();
    let mut t = Table::new();
    t.push(row(&[text("Name"), text(&name)]));
    t.push(row(&[text("Dataflow ID"), text(opt(&df.dataflow_id))]));
    t.push(row(&[
        text("Original Dataflow ID"),
        text(opt(&df.original_dataflow_id)),
    ]));
    t.push(row(&[text("State"), text(df.state_label())]));
    t.push(row(&[text("Status"), text(df.status_label())]));
    t.push(row(&[
        text("Is Customizable"),
        text(yes_no(df.is_customizable)),
    ]));
    t.push(row(&[text("Queries"), text(df.queries.len().to_string())]));
    t.push(row(&[
        text("Documentation generated at"),
        text(timestamp_with_version()),
    ]));
    d.table(&t);
    d.break_para();

    // addMetadata
    d.heading("Metadata", "Heading2");
    let mut t = Table::new();
    t.push(header_row(&[text("Property"), text("Value")]));
    for (label, v) in [
        ("Owner", &df.owner_name),
        ("Dataflow Type", &df.dataflow_type),
        ("Created", &df.created_time),
        ("Last Updated", &df.last_update_time),
        ("Publish Status", &df.publish_status),
        ("Host Type", &df.host_context_type),
        ("Environment ID", &df.host_environment_id),
        ("Locale", &df.document_locale),
        ("Internal Version", &df.internal_version),
    ] {
        if let Some(v) = ne(v) {
            t.push(row(&[text(label), text(v)]));
        }
    }
    d.table(&t);
    d.break_para();

    // addQueries
    if !df.queries.is_empty() {
        d.heading("Queries", "Heading2");
        d.text_para(&format!(
            "This Dataflow has {} query/queries.",
            df.queries.len()
        ));
        for q in &df.queries {
            let title = q
                .entity_name
                .clone()
                .or_else(|| q.query_name.clone())
                .unwrap_or_else(|| "Query".into());
            d.heading(&title, "Heading3");
            let mut t = Table::new();
            t.push(header_row(&[text("Property"), text("Value")]));
            if let Some(v) = ne(&q.query_name) {
                t.push(row(&[text("Query Name"), text(v)]));
            }
            if let Some(v) = ne(&q.query_id) {
                t.push(row(&[text("Query ID"), text(v)]));
            }
            if let Some(e) = ne(&q.entity_name) {
                let resolved = ctx.table_display_name(e);
                let shown = if resolved != e {
                    format!("{resolved} ({e})")
                } else {
                    e.to_string()
                };
                t.push(row(&[text("Target Entity"), text(shown)]));
            }
            t.push(row(&[text("Load Enabled"), text(yes_no(q.load_enabled))]));
            t.push(row(&[
                text("Delete Existing Data"),
                text(yes_no(q.delete_existing_data_on_load)),
            ]));
            if q.is_calculated_entity {
                t.push(row(&[text("Calculated Entity"), text("Yes")]));
            }
            if q.is_linked_entity {
                t.push(row(&[text("Linked Entity"), text("Yes")]));
            }
            if let Some(v) = ne(&q.result_type_name) {
                t.push(row(&[text("Result Type"), text(v)]));
            }
            d.table(&t);
            d.break_para();

            if !q.field_mappings.is_empty() {
                d.heading("Field Mappings", "Heading4");
                let mut ft = Table::new();
                ft.push(header_row(&[
                    text("Destination Field"),
                    text("Source Column"),
                    text("Destination Type"),
                ]));
                let mut fields: Vec<_> = q.field_mappings.iter().collect();
                fields.sort_by(|a, b| {
                    culture_cmp(&a.destination_field_name, &b.destination_field_name)
                });
                for f in fields {
                    ft.push(row(&[
                        text(&f.destination_field_name),
                        text(opt(&f.source_column_name)),
                        text(opt(&f.destination_field_type)),
                    ]));
                }
                d.table(&ft);
                d.break_para();
            }
        }
    }

    // addMCode
    if let Some(m) = ne(&df.mashup_document) {
        d.heading("Power Query M Code", "Heading2");
        d.push(&para(&format!(
            "<w:r><w:rPr><w:rFonts w:ascii=\"Courier New\" w:hAnsi=\"Courier New\"/><w:sz w:val=\"16\"/></w:rPr><w:t xml:space=\"preserve\">{}</w:t></w:r>",
            esc(m)
        )));
        d.break_para();
    }

    // addConnectionOverrides
    if !df.connection_overrides.is_empty() {
        d.heading("Connection Overrides", "Heading2");
        let mut t = Table::new();
        t.push(header_row(&[
            text("Kind"),
            text("Path"),
            text("Provider"),
            text("Environment"),
        ]));
        for c in &df.connection_overrides {
            t.push(row(&[
                text(opt(&c.kind)),
                text(opt(&c.path)),
                text(opt(&c.provider)),
                text(opt(&c.environment_name)),
            ]));
        }
        d.table(&t);
        d.break_para();
    }

    // addRefreshSettings
    if let Some(rs) = &df.refresh_settings {
        d.heading("Refresh Settings", "Heading2");
        let mut t = Table::new();
        t.push(header_row(&[text("Property"), text("Value")]));
        for (label, v) in [
            ("Schedule Type", &rs.schedule_refresh_type),
            ("Refresh Period", &rs.refresh_period),
            ("Time-Based Period", &rs.time_based_refresh_period),
            ("Time Zone", &rs.time_zone_id),
        ] {
            if let Some(v) = ne(v) {
                t.push(row(&[text(label), text(v)]));
            }
        }
        if let Some(v) = ne(&rs.start_date_time).filter(|v| *v != "0001-01-01T00:00:00+00:00") {
            t.push(row(&[text("Start Date/Time"), text(v)]));
        }
        d.table(&t);
        d.break_para();
    }

    // addSettings
    d.heading("Settings", "Heading2");
    let mut t = Table::new();
    t.push(header_row(&[text("Setting"), text("Value")]));
    t.push(row(&[
        text("Fast Combine"),
        text(if df.fast_combine {
            "Enabled"
        } else {
            "Disabled"
        }),
    ]));
    t.push(row(&[
        text("Allow Native Queries"),
        text(yes_no(df.allow_native_queries)),
    ]));
    if let Some(v) = ne(&df.output_file_format) {
        t.push(row(&[text("Output File Format"), text(v)]));
    }
    t.push(row(&[
        text("Skip Auto Type Detection"),
        text(yes_no(df.skip_automatic_type_and_header_detection)),
    ]));
    t.push(row(&[
        text("Disable Auto Anonymous Connection"),
        text(yes_no(df.disable_auto_anonymous_connection_upsert)),
    ]));
    d.table(&t);

    d.save(&folder.join(get_safe_name(&name)))?;
    Ok(())
}
