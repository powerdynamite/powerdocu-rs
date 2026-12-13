//! Port of ClassicWorkflowWordDocBuilder.

use anyhow::Result;

use crate::common::release::timestamp_with_version;
use crate::documenters::classic_workflow::{
    Content, count_all, count_conditions, inputs_label, step_name,
};
use crate::docx::{
    CELL_HEADER_BACKGROUND, Docx, Table, header_row, merged_row, para, png_size, row, run, text,
};
use crate::entities::classic_workflow::{ConditionExpression, Step, StepType};

fn ne(s: &Option<String>) -> Option<&str> {
    s.as_deref().filter(|s| !s.is_empty())
}

fn yes_no(b: bool) -> &'static str {
    if b { "Yes" } else { "No" }
}

pub fn write(c: &Content) -> Result<()> {
    let wf = c.wf;
    let mut d = super::new_doc(c.ctx);
    let primary = c.table_display_name(wf.primary_entity.as_deref());

    // addOverview
    d.heading(&wf.display_name(), "Heading1");
    d.empty_para();
    let mut t = Table::new();
    t.push(row(&[text("Name"), text(wf.display_name())]));
    t.push(row(&[text("Primary Table"), text(&primary)]));
    t.push(row(&[text("Category"), text(wf.category_label())]));
    t.push(row(&[text("Mode"), text(wf.mode_label())]));
    t.push(row(&[text("Scope"), text(wf.scope_label())]));
    t.push(row(&[text("Run As"), text(wf.run_as_label())]));
    t.push(row(&[text("Trigger"), text(wf.trigger_description())]));
    t.push(row(&[text("On-Demand"), text(yes_no(wf.on_demand))]));
    t.push(row(&[text("State"), text(wf.state_label())]));
    t.push(row(&[
        text("Is Customizable"),
        text(yes_no(wf.is_customizable)),
    ]));
    if !wf.id.is_empty() {
        t.push(row(&[text("ID"), text(&wf.id)]));
    }
    if let Some(v) = ne(&wf.owner_id) {
        t.push(row(&[text("Owner"), text(v)]));
    }
    if let Some(v) = ne(&wf.description) {
        t.push(row(&[text("Description"), text(v)]));
    }
    if let Some(v) = ne(&wf.introduced_version) {
        t.push(row(&[text("Version"), text(v)]));
    }
    t.push(row(&[
        text("Number of Actions"),
        text(count_all(&wf.steps).to_string()),
    ]));
    t.push(row(&[
        text("Number of Conditions"),
        text(count_conditions(&wf.steps).to_string()),
    ]));
    t.push(row(&[
        text("Documentation generated at"),
        text(timestamp_with_version()),
    ]));
    d.table(&t);
    d.break_para();

    // addTriggerInfo
    d.heading("Trigger", "Heading2");
    d.empty_para();
    let mut t = Table::new();
    t.push(row(&[text("Primary Table"), text(&primary)]));
    t.push(row(&[text("Mode"), text(wf.mode_label())]));
    t.push(row(&[text("Scope"), text(wf.scope_label())]));
    d.table(&t);
    d.break_para();
    d.heading("Trigger Type", "Heading3");
    if wf.on_demand {
        d.text_para("• On-Demand");
    }
    if wf.trigger_on_create {
        d.text_para("• Record Created");
    }
    if wf.trigger_on_delete {
        d.text_para("• Record Deleted");
    }
    let update = ne(&wf.trigger_on_update_attribute_list);
    if let Some(list) = update {
        d.text_para("• Record Updated");
        for f in list.split(',') {
            let f = f.trim();
            if !f.is_empty() {
                d.text_para(&format!("    ◦ {}", c.field_display_name(f)));
            }
        }
    }
    if !wf.on_demand && !wf.trigger_on_create && !wf.trigger_on_delete && update.is_none() {
        d.text_para("• None");
    }
    d.break_para();

    // addWorkflowDiagram
    let png_path = c.folder.join("workflow.png");
    if let Ok(png) = std::fs::read(&png_path) {
        d.heading("Workflow Diagram", "Heading2");
        d.text_para(
            "The following diagram shows the flow of the workflow including condition branches.",
        );
        let (w, h) = png_size(&png)
            .map(|(w, h)| (w as i64, h as i64))
            .unwrap_or((1, 1));
        let img = match std::fs::read(c.folder.join("workflow.svg")) {
            Ok(svg) => d.svg_and_png(svg, png, w, h),
            Err(_) => {
                let id = d.add_image(png, "png");
                d.image(&id, w, h)
            }
        };
        d.push(&para(&run(&img)));
        d.break_para();
    }

    // addStepsOverview
    if !wf.steps.is_empty() {
        d.heading("Steps", "Heading2");
        d.text_para(&format!(
            "This workflow has {} step(s).",
            count_all(&wf.steps)
        ));
        let mut t = Table::new();
        t.push(header_row(&[
            text("#"),
            text("Step Name"),
            text("Step Type"),
            text("Target Table"),
            text("Condition"),
        ]));
        let mut n = 1;
        steps_to_table(c, &mut t, &wf.steps, &mut n, "");
        d.table(&t);
        d.break_para();
    }

    // addActionDetails
    if !wf.steps.is_empty() {
        d.heading("Actions", "Heading2");
        d.text_para(&format!(
            "There are a total of {} action(s) in this workflow:",
            count_all(&wf.steps)
        ));
        action_details(c, &mut d, &wf.steps, 3);
    }

    // addTableRelationships
    if !wf.table_references.is_empty() {
        d.heading("Table Relationships", "Heading2");
        d.text_para(&format!(
            "This workflow references {} table relationship(s).",
            wf.table_references.len()
        ));
        let mut t = Table::new();
        t.push(header_row(&[
            text("Table Display Name"),
            text("Table Logical Name"),
            text("Reference Type"),
        ]));
        for r in &wf.table_references {
            t.push(row(&[
                text(c.table_display_name(Some(&r.table_logical_name))),
                text(&r.table_logical_name),
                text(r.reference_type.name()),
            ]));
        }
        d.table(&t);
        d.break_para();
    }

    d.save(&c.folder.join(&c.filename))?;
    Ok(())
}

fn steps_to_table(c: &Content, t: &mut Table, steps: &[Step], n: &mut usize, prefix: &str) {
    for s in steps {
        let target = match ne(&s.target_entity) {
            Some(e) => c.table_display_name(Some(e)),
            None => String::new(),
        };
        t.push(row(&[
            text(format!("{prefix}{n}")),
            text(s.name.clone().unwrap_or_default()),
            text(s.step_type_label()),
            text(target),
            text(s.condition_description.clone().unwrap_or_default()),
        ]));
        *n += 1;
        if !s.child_steps.is_empty() {
            let mut child = 1;
            let child_prefix = format!("{prefix}{}.", *n - 1);
            steps_to_table(c, t, &s.child_steps, &mut child, &child_prefix);
        }
    }
}

fn header(t: &mut Table, s: &str) {
    t.push(merged_row(&text(s), 2, CELL_HEADER_BACKGROUND));
}

fn action_details(c: &Content, d: &mut Docx, steps: &[Step], level: usize) {
    let style = if level <= 3 {
        format!("Heading{level}")
    } else {
        "Heading3".to_string()
    };
    let nav: Vec<&Step> = steps
        .iter()
        .filter(|s| s.step_type != StepType::ConditionBranch)
        .collect();
    for s in steps {
        if s.step_type == StepType::ConditionBranch {
            if !s.child_steps.is_empty() {
                action_details(c, d, &s.child_steps, level);
            }
            continue;
        }
        let idx = nav.iter().position(|x| std::ptr::eq(*x, s));
        let prev = idx.filter(|&i| i > 0).map(|i| nav[i - 1]);
        let next = idx.and_then(|i| nav.get(i + 1).copied());

        d.heading(&step_name(s), &style);
        let mut t = Table::new();
        t.push(row(&[
            text("Name"),
            text(s.name.clone().unwrap_or_default()),
        ]));
        t.push(row(&[text("Type"), text(s.step_type_label())]));
        if let Some(v) = ne(&s.step_description) {
            t.push(row(&[text("Description"), text(v)]));
        }
        if let Some(v) = ne(&s.target_entity) {
            t.push(row(&[
                text("Target Table"),
                text(c.table_display_name(Some(v))),
            ]));
        }
        for (label, v) in [
            ("Custom Activity", &s.custom_activity_name),
            ("Class", &s.custom_activity_class),
            ("Assembly", &s.custom_activity_assembly),
            ("Friendly Name", &s.custom_activity_friendly_name),
            ("Description", &s.custom_activity_description),
            ("Group", &s.custom_activity_group_name),
        ] {
            if let Some(v) = ne(v) {
                t.push(row(&[text(label), text(v)]));
            }
        }
        if let Some(tree) = &s.condition_tree {
            header(&mut t, "Condition");
            condition_tree(&mut t, tree, 0);
        } else if let Some(v) = ne(&s.condition_description) {
            header(&mut t, "Condition");
            t.push(row(&[text("Expression"), text(v)]));
        }
        if !s.fields.is_empty() {
            header(&mut t, inputs_label(s.step_type));
            for f in &s.fields {
                t.push(row(&[text(&f.field_name), text(&f.value)]));
            }
        }
        if !s.child_steps.is_empty() {
            if matches!(s.step_type, StepType::CheckCondition | StepType::Wait) {
                for b in &s.child_steps {
                    if b.step_type != StepType::ConditionBranch {
                        continue;
                    }
                    let label = b.name.clone().unwrap_or_else(|| "Condition Branch".into());
                    header(&mut t, &label);
                    if let Some(tree) = &b.condition_tree {
                        condition_tree(&mut t, tree, 0);
                    } else if let Some(v) = ne(&b.condition_description)
                        && label != "Otherwise (Default)"
                    {
                        t.push(row(&[text("Expression"), text(v)]));
                    }
                    for ch in &b.child_steps {
                        t.push(row(&[
                            text(ch.step_type_label()),
                            text(ch.name.clone().unwrap_or_default()),
                        ]));
                    }
                }
            } else {
                header(&mut t, "Subactions");
                for ch in &s.child_steps {
                    t.push(row(&[
                        text(ch.step_type_label()),
                        text(ch.name.clone().unwrap_or_default()),
                    ]));
                }
            }
        }
        if let Some(p) = prev {
            header(&mut t, "Previous Action(s)");
            t.push(row(&[
                text(p.step_type_label()),
                text(p.name.clone().unwrap_or_default()),
            ]));
        }
        if let Some(n) = next {
            header(&mut t, "Next Action(s)");
            t.push(row(&[
                text(n.step_type_label()),
                text(n.name.clone().unwrap_or_default()),
            ]));
        }
        d.table(&t);
        d.break_para();
        if !s.child_steps.is_empty() {
            action_details(c, d, &s.child_steps, level + 1);
        }
    }
}

/// RenderConditionTreeToWordTable
fn condition_tree(t: &mut Table, e: &ConditionExpression, depth: usize) {
    let indent = " ".repeat(depth * 2);
    if e.is_leaf() {
        let mut field = e.field.clone().unwrap_or_default();
        let mut entity = String::new();
        if let Some(i) = field.find(" on ") {
            entity = field[i + 4..].to_string();
            field.truncate(i);
        }
        let value = match ne(&e.value) {
            Some(v) => format!(" {v}"),
            None => String::new(),
        };
        let line = format!(
            "{entity} → {field} {}{value}",
            e.operator.clone().unwrap_or_default()
        );
        t.push(row(&[text(format!("{indent}  ")), text(line)]));
    } else {
        for ch in &e.children {
            if ch.is_group() {
                t.push(row(&[
                    text(format!(
                        "{indent}▼ {}",
                        ch.logical_operator.clone().unwrap_or_default()
                    )),
                    text(""),
                ]));
                condition_tree(t, ch, depth + 1);
            } else {
                condition_tree(t, ch, depth);
            }
        }
    }
}
