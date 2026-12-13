//! Port of AIModelWordDocBuilder.

use std::path::Path;

use anyhow::Result;

use crate::common::charset::get_safe_name;
use crate::common::release::timestamp_with_version;
use crate::context::Context;
use crate::documenters::ai_model::{AiModel, ai_model_folder};
use crate::docx::{E, Table, header_row, para, row, run_with_linebreaks, text};
use crate::entities::expression::json_prettify;

pub fn write(ctx: &Context, m: &AiModel, base: &Path) -> Result<()> {
    let folder = ai_model_folder(base, &m.name());
    let mut d = super::new_doc(ctx);

    // addOverview
    d.heading(&m.name(), "Heading1");
    d.empty_para();
    let mut t = Table::new();
    t.push(row(&[text("Name"), text(m.name())]));
    if let Some(s) = &ctx.solution {
        t.push(row(&[text("Solution"), text(&s.unique_name)]));
    }
    t.push(row(&[text("ID"), text(m.id())]));
    t.push(row(&[text("Template ID"), text(m.template_id())]));
    t.push(row(&[
        text("Documentation generated at"),
        text(timestamp_with_version()),
    ]));
    d.table(&t);
    d.empty_para();

    // addInstructions
    d.heading("Instructions", "Heading2");
    let prompt = m.prompt().replace("\r\n", "\n").replace('\r', "\n");
    let mut r = String::from("<w:r>");
    for l in prompt.split('\n') {
        r.push_str(&crate::docx::wt(l));
        r.push_str("<w:br/>");
    }
    r.push_str("</w:r>");
    let mut t = Table::new();
    t.push(row(&[E::Para(para(&r))]));
    d.table(&t);
    d.empty_para();

    // addInputs
    d.heading("Inputs", "Heading2");
    let mut inputs = m.inputs();
    inputs.sort_by(|a, b| crate::entities::table::culture_cmp(&a.text, &b.text));
    if inputs.is_empty() {
        d.text_para("No inputs defined.");
    } else {
        let mut t = Table::new();
        t.push(header_row(&[
            text("Name"),
            text("ID"),
            text("Type"),
            text("Quick Text Value"),
        ]));
        for i in inputs {
            t.push(row(&[
                text(&i.text),
                text(&i.id),
                text(&i.kind),
                text(&i.quick_text_value),
            ]));
        }
        d.table(&t);
    }
    d.empty_para();

    // addModelResponse
    d.heading("Model Response", "Heading2");
    match m.output() {
        Some(o) => {
            let mut t = Table::new();
            t.push(row(&[text("Output Formats"), text(o.formats.join(", "))]));
            if let Some(s) = o.json_schema.as_deref().filter(|s| !s.is_empty()) {
                t.push(row(&[
                    text("Schema"),
                    run_with_linebreaks(&json_prettify(s)),
                ]));
                t.push(row(&[
                    text("Examples"),
                    run_with_linebreaks(&json_prettify(o.json_examples.as_deref().unwrap_or(""))),
                ]));
            }
            d.table(&t);
        }
        None => d.text_para("No model response defined."),
    }
    d.empty_para();

    d.save(&folder.join(get_safe_name(&m.name())))?;
    Ok(())
}
