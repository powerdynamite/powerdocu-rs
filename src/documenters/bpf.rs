//! Port of PowerDocu.BPFDocumenter (Markdown and HTML).

use std::path::{Path, PathBuf};

use anyhow::Result;

use super::writer::{W, md_solution_line, save_page, trow};
use crate::common::charset::get_safe_name;
use crate::common::release::timestamp_with_version;
use crate::context::Context;
use crate::entities::bpf::Bpf;

pub fn bpf_folder(base: &Path, display_name: &str) -> PathBuf {
    let safe = get_safe_name(&format!("\\BPFDoc {display_name}\\"));
    base.join(safe.trim_matches('\\'))
}

fn yes_no(b: bool) -> String {
    if b { "Yes" } else { "No" }.to_string()
}

pub fn write(ctx: &Context, bpf: &Bpf, base: &Path) -> Result<()> {
    let folder = bpf_folder(base, &bpf.display_name());
    let filename = get_safe_name(&bpf.display_name());
    for html in [false, true] {
        if (html && !ctx.config.html()) || (!html && !ctx.config.markdown()) {
            continue;
        }
        let mut w = W::new(html);
        page(ctx, bpf, &mut w);
        save_page(
            w,
            ctx,
            &folder,
            &format!("bpf-{filename}"),
            &format!("Business Process Flow - {}", bpf.display_name()),
            &bpf.display_name(),
            &[
                ("Overview", "#overview"),
                ("Stages", "#stages"),
                ("Stage Details", "#stage-details"),
                ("Properties", "#properties"),
            ],
        )?;
    }
    Ok(())
}

fn page(ctx: &Context, bpf: &Bpf, w: &mut W) {
    let table_name = |s: &Option<String>| match s.as_deref() {
        None | Some("") => s.clone().unwrap_or_default(),
        Some(v) => ctx.table_display_name(v),
    };
    w.h(1, &bpf.display_name(), "overview");
    md_solution_line(w, ctx);
    let mut rows = vec![
        trow(vec!["Name".to_string(), bpf.display_name()]),
        trow(vec![
            "Unique Name".to_string(),
            bpf.unique_name.clone().unwrap_or_default(),
        ]),
        trow(vec![
            "Primary Entity".to_string(),
            table_name(&bpf.primary_entity),
        ]),
        trow(vec!["State".to_string(), bpf.state_label().to_string()]),
        trow(vec![
            "Number of Stages".to_string(),
            bpf.stages.len().to_string(),
        ]),
    ];
    if let Some(d) = bpf.description.as_ref().filter(|d| !d.is_empty()) {
        rows.push(trow(vec!["Description".to_string(), d.clone()]));
    }
    if let Some(v) = bpf.introduced_version.as_ref().filter(|v| !v.is_empty()) {
        rows.push(trow(vec!["Version".to_string(), v.clone()]));
    }
    rows.push(trow(vec![
        "Documentation generated at".to_string(),
        timestamp_with_version(),
    ]));
    w.table(&["Property", "Value"], rows);

    if !bpf.stages.is_empty() {
        w.h(2, "Stages", "stages");
        w.p(&format!(
            "This Business Process Flow has {} stage(s).",
            bpf.stages.len()
        ));
        let rows = bpf
            .stages
            .iter()
            .enumerate()
            .map(|(i, s)| {
                trow(vec![
                    (i + 1).to_string(),
                    s.name.clone().unwrap_or_default(),
                    table_name(&s.entity_name),
                    s.category_label(),
                    s.steps.len().to_string(),
                    s.steps.iter().filter(|x| x.is_required).count().to_string(),
                ])
            })
            .collect();
        w.table(
            &[
                "#",
                "Stage Name",
                "Entity",
                "Category",
                "Steps",
                "Required Fields",
            ],
            rows,
        );

        w.h(2, "Stage Details", "stage-details");
        for (i, s) in bpf.stages.iter().enumerate() {
            w.h(
                3,
                &format!("Stage {}: {}", i + 1, s.name.clone().unwrap_or_default()),
                "",
            );
            let mut info = vec![
                trow(vec!["Entity".to_string(), table_name(&s.entity_name)]),
                trow(vec!["Category".to_string(), s.category_label()]),
            ];
            if let Some(next) = s.next_stage_id.as_ref().filter(|n| !n.is_empty()) {
                let name = bpf
                    .stage_by_id(next)
                    .and_then(|n| n.name.clone())
                    .unwrap_or_else(|| next.clone());
                info.push(trow(vec!["Next Stage".to_string(), name]));
            }
            w.table(&["Property", "Value"], info);
            if !s.steps.is_empty() {
                let mut rows = Vec::new();
                let mut n = 1;
                for step in &s.steps {
                    for c in &step.controls {
                        rows.push(trow(vec![
                            n.to_string(),
                            c.display_name.clone().unwrap_or_default(),
                            c.data_field_name.clone().unwrap_or_default(),
                            yes_no(step.is_required),
                        ]));
                        n += 1;
                    }
                    if step.controls.is_empty() {
                        rows.push(trow(vec![
                            n.to_string(),
                            step.description
                                .clone()
                                .unwrap_or_else(|| "(No control)".into()),
                            String::new(),
                            yes_no(step.is_required),
                        ]));
                        n += 1;
                    }
                }
                w.table(&["#", "Control", "Data Field", "Required"], rows);
            }
            if !s.condition_branches.is_empty() {
                if w.html {
                    w.raw_html("<p><strong>Conditional Branching:</strong></p>");
                } else {
                    w.md.p_spans(vec![crate::doc::Inline::Bold(
                        "Conditional Branching:".into(),
                    )]);
                }
                let rows = s
                    .condition_branches
                    .iter()
                    .map(|b| {
                        let target = b
                            .target_stage_id
                            .as_deref()
                            .and_then(|t| bpf.stage_by_id(t))
                            .and_then(|t| t.name.clone())
                            .or_else(|| b.target_stage_id.clone())
                            .unwrap_or_default();
                        trow(vec![
                            b.description
                                .clone()
                                .filter(|d| !d.is_empty())
                                .unwrap_or_else(|| "(Default)".into()),
                            target,
                        ])
                    })
                    .collect();
                w.table(&["Condition", "Target Stage"], rows);
            }
        }
    }

    w.h(2, "Properties", "properties");
    let mut rows = vec![
        trow(vec!["ID".to_string(), bpf.id.clone()]),
        trow(vec![
            "Unique Name".to_string(),
            bpf.unique_name.clone().unwrap_or_default(),
        ]),
        trow(vec![
            "Primary Entity".to_string(),
            bpf.primary_entity.clone().unwrap_or_default(),
        ]),
        trow(vec![
            "Business Process Type".to_string(),
            bpf.business_process_type.to_string(),
        ]),
        trow(vec!["State".to_string(), bpf.state_label().to_string()]),
        trow(vec![
            "Trigger On Create".to_string(),
            yes_no(bpf.trigger_on_create),
        ]),
        trow(vec![
            "Is Customizable".to_string(),
            yes_no(bpf.is_customizable),
        ]),
    ];
    if let Some(v) = bpf.introduced_version.as_ref().filter(|v| !v.is_empty()) {
        rows.push(trow(vec!["Introduced Version".to_string(), v.clone()]));
    }
    w.table(&["Property", "Value"], rows);
}
