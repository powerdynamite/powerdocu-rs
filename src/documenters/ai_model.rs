//! Port of AIModel.cs and PowerDocu.AIModelDocumenter (Markdown and HTML).

use std::path::{Path, PathBuf};

use anyhow::Result;
use serde_json::Value;

use super::writer::{W, md_solution_line, save_page, trow};
use crate::common::charset::get_safe_name;
use crate::common::release::timestamp_with_version;
use crate::common::xml::{NodeExt, XNode};
use crate::context::Context;
use crate::doc::html::encode;
use crate::entities::expression::json_prettify;
use crate::entities::table::culture_cmp;

#[derive(Clone)]
pub struct AiModel {
    pub xml: XNode,
}

pub struct AiInput {
    pub id: String,
    pub text: String,
    pub kind: String,
    pub quick_text_value: String,
}

pub struct AiOutput {
    pub formats: Vec<String>,
    pub json_schema: Option<String>,
    pub json_examples: Option<String>,
}

/// JToken.ToString(): strings as they are, other values as indented JSON.
fn token_string(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        other => serde_json::to_string_pretty(other).unwrap_or_default(),
    }
}

fn get_ci<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    v.as_object()?
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(key))
        .map(|(_, v)| v)
}

impl AiModel {
    pub fn localized_name(&self) -> String {
        self.xml
            .attr_at("Name", "LocalizedName")
            .unwrap_or_default()
    }
    pub fn name(&self) -> String {
        self.xml.text_or_empty("msdyn_name")
    }
    pub fn id(&self) -> String {
        self.xml.text_or_empty("msdyn_aimodelid")
    }
    pub fn template_id(&self) -> String {
        self.xml.text_or_empty("msdyn_templateid")
    }

    pub fn custom_configuration(&self) -> Option<Value> {
        self.active_configuration()
    }

    fn active_configuration(&self) -> Option<Value> {
        let configs = self.xml.select_all("AIConfigurations/AIConfiguration");
        let active = self
            .xml
            .text_at("msdyn_activerunconfigurationid")
            .filter(|a| !a.is_empty());
        let text = active
            .and_then(|id| {
                configs
                    .iter()
                    .find(|c| c.text_at("msdyn_aiconfigurationid").as_deref() == Some(id.as_str()))
                    .and_then(|c| c.text_at("msdyn_customconfiguration"))
            })
            .or_else(|| {
                configs
                    .iter()
                    .find(|c| c.text_at("msdyn_type").as_deref() == Some("190690001"))
                    .and_then(|c| c.text_at("msdyn_customconfiguration"))
            })?;
        if text.is_empty() {
            return None;
        }
        serde_json::from_str(&text).ok()
    }

    fn definition(&self) -> Option<Value> {
        self.active_configuration()?.get("definitions").cloned()
    }

    /// getPrompt
    pub fn prompt(&self) -> String {
        let Some(cfg) = self.active_configuration() else {
            return String::new();
        };
        let Some(parts) = cfg.get("prompt").and_then(Value::as_array) else {
            return String::new();
        };
        let formulas = self
            .definition()
            .and_then(|d| d.get("formulas").cloned())
            .and_then(|f| f.as_array().cloned());
        let s = |v: Option<&Value>| v.map(token_string);
        let mut out = String::new();
        for p in parts {
            match p.get("type").map(token_string).as_deref() {
                Some("literal") => out.push_str(&s(p.get("text")).unwrap_or_default()),
                Some("inputVariable") => {
                    out.push_str(&format!("{{{{{}}}}}", s(p.get("id")).unwrap_or_default()))
                }
                Some("data") => {
                    out.push_str(&format!("{{{{{}}}}}", s(p.get("text")).unwrap_or_default()))
                }
                Some("powerFx") => {
                    let id = s(p.get("id"));
                    let mut display = s(p.get("text")).or_else(|| id.clone()).unwrap_or_default();
                    let mut expr = None;
                    if let (Some(fs), Some(id)) = (&formulas, &id) {
                        for f in fs {
                            if s(f.get("id")).as_deref() == Some(id.as_str()) {
                                expr = s(f.get("content"));
                                if let Some(d) = s(f.get("displayName")) {
                                    display = d;
                                }
                                break;
                            }
                        }
                    }
                    match expr {
                        Some(e) => out.push_str(&format!("[{display}: {e}]")),
                        None => out.push_str(&format!("[Power Fx: {display}]")),
                    }
                }
                _ => out.push_str("<unknown> "),
            }
        }
        out
    }

    pub fn inputs(&self) -> Vec<AiInput> {
        let Some(list) = self
            .definition()
            .and_then(|d| d.get("inputs").cloned())
            .and_then(|i| i.as_array().cloned())
        else {
            return Vec::new();
        };
        list.iter()
            .map(|i| {
                let g = |k: &str| get_ci(i, k).map(token_string).unwrap_or_default();
                AiInput {
                    id: g("id"),
                    text: g("text"),
                    kind: g("type"),
                    quick_text_value: g("quickTextValue"),
                }
            })
            .collect()
    }

    pub fn output(&self) -> Option<AiOutput> {
        let o = self.definition()?.get("output")?.clone();
        if !o.is_object() {
            return None;
        }
        Some(AiOutput {
            formats: o
                .get("formats")
                .and_then(Value::as_array)
                .map(|a| a.iter().map(token_string).collect())
                .unwrap_or_default(),
            json_schema: o.get("jsonSchema").map(token_string),
            json_examples: o.get("jsonExamples").map(token_string),
        })
    }
}

/// getAIModels: sorted by the localized name.
pub fn ai_models(ctx: &Context) -> Vec<AiModel> {
    let Some(c) = ctx
        .solution
        .as_ref()
        .and_then(|s| s.customizations.as_ref())
    else {
        return Vec::new();
    };
    let mut v: Vec<AiModel> = c
        .ai_model_nodes()
        .into_iter()
        .map(|xml| AiModel { xml })
        .collect();
    v.sort_by(|a, b| culture_cmp(&a.localized_name(), &b.localized_name()));
    v
}

pub fn ai_model_folder(base: &Path, name: &str) -> PathBuf {
    let safe = get_safe_name(&format!("\\AIModelDoc {name}\\"));
    base.join(safe.trim_matches('\\'))
}

pub fn write(ctx: &Context, m: &AiModel, base: &Path) -> Result<()> {
    let folder = ai_model_folder(base, &m.name());
    let filename = get_safe_name(&m.name());
    for html in [false, true] {
        if (html && !ctx.config.html()) || (!html && !ctx.config.markdown()) {
            continue;
        }
        let mut w = W::new(html);
        page(ctx, m, &mut w);
        save_page(
            w,
            ctx,
            &folder,
            &format!("aimodel-{filename}"),
            &format!("AI Model - {}", m.name()),
            &m.name(),
            &[
                ("Overview", "#overview"),
                ("Instructions", "#instructions"),
                ("Inputs", "#inputs"),
                ("Model Response", "#model-response"),
            ],
        )?;
    }
    Ok(())
}

fn page(ctx: &Context, m: &AiModel, w: &mut W) {
    w.h(1, &m.name(), "overview");
    md_solution_line(w, ctx);
    w.table(
        &["Property", "Value"],
        vec![
            trow(vec!["Name".to_string(), m.name()]),
            trow(vec!["ID".to_string(), m.id()]),
            trow(vec!["Template ID".to_string(), m.template_id()]),
            trow(vec![
                "Documentation generated at".to_string(),
                timestamp_with_version(),
            ]),
        ],
    );
    w.h(2, "Instructions", "instructions");
    let prompt = m.prompt();
    if w.html {
        w.raw_html(&format!(
            "<p>{}</p>",
            encode(&prompt)
                .replace("\r\n", "<br/>")
                .replace('\n', "<br/>")
        ));
    } else {
        w.table(&["Prompt"], vec![trow(vec![prompt])]);
    }
    w.h(2, "Inputs", "inputs");
    let mut inputs = m.inputs();
    inputs.sort_by(|a, b| culture_cmp(&a.text, &b.text));
    if inputs.is_empty() {
        w.p("No inputs defined.");
    } else {
        w.table(
            &["Name", "ID", "Type", "Quick Text Value"],
            inputs
                .into_iter()
                .map(|i| trow(vec![i.text, i.id, i.kind, i.quick_text_value]))
                .collect(),
        );
    }
    w.h(2, "Model Response", "model-response");
    match m.output() {
        None => w.p("No model response defined."),
        Some(o) => {
            let formats = o.formats.join(", ");
            let schema = o.json_schema.clone().filter(|s| !s.is_empty());
            if w.html {
                w.table(
                    &["Property", "Value"],
                    vec![trow(vec!["Output Formats".to_string(), formats])],
                );
                if let Some(s) = schema {
                    w.p("Schema:");
                    w.raw_html(&code(&json_prettify(&s)));
                    w.p("Examples:");
                    w.raw_html(&code(&json_prettify(
                        o.json_examples.as_deref().unwrap_or(""),
                    )));
                }
            } else {
                let mut rows = vec![trow(vec!["Output Formats".to_string(), formats])];
                if let Some(s) = schema {
                    rows.push(trow(vec!["Schema".to_string(), json_prettify(&s)]));
                    rows.push(trow(vec![
                        "Examples".to_string(),
                        json_prettify(o.json_examples.as_deref().unwrap_or("")),
                    ]));
                }
                w.table(&["Property", "Value"], rows);
            }
        }
    }
}

fn code(s: &str) -> String {
    if s.is_empty() {
        String::new()
    } else {
        format!("<code>{}</code>", encode(s))
    }
}
