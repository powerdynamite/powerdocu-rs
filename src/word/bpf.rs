//! Port of BPFWordDocBuilder.

use std::path::Path;

use anyhow::Result;

use crate::common::charset::get_safe_name;
use crate::common::release::timestamp_with_version;
use crate::context::Context;
use crate::documenters::bpf::bpf_folder;
use crate::docx::{Table, header_row, row, text};
use crate::entities::bpf::Bpf;

fn yes_no(b: bool) -> &'static str {
    if b { "Yes" } else { "No" }
}

pub fn write(ctx: &Context, bpf: &Bpf, base: &Path) -> Result<()> {
    let folder = bpf_folder(base, &bpf.display_name());
    let table_name = |s: &Option<String>| match s.as_deref() {
        None | Some("") => s.clone().unwrap_or_default(),
        Some(v) => ctx.table_display_name(v),
    };
    let opt = |s: &Option<String>| s.clone().unwrap_or_default();
    let mut d = super::new_doc(ctx);

    // addOverview
    d.heading(&bpf.display_name(), "Heading1");
    d.empty_para();
    let mut t = Table::new();
    t.push(row(&[text("Name"), text(bpf.display_name())]));
    t.push(row(&[text("Unique Name"), text(opt(&bpf.unique_name))]));
    t.push(row(&[
        text("Primary Entity"),
        text(table_name(&bpf.primary_entity)),
    ]));
    t.push(row(&[text("State"), text(bpf.state_label())]));
    t.push(row(&[
        text("Number of Stages"),
        text(bpf.stages.len().to_string()),
    ]));
    if let Some(v) = bpf.description.as_ref().filter(|v| !v.is_empty()) {
        t.push(row(&[text("Description"), text(v)]));
    }
    if let Some(v) = bpf.introduced_version.as_ref().filter(|v| !v.is_empty()) {
        t.push(row(&[text("Version"), text(v)]));
    }
    t.push(row(&[
        text("Documentation generated at"),
        text(timestamp_with_version()),
    ]));
    d.table(&t);
    d.break_para();

    if !bpf.stages.is_empty() {
        // addStagesOverview
        d.heading("Stages", "Heading2");
        d.text_para(&format!(
            "This Business Process Flow has {} stage(s).",
            bpf.stages.len()
        ));
        let mut t = Table::new();
        t.push(header_row(&[
            text("#"),
            text("Stage Name"),
            text("Entity"),
            text("Category"),
            text("Steps"),
            text("Required Fields"),
        ]));
        for (i, s) in bpf.stages.iter().enumerate() {
            let required = s.steps.iter().filter(|x| x.is_required).count();
            t.push(row(&[
                text((i + 1).to_string()),
                text(opt(&s.name)),
                text(table_name(&s.entity_name)),
                text(s.category_label()),
                text(s.steps.len().to_string()),
                text(required.to_string()),
            ]));
        }
        d.table(&t);
        d.break_para();

        // addStageDetails
        d.heading("Stage Details", "Heading2");
        for (i, s) in bpf.stages.iter().enumerate() {
            d.heading(&format!("Stage {}: {}", i + 1, opt(&s.name)), "Heading3");
            let mut info = Table::new();
            info.push(row(&[text("Entity"), text(table_name(&s.entity_name))]));
            info.push(row(&[text("Category"), text(s.category_label())]));
            if let Some(next) = s.next_stage_id.as_ref().filter(|n| !n.is_empty()) {
                let name = bpf
                    .stages
                    .iter()
                    .find(|x| x.stage_id.as_deref() == Some(next.as_str()))
                    .and_then(|x| x.name.clone())
                    .unwrap_or_else(|| next.clone());
                info.push(row(&[text("Next Stage"), text(name)]));
            }
            d.table(&info);
            d.break_para();

            if !s.steps.is_empty() {
                let mut st = Table::new();
                st.push(header_row(&[
                    text("#"),
                    text("Control"),
                    text("Data Field"),
                    text("Required"),
                ]));
                let mut n = 1;
                for step in &s.steps {
                    for c in &step.controls {
                        st.push(row(&[
                            text(n.to_string()),
                            text(opt(&c.display_name)),
                            text(opt(&c.data_field_name)),
                            text(yes_no(step.is_required)),
                        ]));
                        n += 1;
                    }
                    if step.controls.is_empty() {
                        st.push(row(&[
                            text(n.to_string()),
                            text(
                                step.description
                                    .clone()
                                    .unwrap_or_else(|| "(No control)".into()),
                            ),
                            text(""),
                            text(yes_no(step.is_required)),
                        ]));
                        n += 1;
                    }
                }
                d.table(&st);
                d.break_para();
            }

            if !s.condition_branches.is_empty() {
                d.text_para("Conditional Branching:");
                let mut bt = Table::new();
                bt.push(header_row(&[text("Condition"), text("Target Stage")]));
                for b in &s.condition_branches {
                    let target = bpf
                        .stages
                        .iter()
                        .find(|x| x.stage_id.is_some() && x.stage_id == b.target_stage_id)
                        .and_then(|x| x.name.clone())
                        .or_else(|| b.target_stage_id.clone())
                        .unwrap_or_default();
                    bt.push(row(&[
                        text(
                            b.description
                                .clone()
                                .filter(|d| !d.is_empty())
                                .unwrap_or_else(|| "(Default)".into()),
                        ),
                        text(target),
                    ]));
                }
                d.table(&bt);
                d.break_para();
            }
        }
    }

    // addProperties
    d.heading("Properties", "Heading2");
    let mut t = Table::new();
    t.push(header_row(&[text("Property"), text("Value")]));
    t.push(row(&[text("ID"), text(&bpf.id)]));
    t.push(row(&[text("Unique Name"), text(opt(&bpf.unique_name))]));
    t.push(row(&[
        text("Primary Entity"),
        text(opt(&bpf.primary_entity)),
    ]));
    t.push(row(&[
        text("Business Process Type"),
        text(bpf.business_process_type.to_string()),
    ]));
    t.push(row(&[text("State"), text(bpf.state_label())]));
    t.push(row(&[
        text("Trigger On Create"),
        text(yes_no(bpf.trigger_on_create)),
    ]));
    t.push(row(&[
        text("Is Customizable"),
        text(yes_no(bpf.is_customizable)),
    ]));
    if let Some(v) = bpf.introduced_version.as_ref().filter(|v| !v.is_empty()) {
        t.push(row(&[text("Introduced Version"), text(v)]));
    }
    d.table(&t);

    d.save(&folder.join(get_safe_name(&bpf.display_name())))?;
    Ok(())
}
