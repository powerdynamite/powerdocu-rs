//! Port of FlowWordDocBuilder.

use anyhow::Result;

use crate::common::connectors;
use crate::documenters::expr_html::sort_key;
use crate::documenters::flow::Content;
use crate::docx::{
    CELL_HEADER_BACKGROUND, Docx, E, Table, anchor_link, bold_run, cell, esc, header_row, md5_hash,
    merged_row, para, png_size, row, run, run_with_linebreaks, table_block, text, wt,
};
use crate::entities::expression::Operand;

use super::{expression_details, expression_table, text_para};

/// A two-column row with a bold label and block content.
fn label_row(label: &str, content: &str) -> String {
    format!(
        "<w:tr>{}{}</w:tr>",
        cell("", &para(&bold_run(&text(label)))),
        cell("", content)
    )
}

fn anchor_para(name: &str) -> String {
    match anchor_link(name, &md5_hash(name)) {
        E::Link(l) => para(&l),
        _ => String::new(),
    }
}

/// appendConnectorNameAndIcon
fn connector_name_and_icon(d: &mut Docx, unique: &str) -> E {
    let url = format!("https://docs.microsoft.com/connectors/{unique}");
    let name = connectors::display_name(unique);
    let link_run = format!(
        "<w:r><w:rPr><w:color w:val=\"0563C1\" w:themeColor=\"hyperlink\"/></w:rPr>{}</w:r>",
        wt(&name)
    );
    let icon = connectors::icon_file(unique)
        .and_then(|p| std::fs::read(p).ok())
        .filter(|data| png_size(data).is_some());
    match icon {
        Some(data) => {
            let id = d.add_image(data, "png");
            let img = d.image(&id, 32, 32);
            let link = d.hyperlink_run(&link_run, &url);
            let mut t = Table::none();
            t.push(row(&[img, E::Link(link)]));
            E::Table(t)
        }
        None => E::Link(d.hyperlink_run(&link_run, &url)),
    }
}

/// The flow diagram as SVG with the PNG copy.
fn diagram(d: &mut Docx, c: &Content, base: &str) {
    let Ok(png) = std::fs::read(c.folder.join(format!("{base}.png"))) else {
        return;
    };
    let (w, h) = png_size(&png)
        .map(|(w, h)| (w as i64, h as i64))
        .unwrap_or((1, 1));
    let img = match std::fs::read(c.folder.join(format!("{base}.svg"))) {
        Ok(svg) => d.svg_and_png(svg, png, w, h),
        Err(_) => {
            let id = d.add_image(png, "png");
            d.image(&id, w, h)
        }
    };
    d.push(&para(&run(&img)));
}

pub fn write(c: &Content) -> Result<()> {
    let mut d = super::new_doc(c.ctx);
    if c.ctx.config.addTableOfContents {
        d.table_of_contents();
    }

    // addFlowMetadata
    d.heading(&c.header, "Heading1");
    d.empty_para();
    let mut t = Table::new();
    for (k, v) in &c.metadata {
        t.push(row(&[text(k), text(v)]));
    }
    if let Some(s) = &c.ctx.solution {
        t.push(row(&[text("Solution"), text(&s.unique_name)]));
    }
    d.table(&t);
    d.break_para();

    // addFlowOverview
    d.heading("Flow Overview", "Heading2");
    d.text_para("The following chart shows the top level layout of the Flow. For a detailed view, please visit the section called Detailed Flow Diagram");
    diagram(&mut d, c, "flow");
    d.break_para();

    // addConnectionReferenceInfo
    d.heading("Connections", "Heading2");
    d.text_para(&c.connections_info);
    for (name, rows) in &c.connections {
        d.heading(&connectors::display_name(name), "Heading3");
        let mut t = Table::new();
        let conn = connector_name_and_icon(&mut d, name);
        t.push(row(&[text("Connector"), conn]));
        for (k, v) in rows {
            t.push(row(&[text(k), text(v)]));
        }
        d.table(&t);
        d.break_para();
    }
    d.break_para();

    // addVariablesInfo
    d.heading("Variables", "Heading2");
    d.empty_para();
    d.push("<w:p/>");
    for v in &c.variables {
        d.heading_bookmark(&v.name, "Heading3", &md5_hash(&v.name));
        let mut t = Table::new();
        for (k, val) in &v.details {
            if k == "Initial Value" {
                let mut it = Table::with_factor(0.8);
                for (a, b) in &v.initial {
                    it.push(row(&[text(a), text(b)]));
                }
                t.push(row(&[text("Initial Value"), E::Table(it)]));
            } else {
                t.push(row(&[text(k), text(val)]));
            }
        }
        if !v.references.is_empty() {
            let refs = c.sorted_by_name(&v.references);
            let links: String = refs.iter().map(|&i| anchor_para(&c.node(i).name)).collect();
            t.push(label_row("Used in these Actions", &links));
        }
        d.table(&t);
        d.break_para();
    }

    // addTriggerInfo
    d.heading("Trigger", "Heading2");
    d.empty_para();
    let mut t = Table::new();
    for (k, v) in &c.trigger_table {
        if v == "mergedrow" {
            t.push(merged_row(&text(k), 2, CELL_HEADER_BACKGROUND));
        } else {
            t.push(row(&[text(k), text(v)]));
        }
    }
    if !c.trigger.inputs.is_empty() {
        expression_details(&mut t, &c.trigger.inputs, "Inputs Details");
    }
    if !c.trigger.properties.is_empty() {
        expression_details(&mut t, &c.trigger.properties, "Other Trigger Properties");
    }
    d.table(&t);
    d.break_para();

    // addActionInfo
    d.heading("Actions", "Heading2");
    d.text_para(&c.actions_info);
    for &i in &c.actions {
        let a = c.node(i);
        d.heading_bookmark(&a.name, "Heading3", &md5_hash(&a.name));
        let mut t = Table::new();
        t.push(row(&[text("Name"), text(&a.name)]));
        t.push(row(&[text("Type"), text(&a.kind)]));
        if !a.description.is_empty() {
            t.push(row(&[text("Description / Note"), text(&a.description)]));
        }
        if !a.connection.is_empty() {
            let conn = connector_name_and_icon(&mut d, &a.connection);
            t.push(row(&[text("Connection"), conn]));
        }
        if a.action_expression.is_some() || !a.expression.is_empty() {
            let v = match &a.action_expression {
                Some(e) => E::Table(expression_table(Some(e), None, 1.0, true, false)),
                None => text(&a.expression),
            };
            t.push(row(&[text("Expression"), v]));
        }
        if !a.action_inputs.is_empty() || !a.inputs.is_empty() {
            t.push(merged_row(&text("Inputs"), 2, CELL_HEADER_BACKGROUND));
            for inp in &a.action_inputs {
                let mut tc = String::new();
                if a.kind == "ParseJson" && inp.operator == "schema" {
                    let s = inp
                        .operands
                        .first()
                        .map(|o| o.display())
                        .unwrap_or_default();
                    tc.push_str(&para(&run(&run_with_linebreaks(&s))));
                } else if inp.operands.len() > 1 {
                    let mut ot = Table::with_factor(0.8);
                    for op in &inp.operands {
                        match op {
                            Operand::Expr(x) => {
                                ot = expression_table(Some(x), Some(ot), 0.8, true, false)
                            }
                            other => ot.push(row(&[text(sort_key(other))])),
                        }
                    }
                    tc.push_str(&table_block(&ot));
                } else if inp.operands.is_empty() {
                    tc.push_str(&text_para(""));
                } else {
                    match &inp.operands[0] {
                        Operand::Expr(x) => tc.push_str(&table_block(&expression_table(
                            Some(x),
                            None,
                            1.0,
                            true,
                            false,
                        ))),
                        Operand::List(l) => {
                            let mut ot = Table::new();
                            for obj in l {
                                match obj {
                                    Operand::Expr(x) => {
                                        ot = expression_table(Some(x), Some(ot), 1.0, true, false)
                                    }
                                    Operand::List(inner) => {
                                        let mut it = Table::new();
                                        for o in inner {
                                            if let Operand::Expr(x) = o {
                                                it = expression_table(
                                                    Some(x),
                                                    Some(it),
                                                    1.0,
                                                    true,
                                                    false,
                                                );
                                            }
                                        }
                                        tc.push_str(&table_block(&it));
                                    }
                                    Operand::Str(_) => {}
                                }
                            }
                            tc.push_str(&table_block(&ot));
                        }
                        Operand::Str(s) => {
                            tc.push_str(&para(&run(&run_with_linebreaks(s))));
                        }
                    }
                }
                t.push(row(&[text(&inp.operator), E::Cell(cell("", &tc))]));
            }
            if !a.inputs.is_empty() {
                t.push(row(&[text("Value"), text(&a.inputs)]));
            }
        }
        if !a.subactions.is_empty() {
            let switch = a.kind == "Switch";
            let content = if switch {
                let mut st = Table::new();
                st.push(header_row(&[text("Case Values"), text("Action")]));
                for &s in &a.subactions {
                    if let Some(v) = a.switch_value(s) {
                        st.push(row(&[text(v), E::Para(anchor_para(&c.node(s).name))]));
                    }
                }
                table_block(&st)
            } else {
                a.subactions
                    .iter()
                    .map(|&s| anchor_para(&c.node(s).name))
                    .collect()
            };
            t.push(label_row(
                if switch {
                    "Switch Actions"
                } else {
                    "Subactions"
                },
                &content,
            ));
        }
        if !a.elseactions.is_empty() {
            let content: String = a
                .elseactions
                .iter()
                .map(|&s| anchor_para(&c.node(s).name))
                .collect();
            t.push(label_row("Elseactions", &content));
        }
        if !a.neighbours.is_empty() {
            let mut content = String::new();
            for &n in &a.neighbours {
                let name = &c.node(n).name;
                let cond = a
                    .run_after_conditions(n)
                    .map(|c| c.join(", "))
                    .unwrap_or_default();
                let link = match anchor_link(name, &md5_hash(name)) {
                    E::Link(l) => l,
                    _ => String::new(),
                };
                content.push_str(&para(&format!(
                    "{link}<w:r><w:t xml:space=\"preserve\">{}</w:t></w:r>",
                    esc(&format!(" [{cond}]"))
                )));
            }
            t.push(label_row("Next Action(s) Conditions", &content));
        }
        d.table(&t);
        d.break_para();
    }
    d.break_para();

    // addFlowDetails
    d.heading("Detailed Flow Diagram", "Heading2");
    d.text_para("The following chart shows the detailed layout of the Flow");
    diagram(&mut d, c, "flow-detailed");
    d.break_para();

    d.save(&c.folder.join(&c.filename))?;
    Ok(())
}
