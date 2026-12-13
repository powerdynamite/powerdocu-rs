//! Port of FlowEntity.cs / Trigger.cs. The full FlowParser (actions,
//! expressions, variables) comes with the flow documenter.

use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ModernFlowType {
    #[default]
    CloudFlow,
    AgentFlow,
    M365CopilotAgentFlow,
}

impl ModernFlowType {
    pub fn from_i32(v: i32) -> Self {
        match v {
            1 => ModernFlowType::AgentFlow,
            2 => ModernFlowType::M365CopilotAgentFlow,
            _ => ModernFlowType::CloudFlow,
        }
    }
    pub fn label(&self) -> &'static str {
        match self {
            ModernFlowType::AgentFlow => "Agent Flow",
            ModernFlowType::M365CopilotAgentFlow => "M365 Copilot Agent Flow",
            ModernFlowType::CloudFlow => "Cloud Flow",
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Trigger {
    pub name: String,
    pub kind: String,
    pub connector: String,
    pub description: String,
}

#[derive(Debug, Clone, Default)]
pub struct Flow {
    pub id: String,
    pub name: String,
    pub description: String,
    pub modern_flow_type: ModernFlowType,
    pub trigger: Option<Trigger>,
    pub json: Value,
}

/// Parse the metadata and trigger of a flow definition (FlowParser.parseMetadata / parseTrigger).
pub fn parse_flow(json: &str, file_name: &str) -> Option<Flow> {
    let v: Value = serde_json::from_str(json).ok()?;
    let props = v.get("properties")?;
    let def = props.get("definition")?;
    let mut flow = Flow {
        id: v
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        name: props
            .get("displayName")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string(),
        description: def
            .get("description")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        ..Default::default()
    };
    if let Some((name, t)) = def
        .get("triggers")
        .and_then(Value::as_object)
        .and_then(|m| m.iter().next())
    {
        flow.trigger = Some(Trigger {
            name: name.clone(),
            kind: t
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
            connector: String::new(),
            description: t
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string(),
        });
    }
    let raw = file_name.trim_end_matches(".json").trim();
    let guid = regex::Regex::new(
        r"[0-9a-fA-F]{8}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{4}-[0-9a-fA-F]{12}",
    )
    .unwrap();
    if flow.name.is_empty() {
        flow.name = guid
            .replace_all(raw, "")
            .trim_matches(['-', ' ', '_'])
            .to_string();
    }
    if flow.id.is_empty()
        && let Some(m) = guid.find(raw)
    {
        flow.id = m.as_str().to_string();
    }
    flow.json = v;
    Some(flow)
}
