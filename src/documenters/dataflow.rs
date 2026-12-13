//! Port of PowerDocu.DataflowDocumenter (Markdown and HTML).

use std::path::{Path, PathBuf};

use anyhow::Result;

use super::writer::{W, md_solution_line, save_page, trow};
use crate::common::charset::get_safe_name;
use crate::common::release::timestamp_with_version;
use crate::context::Context;
use crate::doc::html::encode;
use crate::entities::dataflow::Dataflow;
use crate::entities::table::culture_cmp;

pub fn dataflow_folder(base: &Path, display_name: &str) -> PathBuf {
    let safe = get_safe_name(&format!("\\DataflowDoc {display_name}\\"));
    base.join(safe.trim_matches('\\'))
}

fn yes_no(b: bool) -> String {
    if b { "Yes" } else { "No" }.to_string()
}

fn nonempty(s: &Option<String>) -> Option<&str> {
    s.as_deref().filter(|s| !s.is_empty())
}

pub fn write(ctx: &Context, df: &Dataflow, base: &Path) -> Result<()> {
    let name = df.display_name();
    let folder = dataflow_folder(base, &name);
    let filename = get_safe_name(&name);
    for html in [false, true] {
        if (html && !ctx.config.html()) || (!html && !ctx.config.markdown()) {
            continue;
        }
        let mut w = W::new(html);
        page(ctx, df, &mut w);
        let mut nav: Vec<(String, String)> = vec![
            ("Overview".into(), "#overview".into()),
            ("Metadata".into(), "#metadata".into()),
        ];
        if !df.queries.is_empty() {
            nav.push(("Queries".into(), "#queries".into()));
            for q in &df.queries {
                let label = q
                    .query_name
                    .clone()
                    .or_else(|| q.entity_name.clone())
                    .unwrap_or_else(|| "Query".into());
                nav.push((
                    format!("  {label}"),
                    format!(
                        "#query-{}",
                        q.query_id.clone().unwrap_or_default().to_lowercase()
                    ),
                ));
            }
        }
        if nonempty(&df.mashup_document).is_some() {
            nav.push(("M Code".into(), "#mcode".into()));
        }
        if !df.connection_overrides.is_empty() {
            nav.push(("Connections".into(), "#connections".into()));
        }
        if df.refresh_settings.is_some() {
            nav.push(("Refresh Settings".into(), "#refresh-settings".into()));
        }
        nav.push(("Settings".into(), "#settings".into()));
        let nav_ref: Vec<(&str, &str)> =
            nav.iter().map(|(a, b)| (a.as_str(), b.as_str())).collect();
        save_page(
            w,
            ctx,
            &folder,
            &format!("dataflow-{filename}"),
            &format!("Dataflow - {name}"),
            &name,
            &nav_ref,
        )?;
    }
    Ok(())
}

/// A Property/Value table. Markdown leaves out a table with no rows; HTML
/// always writes it (as PowerDocu does).
fn kv_table(w: &mut W, headers: [&str; 2], rows: Vec<(&str, String)>) {
    if rows.is_empty() && !w.html {
        return;
    }
    let rows = rows
        .into_iter()
        .map(|(k, v)| trow(vec![k.to_string(), v]))
        .collect();
    w.table(&headers, rows);
}

fn page(ctx: &Context, df: &Dataflow, w: &mut W) {
    let name = df.display_name();
    w.h(1, &name, "overview");
    md_solution_line(w, ctx);
    kv_table(
        w,
        ["Property", "Value"],
        vec![
            ("Name", name.clone()),
            ("Dataflow ID", df.dataflow_id.clone().unwrap_or_default()),
            (
                "Original Dataflow ID",
                df.original_dataflow_id.clone().unwrap_or_default(),
            ),
            ("State", df.state_label().into()),
            ("Status", df.status_label().into()),
            ("Is Customizable", yes_no(df.is_customizable)),
            ("Queries", df.queries.len().to_string()),
            ("Documentation generated at", timestamp_with_version()),
        ],
    );

    // Metadata
    w.h(2, "Metadata", "metadata");
    let mut rows = Vec::new();
    for (k, v) in [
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
        if let Some(v) = nonempty(v) {
            rows.push((k, v.to_string()));
        }
    }
    kv_table(w, ["Property", "Value"], rows);

    // Queries
    if !df.queries.is_empty() {
        w.h(2, "Queries", "queries");
        w.p(&format!(
            "This Dataflow has {} query/queries.",
            df.queries.len()
        ));
        for q in &df.queries {
            let title = q
                .entity_name
                .clone()
                .or_else(|| q.query_name.clone())
                .unwrap_or_else(|| "Query".into());
            w.h(
                3,
                &title,
                &format!(
                    "query-{}",
                    q.query_id.clone().unwrap_or_default().to_lowercase()
                ),
            );
            let mut rows = Vec::new();
            if let Some(v) = nonempty(&q.query_name) {
                rows.push(("Query Name", v.to_string()));
            }
            if let Some(v) = nonempty(&q.query_id) {
                rows.push(("Query ID", v.to_string()));
            }
            if let Some(e) = nonempty(&q.entity_name) {
                let resolved = ctx.table_display_name(e);
                let shown = if resolved != e {
                    format!("{resolved} ({e})")
                } else {
                    e.to_string()
                };
                rows.push(("Target Entity", shown));
            }
            rows.push(("Load Enabled", yes_no(q.load_enabled)));
            rows.push((
                "Delete Existing Data",
                yes_no(q.delete_existing_data_on_load),
            ));
            if q.is_calculated_entity {
                rows.push(("Calculated Entity", "Yes".into()));
            }
            if q.is_linked_entity {
                rows.push(("Linked Entity", "Yes".into()));
            }
            if let Some(v) = nonempty(&q.result_type_name) {
                rows.push(("Result Type", v.to_string()));
            }
            kv_table(w, ["Property", "Value"], rows);

            if !q.field_mappings.is_empty() {
                w.h(4, "Field Mappings", "");
                let mut fields: Vec<_> = q.field_mappings.iter().collect();
                // OrderBy (culture, stable)
                fields.sort_by(|a, b| {
                    culture_cmp(&a.destination_field_name, &b.destination_field_name)
                });
                let rows = fields
                    .iter()
                    .map(|f| {
                        trow(vec![
                            f.destination_field_name.clone(),
                            f.source_column_name.clone().unwrap_or_default(),
                            f.destination_field_type.clone().unwrap_or_default(),
                        ])
                    })
                    .collect();
                w.table(
                    &["Destination Field", "Source Column", "Destination Type"],
                    rows,
                );
            }
        }
    }

    // M code
    if let Some(m) = nonempty(&df.mashup_document) {
        w.h(2, "Power Query M Code", "mcode");
        if w.html {
            w.raw_html(&format!("<pre><code>{}</code></pre>", encode(m)));
        } else {
            w.md.raw(format!("```\n{m}\n```"), String::new());
        }
    }

    // Connection overrides
    if !df.connection_overrides.is_empty() {
        w.h(2, "Connection Overrides", "connections");
        let rows = df
            .connection_overrides
            .iter()
            .map(|c| {
                trow(vec![
                    c.kind.clone().unwrap_or_default(),
                    c.path.clone().unwrap_or_default(),
                    c.provider.clone().unwrap_or_default(),
                    c.environment_name.clone().unwrap_or_default(),
                ])
            })
            .collect();
        w.table(&["Kind", "Path", "Provider", "Environment"], rows);
    }

    // Refresh settings
    if let Some(rs) = &df.refresh_settings {
        w.h(2, "Refresh Settings", "refresh-settings");
        let mut rows = Vec::new();
        for (k, v) in [
            ("Schedule Type", &rs.schedule_refresh_type),
            ("Refresh Period", &rs.refresh_period),
            ("Time-Based Period", &rs.time_based_refresh_period),
            ("Time Zone", &rs.time_zone_id),
        ] {
            if let Some(v) = nonempty(v) {
                rows.push((k, v.to_string()));
            }
        }
        if let Some(v) = nonempty(&rs.start_date_time).filter(|v| *v != "0001-01-01T00:00:00+00:00")
        {
            rows.push(("Start Date/Time", v.to_string()));
        }
        kv_table(w, ["Property", "Value"], rows);
    }

    // Settings
    w.h(2, "Settings", "settings");
    let mut rows = vec![
        (
            "Fast Combine",
            if df.fast_combine {
                "Enabled"
            } else {
                "Disabled"
            }
            .to_string(),
        ),
        ("Allow Native Queries", yes_no(df.allow_native_queries)),
        (
            "Skip Auto Type Detection",
            yes_no(df.skip_automatic_type_and_header_detection),
        ),
        (
            "Disable Auto Anonymous Connection",
            yes_no(df.disable_auto_anonymous_connection_upsert),
        ),
    ];
    if let Some(v) = nonempty(&df.output_file_format) {
        rows.insert(2, ("Output File Format", v.to_string()));
    }
    kv_table(w, ["Setting", "Value"], rows);
}
