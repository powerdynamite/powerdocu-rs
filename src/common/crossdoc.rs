//! Port of CrossDocLinkHelper.cs: relative paths between documents.

use super::charset::{get_safe_name, sanitize_anchor_id};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Fmt {
    Html,
    Md,
}

fn doc_path(prefix: &str, file_prefix: &str, name: &str, fmt: Fmt) -> String {
    let safe = get_safe_name(name);
    let folder = format!("{prefix} {safe}");
    match fmt {
        Fmt::Html => format!(
            "{folder}/{}",
            format!("{file_prefix}{safe}.html").replace(' ', "-")
        ),
        Fmt::Md => format!(
            "{folder}/{}",
            format!("{file_prefix}{safe}.md").replace(' ', "-")
        )
        .replace(' ', "%20"),
    }
}

pub fn flow_doc(name: &str, fmt: Fmt) -> String {
    doc_path("FlowDoc", "index-", name, fmt)
}
pub fn app_doc(name: &str, fmt: Fmt) -> String {
    doc_path("AppDoc", "index-", name, fmt)
}
pub fn agent_doc(name: &str, fmt: Fmt) -> String {
    doc_path("AgentDoc", "index-", name, fmt)
}
pub fn mda_doc(name: &str, fmt: Fmt) -> String {
    doc_path("MDADoc", "mda-", name, fmt)
}
pub fn ai_model_doc(name: &str, fmt: Fmt) -> String {
    doc_path("AIModelDoc", "aimodel-", name, fmt)
}
pub fn dataflow_doc(name: &str, fmt: Fmt) -> String {
    doc_path("DataflowDoc", "dataflow-", name, fmt)
}
fn ext(fmt: Fmt) -> &'static str {
    if fmt == Fmt::Html { "html" } else { "md" }
}
pub fn web_resource_doc(solution: &str, fmt: Fmt) -> String {
    format!("webresources-{}.{}", get_safe_name(solution), ext(fmt)).replace(' ', "-")
}
pub fn web_resource_detail(wr_name: &str, fmt: Fmt) -> String {
    format!("WebResources/wr-{}.{}", get_safe_name(wr_name), ext(fmt)).replace(' ', "-")
}
pub fn solution_doc(solution: &str, fmt: Fmt) -> String {
    format!("solution-{}.{}", get_safe_name(solution), ext(fmt)).replace(' ', "-")
}
pub fn word_doc(prefix: &str, name: &str) -> String {
    let safe = get_safe_name(name);
    format!("{prefix} {safe}/{safe}.docx")
}
pub fn solution_table_html_anchor(schema: &str) -> String {
    format!("#{}", sanitize_anchor_id(&format!("table-{schema}")))
}
pub fn solution_role_html_anchor(role: &str) -> String {
    format!("#{}", sanitize_anchor_id(&format!("role-{role}")))
}
pub fn solution_table_md_anchor(localized: &str, schema: &str) -> String {
    format!(
        "#{}",
        sanitize_anchor_id(&format!("{localized} ({schema})"))
    )
}
pub fn solution_role_md_anchor(role: &str, id: &str) -> String {
    format!("#{}", sanitize_anchor_id(&format!("{role} ({id})")))
}
