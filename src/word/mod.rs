//! Port of the PowerDocu `*WordDocBuilder` classes (Word output).
//!
//! The shared helpers of WordDocBuilder (AddExpressionTable,
//! AddExpressionDetails) are here. The low-level writer is `crate::docx`.

pub mod agent;
pub mod ai_model;
pub mod app;
pub mod bpf;
pub mod classic_workflow;
pub mod dataflow;
pub mod desktop_flow;
pub mod flow;
pub mod mda;
pub mod solution;
pub mod webresources;

use std::path::Path;

use crate::context::Context;
use crate::documenters::expr_html::sort_key;
use crate::docx::{
    CELL_HEADER_BACKGROUND, Docx, E, Table, cell, merged_row, para, row, run, run_with_linebreaks,
    shading, table_block, text,
};
use crate::entities::expression::{Expression, Operand, json_prettify};
use crate::entities::table::culture_cmp;

/// InitializeWordDocument + PrepareDocument: a new document, with the
/// template from the configuration when there is one.
pub fn new_doc(ctx: &Context) -> Docx {
    let template = ctx
        .config
        .wordTemplate
        .as_deref()
        .filter(|t| !t.is_empty())
        .map(Path::new);
    Docx::new(template)
}

/// `new Paragraph(new Run(new Text(s)))`
pub fn text_para(s: &str) -> String {
    para(&run(&text(s)))
}

/// AddExpressionTable
pub fn expression_table(
    e: Option<&Expression>,
    table: Option<Table>,
    factor: f64,
    show_shading: bool,
    first_column_bold: bool,
) -> Table {
    let mut table = table.unwrap_or_else(|| Table::with_factor(factor));
    let Some(e) = e else { return table };
    let mut props = String::new();
    if show_shading {
        props.push_str(&shading("E5FFE5"));
    }
    props.push_str("<w:tcW w:w=\"700\" w:type=\"pct\"/>");
    let op_run = if first_column_bold {
        crate::docx::bold_run(&text(&e.operator))
    } else {
        run(&text(&e.operator))
    };
    let mut tr = String::from("<w:tr>");
    tr.push_str(&cell(&tcpr_order(&props), &para(&op_run)));
    let mut tc = String::new();
    let ff = factor * factor;
    if e.operands.len() > 1 {
        let mut operands = Table::with_factor(ff);
        let keys: Vec<String> = e.operands.iter().map(sort_key).collect();
        let mut idx: Vec<usize> = (0..e.operands.len()).collect();
        idx.sort_by(|&a, &b| culture_cmp(&keys[a], &keys[b]));
        for i in idx {
            match &e.operands[i] {
                Operand::Str(s) => operands.push(row(&[run_with_linebreaks(&json_prettify(s))])),
                Operand::Expr(x) => {
                    operands = expression_table(Some(x), Some(operands), ff, true, false)
                }
                Operand::List(_) => operands.push(row(&[text("")])),
            }
        }
        tc.push_str(&table_block(&operands));
    } else if e.operands.is_empty() {
        tc.push_str(&text_para(""));
    } else {
        match &e.operands[0] {
            Operand::Str(s) => tc.push_str(&text_para(s)),
            Operand::List(l) => {
                if l.is_empty() {
                    tc.push_str(&text_para(""));
                }
                for obj in l {
                    match obj {
                        Operand::List(inner) => {
                            let mut t = Table::new();
                            for o in inner {
                                if let Operand::Expr(x) = o {
                                    t = expression_table(Some(x), Some(t), ff, true, false);
                                }
                            }
                            tc.push_str(&table_block(&t));
                        }
                        Operand::Expr(x) => tc.push_str(&table_block(&expression_table(
                            Some(x),
                            None,
                            ff,
                            true,
                            false,
                        ))),
                        Operand::Str(s) => tc.push_str(&text_para(s)),
                    }
                }
            }
            Operand::Expr(x) => tc.push_str(&table_block(&expression_table(
                Some(x),
                None,
                ff,
                true,
                false,
            ))),
        }
    }
    tr.push_str(&cell("", &tc));
    tr.push_str("</w:tr>");
    table.push(tr);
    table
}

/// tcPr children must come in schema order: tcW before shd.
fn tcpr_order(props: &str) -> String {
    match props.find("<w:tcW") {
        Some(i) if i > 0 => format!("{}{}", &props[i..], &props[..i]),
        _ => props.to_string(),
    }
}

/// AddExpressionDetails
pub fn expression_details(table: &mut Table, inputs: &[Expression], header: &str) {
    table.push(merged_row(&text(header), 2, CELL_HEADER_BACKGROUND));
    for input in inputs {
        let mut tc = String::new();
        if input.operands.len() > 1 {
            let mut operands = Table::with_factor(0.8);
            for op in &input.operands {
                match op {
                    Operand::Expr(x) => {
                        operands = expression_table(Some(x), Some(operands), 1.0, true, false)
                    }
                    Operand::Str(s) => operands.push(row(&[text(s)])),
                    Operand::List(_) => {}
                }
            }
            tc.push_str(&table_block(&operands));
        } else if let Some(first) = input.operands.first() {
            match first {
                Operand::Expr(x) => tc.push_str(&table_block(&expression_table(
                    Some(x),
                    None,
                    1.0,
                    true,
                    false,
                ))),
                Operand::Str(s) => tc.push_str(&text_para(s)),
                Operand::List(l) => {
                    let mut outer = Table::new();
                    for obj in l {
                        match obj {
                            Operand::Expr(x) => {
                                outer = expression_table(Some(x), Some(outer), 1.0, true, false)
                            }
                            Operand::List(inner) => {
                                let mut t = Table::new();
                                for o in inner {
                                    if let Operand::Expr(x) = o {
                                        t = expression_table(Some(x), Some(t), 1.0, true, false);
                                    }
                                }
                                tc.push_str(&table_block(&t));
                            }
                            Operand::Str(_) => {}
                        }
                    }
                    tc.push_str(&table_block(&outer));
                }
            }
        } else {
            tc.push_str(&text_para(""));
        }
        table.push(row(&[text(&input.operator), E::Cell(cell("", &tc))]));
    }
}
