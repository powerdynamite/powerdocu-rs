//! Port of DesktopFlowWordDocBuilder. (Connectors, environment variables and
//! the engine version are never filled in PowerDocu's parser, so their
//! sections are left out here too.)

use std::path::Path;

use anyhow::Result;

use crate::common::charset::get_safe_name;
use crate::common::release::timestamp_with_version;
use crate::context::Context;
use crate::documenters::desktop_flow::desktop_flow_folder;
use crate::docx::{Docx, Table, header_row, para, png_size, row, run, text};
use crate::entities::desktop_flow::{ActionStep, ControlFlowBlock, DesktopFlow, Variable};
use crate::entities::table::culture_cmp;

/// The PNG diagram, at most 600 px wide.
fn diagram(d: &mut Docx, file: &Path) -> bool {
    let Ok(data) = std::fs::read(file) else {
        return false;
    };
    if let Some((w, h)) = png_size(&data) {
        let (w, h) = (w as i64, h as i64);
        let used = w.min(600);
        let id = d.add_image(data, "png");
        let img = d.image(&id, used, if w > 0 { used * h / w } else { h });
        d.push(&para(&run(&img)));
    }
    true
}

fn steps_table(d: &mut Docx, steps: &[ActionStep]) {
    let mut sorted: Vec<&ActionStep> = steps.iter().collect();
    sorted.sort_by_key(|s| s.order);
    let mut t = Table::new();
    t.push(header_row(&[
        text("#"),
        text("Module"),
        text("Action"),
        text("Parameters"),
        text("Output Variables"),
    ]));
    for s in sorted {
        let params = s
            .parameters
            .iter()
            .map(|(k, v)| format!("{k}: {v}"))
            .collect::<Vec<_>>()
            .join(", ");
        t.push(row(&[
            text(s.order.to_string()),
            text(&s.module_name),
            text(&s.full_action_name),
            text(params),
            text(s.output_variables.join(", ")),
        ]));
    }
    d.table(&t);
    d.break_para();
}

fn yes_blank(b: bool) -> &'static str {
    if b { "Yes" } else { "" }
}

fn variables_table(d: &mut Docx, vars: &[Variable]) {
    let mut sorted: Vec<&Variable> = vars.iter().collect();
    sorted.sort_by(|a, b| culture_cmp(&a.name, &b.name));
    let mut t = Table::new();
    t.push(header_row(&[
        text("Name"),
        text("Type"),
        text("Input"),
        text("Output"),
        text("Sensitive"),
        text("Initial Value"),
    ]));
    for v in sorted {
        t.push(row(&[
            text(&v.name),
            text(v.var_type.clone().unwrap_or_default()),
            text(yes_blank(v.is_input)),
            text(yes_blank(v.is_output)),
            text(yes_blank(v.is_sensitive)),
            text(v.initial_value.clone().unwrap_or_default()),
        ]));
    }
    d.table(&t);
    d.break_para();
}

fn blocks_table(d: &mut Docx, blocks: &[ControlFlowBlock]) {
    let mut t = Table::new();
    t.push(header_row(&[
        text("Type"),
        text("Condition"),
        text("Line"),
        text("Nesting Level"),
    ]));
    for b in blocks {
        t.push(row(&[
            text(&b.block_type),
            text(b.condition.clone().unwrap_or_default()),
            text(b.start_line.to_string()),
            text(b.nesting_level.to_string()),
        ]));
    }
    d.table(&t);
    d.break_para();
}

pub fn write(ctx: &Context, f: &DesktopFlow, base: &Path) -> Result<()> {
    let name = f.display_name();
    let folder = desktop_flow_folder(base, &name);
    let mut d = super::new_doc(ctx);

    // addOverview
    d.heading(&name, "Heading1");
    d.empty_para();
    let mut t = Table::new();
    t.push(row(&[text("Name"), text(&name)]));
    t.push(row(&[text("State"), text(f.state_label())]));
    t.push(row(&[
        text("Action Steps"),
        text(f.action_steps.len().to_string()),
    ]));
    t.push(row(&[
        text("Variables"),
        text(f.variables.len().to_string()),
    ]));
    t.push(row(&[
        text("Modules Used"),
        text(f.modules.len().to_string()),
    ]));
    if !f.subflows.is_empty() {
        t.push(row(&[text("Subflows"), text(f.subflows.len().to_string())]));
    }
    if f.power_fx_enabled {
        let v = match f.power_fx_version.as_deref().filter(|v| !v.is_empty()) {
            Some(v) => format!("Enabled (v{v})"),
            None => "Enabled".into(),
        };
        t.push(row(&[text("Power Fx"), text(v)]));
    }
    if let Some(v) = f.description.as_ref().filter(|v| !v.is_empty()) {
        t.push(row(&[text("Description"), text(v)]));
    }
    t.push(row(&[
        text("Documentation generated at"),
        text(timestamp_with_version()),
    ]));
    d.table(&t);
    d.break_para();

    // addFlowDiagram
    let png = folder.join("desktopflow-detailed.png");
    if png.exists() {
        d.heading("Flow Diagram", "Heading2");
        diagram(&mut d, &png);
        d.break_para();
    }

    // addActionSteps
    d.heading("Action Steps", "Heading2");
    if f.action_steps.is_empty() {
        d.text_para("No action steps found.");
    } else {
        d.text_para(&format!(
            "This Desktop Flow has {} action step(s).",
            f.action_steps.len()
        ));
        steps_table(&mut d, &f.action_steps);
    }

    // addVariables
    d.heading("Variables", "Heading2");
    if f.variables.is_empty() {
        d.text_para("No variables found.");
    } else {
        d.text_para(&format!(
            "This Desktop Flow has {} variable(s).",
            f.variables.len()
        ));
        variables_table(&mut d, &f.variables);
    }

    // addControlFlow
    if !f.control_flow_blocks.is_empty() {
        d.heading("Control Flow", "Heading2");
        d.text_para(&format!(
            "This Desktop Flow has {} control flow block(s).",
            f.control_flow_blocks.len()
        ));
        blocks_table(&mut d, &f.control_flow_blocks);
    }

    // addSubflows
    if !f.subflows.is_empty() {
        d.heading("Subflows", "Heading2");
        d.text_para(&format!(
            "This Desktop Flow has {} subflow(s).",
            f.subflows.len()
        ));
        d.break_para();
        for sf in &f.subflows {
            d.heading(
                &format!("{}{}", sf.name, if sf.is_global { " (Global)" } else { "" }),
                "Heading3",
            );
            let png = folder.join(format!(
                "desktopflow-subflow-{}-detailed.png",
                get_safe_name(&sf.name)
            ));
            if png.exists() {
                diagram(&mut d, &png);
                d.break_para();
            }
            if !sf.action_steps.is_empty() {
                d.text_para(&format!("{} action step(s).", sf.action_steps.len()));
                steps_table(&mut d, &sf.action_steps);
            }
            if !sf.variables.is_empty() {
                d.text_para(&format!("{} variable(s).", sf.variables.len()));
                variables_table(&mut d, &sf.variables);
            }
            if !sf.control_flow_blocks.is_empty() {
                d.text_para(&format!(
                    "{} control flow block(s).",
                    sf.control_flow_blocks.len()
                ));
                blocks_table(&mut d, &sf.control_flow_blocks);
            }
        }
    }

    // addModules
    d.heading("Modules", "Heading2");
    if f.modules.is_empty() {
        d.text_para("No modules referenced.");
    } else {
        d.text_para(&format!(
            "This Desktop Flow references {} module(s).",
            f.modules.len()
        ));
        let mut mods: Vec<_> = f.modules.iter().collect();
        mods.sort_by(|a, b| culture_cmp(&a.name, &b.name));
        let mut t = Table::new();
        t.push(header_row(&[
            text("Module"),
            text("Assembly"),
            text("Version"),
            text("Actions Used"),
        ]));
        for m in mods {
            let n = f
                .action_steps
                .iter()
                .filter(|a| a.module_name == m.name)
                .count();
            t.push(row(&[
                text(&m.name),
                text(&m.assembly_name),
                text(&m.version),
                text(n.to_string()),
            ]));
        }
        d.table(&t);
        d.break_para();
    }

    // addProperties
    d.heading("Properties", "Heading2");
    let mut t = Table::new();
    t.push(header_row(&[text("Property"), text("Value")]));
    t.push(row(&[text("ID"), text(&f.id)]));
    t.push(row(&[
        text("Schema Version"),
        text(f.schema_version.clone().unwrap_or_default()),
    ]));
    t.push(row(&[
        text("UI Flow Type"),
        text(f.ui_flow_type.to_string()),
    ]));
    t.push(row(&[text("State"), text(f.state_label())]));
    t.push(row(&[
        text("Is Customizable"),
        text(if f.is_customizable { "Yes" } else { "No" }),
    ]));
    if let Some(v) = f.introduced_version.as_ref().filter(|v| !v.is_empty()) {
        t.push(row(&[text("Introduced Version"), text(v)]));
    }
    if f.power_fx_enabled {
        t.push(row(&[
            text("Power Fx Version"),
            text(f.power_fx_version.clone().unwrap_or_default()),
        ]));
    }
    d.table(&t);

    d.save(&folder.join(get_safe_name(&name)))?;
    Ok(())
}
