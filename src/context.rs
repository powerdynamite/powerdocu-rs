//! Port of DocumentationContext.cs: everything parsed from one package,
//! shared by all documenters.

use crate::common::config::Config;
use crate::entities::flow::Flow;
use crate::entities::solution::Solution;
use crate::entities::table::TableEntity;

pub struct Context {
    pub config: Config,
    pub full_documentation: bool,
    pub solution: Option<Solution>,
    pub flows: Vec<Flow>,
    /// Canvas app names (filled by the app documenter).
    pub apps: Vec<crate::entities::app::App>,
    /// Model-driven apps: (unique name, display name).
    pub app_modules: Vec<crate::entities::app_module::AppModule>,
    pub agents: Vec<crate::entities::agent::Agent>,
    pub business_process_flows: Vec<crate::entities::bpf::Bpf>,
    pub dataflows: Vec<crate::entities::dataflow::Dataflow>,
    pub classic_workflows: Vec<crate::entities::classic_workflow::ClassicWorkflow>,
    pub desktop_flows: Vec<crate::entities::desktop_flow::DesktopFlow>,
}

impl Context {
    /// GetAgentNameBySchemaName: the agent name, or the schema name.
    pub fn agent_name_by_schema_name(&self, schema_name: &str) -> String {
        self.agents
            .iter()
            .find(|a| a.schema_name.eq_ignore_ascii_case(schema_name))
            .map(|a| a.name.clone())
            .unwrap_or_else(|| schema_name.to_string())
    }

    pub fn tables(&self) -> &[TableEntity] {
        self.solution
            .as_ref()
            .and_then(|s| s.customizations.as_ref())
            .map(|c| c.entities())
            .unwrap_or(&[])
    }

    pub fn flow_by_id(&self, id: &str) -> Option<&Flow> {
        if id.is_empty() {
            return None;
        }
        let n = id.trim_matches(['{', '}']);
        self.flows
            .iter()
            .find(|f| f.id.trim_matches(['{', '}']).eq_ignore_ascii_case(n))
    }

    pub fn flow_name_by_id(&self, id: &str) -> Option<String> {
        if let Some(f) = self.flow_by_id(id) {
            return Some(f.name.clone());
        }
        self.solution
            .as_ref()?
            .customizations
            .as_ref()?
            .flow_name_by_id(id)
            .filter(|s| !s.is_empty())
    }

    pub fn app_name_by_schema_name(&self, schema_name: &str) -> String {
        if let Some(resolved) = self
            .solution
            .as_ref()
            .and_then(|s| s.customizations.as_ref())
            .and_then(|c| c.app_name_by_schema_name(schema_name))
            .filter(|s| !s.is_empty())
        {
            return self
                .apps
                .iter()
                .find(|a| a.name.eq_ignore_ascii_case(&resolved))
                .map(|a| a.name.clone())
                .unwrap_or(resolved);
        }
        schema_name.to_string()
    }

    pub fn app_by_name(&self, name: &str) -> Option<&String> {
        self.apps
            .iter()
            .find(|a| a.name.eq_ignore_ascii_case(name))
            .map(|a| &a.name)
    }

    pub fn table_display_name(&self, schema_name: &str) -> String {
        match self
            .tables()
            .iter()
            .find(|t| t.name().eq_ignore_ascii_case(schema_name))
        {
            Some(t) => {
                let l = t.localized_name();
                if l.is_empty() { t.name() } else { l }
            }
            None => schema_name.to_string(),
        }
    }
}

use crate::entities::solution::SolutionComponent;

impl Context {
    /// SolutionDocumentationContent.GetDisplayNameForComponent
    pub fn display_name_for_component(&self, c: &SolutionComponent) -> String {
        let solution = self.solution.as_ref().expect("solution");
        if c.kind == "Workflow"
            && let Some(name) = self.flow_name_by_id(&c.id)
        {
            let flow = self.flow_by_id(&c.id);
            let label = format!(
                "[{}]",
                flow.map(|f| f.modern_flow_type.label())
                    .unwrap_or("Cloud Flow")
            );
            if let Some(t) = flow.and_then(|f| f.trigger.as_ref()) {
                return format!("{name} ({}: {}) {label}", t.name, t.kind);
            }
            return format!("{name} {label}");
        }
        if c.kind == "Model-Driven App"
            && let Some(m) = self
                .app_modules
                .iter()
                .find(|m| m.unique_name.eq_ignore_ascii_case(&c.schema_name))
        {
            return m.display_name();
        }
        solution.display_name_for_component(c)
    }

    /// SolutionDocumentationContent.GetWorkflowDisplayParts: (name, trigger info, flow type)
    pub fn workflow_display_parts(&self, c: &SolutionComponent) -> (String, String, String) {
        if let Some(name) = self.flow_name_by_id(&c.id) {
            let flow = self.flow_by_id(&c.id);
            let kind = flow
                .map(|f| f.modern_flow_type.label())
                .unwrap_or("Cloud Flow")
                .to_string();
            let trigger = flow
                .and_then(|f| f.trigger.as_ref())
                .map(|t| format!("{}: {}", t.name, t.kind))
                .unwrap_or_default();
            return (name, trigger, kind);
        }
        let solution = self.solution.as_ref().expect("solution");
        (
            solution.display_name_for_component(c),
            String::new(),
            String::new(),
        )
    }
}
