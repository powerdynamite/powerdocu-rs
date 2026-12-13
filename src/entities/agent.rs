//! Port of AgentParser.cs and AgentEntity.cs: Copilot Studio agents
//! (bots, bot components with YAML topics, Dataverse knowledge, AI plugins,
//! custom APIs and custom connectors).

use std::collections::HashSet;
use std::sync::LazyLock;

use regex::Regex;
use serde_json::Value;

use super::customizations::{ConnectionReferenceDefinition, ConnectorDefinition, Customizations};
use super::table::culture_cmp;
use super::yaml::{self, Y};
use crate::common::source::{SolutionFiles, bytes_to_string};
use crate::common::xml::{self, NodeExt, XNode};
use crate::documenters::ai_model::AiModel;

pub struct Agent {
    pub schema_name: String,
    pub authentication_mode: i32,
    pub authentication_trigger: i32,
    pub icon_base64: Option<String>,
    pub is_customizable: i32,
    pub language: i32,
    pub name: String,
    pub runtime_provider: i32,
    pub synchronization_status: Option<String>,
    pub template: Option<String>,
    pub time_zone_rule_version_number: i32,
    pub configuration: Option<Value>,
    pub bot_components: Vec<BotComponent>,
    pub dv_table_searches: Vec<DvTableSearch>,
    pub dv_table_search_entities: Vec<DvTableSearchEntity>,
    pub copilot_synonyms: Vec<CopilotSynonym>,
    pub ai_plugins: Vec<AiPlugin>,
    pub ai_plugin_operations: Vec<AiPluginOperation>,
    pub custom_apis: Vec<CustomApi>,
    pub ai_models: Vec<AiModel>,
    pub connectors: Vec<AgentConnector>,
    pub connection_references: Vec<ConnectionReferenceDefinition>,
}

#[derive(Clone, Default)]
pub struct BotComponent {
    pub schema_name: String,
    pub component_type: i32,
    pub is_customizable: i32,
    pub name: String,
    pub parent_bot_schema_name: Option<String>,
    pub state_code: i32,
    pub status_code: i32,
    pub yaml_data: Option<String>,
    pub description: Option<String>,
    pub category: Option<String>,
    pub file_data_mime_type: Option<String>,
    pub file_data_name: Option<String>,
    /// GetYamlMappingNode(), read once. None when there is no data or it is
    /// not a valid YAML mapping (PowerDocu catches the exception).
    pub yaml: Option<Y>,
}

#[derive(Clone, Default)]
pub struct DvTableSearch {
    pub id: Option<String>,
    pub name: Option<String>,
    pub search_type: i32,
    pub state_code: i32,
    pub status_code: i32,
}

#[derive(Clone, Default)]
pub struct DvTableSearchEntity {
    pub id: Option<String>,
    pub dv_table_search_id: Option<String>,
    pub entity_logical_name: Option<String>,
    pub name: Option<String>,
    pub state_code: i32,
    pub status_code: i32,
}

#[derive(Clone, Default)]
pub struct CopilotSynonym {
    pub id: Option<String>,
    pub column_logical_name: Option<String>,
    pub description: Option<String>,
    pub dv_table_search_entity_id: Option<String>,
    pub state_code: i32,
    pub status_code: i32,
}

#[derive(Clone, Default)]
pub struct AiPlugin {
    pub name: Option<String>,
    pub human_name: Option<String>,
    pub model_name: Option<String>,
    pub plugin_sub_type: i32,
    pub plugin_type: i32,
    pub state_code: i32,
    pub status_code: i32,
}

#[derive(Clone, Default)]
pub struct AiPluginOperation {
    pub ai_plugin_name: Option<String>,
    pub operation_id: Option<String>,
    pub name: Option<String>,
    pub ai_model_id: Option<String>,
    pub custom_api_unique_name: Option<String>,
    pub is_consequential: i32,
    pub state_code: i32,
    pub status_code: i32,
}

#[derive(Clone, Default)]
pub struct CustomApi {
    pub unique_name: Option<String>,
    pub name: Option<String>,
    pub display_name: Option<String>,
    pub description: Option<String>,
    pub request_parameters: Vec<CustomApiParameter>,
    pub response_properties: Vec<CustomApiParameter>,
}

#[derive(Clone, Default)]
pub struct CustomApiParameter {
    pub unique_name: Option<String>,
    pub name: Option<String>,
    pub display_name: Option<String>,
    pub description: Option<String>,
    pub kind: i32,
    pub is_optional: bool,
}

/// ConnectorDefinition with the files from the Connector/ folder.
#[derive(Clone, Default)]
pub struct AgentConnector {
    pub id: Option<String>,
    pub name: Option<String>,
    pub display_name: Option<String>,
    pub description: Option<String>,
    pub connector_type: i32,
    pub icon_brand_color: Option<String>,
    pub open_api_definition_json: Option<String>,
    pub connection_parameters_json: Option<String>,
    pub policy_template_instances_json: Option<String>,
    pub icon_blob_base64: Option<String>,
}

#[derive(Clone, Default)]
pub struct ToolInputInfo {
    pub name: Option<String>,
    pub description: Option<String>,
    pub data_type: Option<String>,
    pub is_required: bool,
    pub fill_using: Option<String>,
}

#[derive(Clone, Default)]
pub struct ToolOutputInfo {
    pub name: Option<String>,
    pub description: Option<String>,
    pub data_type: Option<String>,
}

#[derive(Clone, Default)]
pub struct TopicCallInfo {
    pub source_topic_schema_name: String,
    pub source_topic_name: String,
    pub target_topic_schema_name: String,
    pub target_topic_name: String,
    pub call_kind: String,
    /// Dictionary<string,string>: insertion order, a repeated key keeps its place.
    pub input_bindings: Vec<(String, String)>,
    pub output_bindings: Vec<(String, String)>,
}

#[derive(Clone, Default)]
pub struct TopicTypeProperty {
    pub name: String,
    pub kind: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Access {
    Read,
    Write,
}

impl Access {
    pub fn as_str(&self) -> &'static str {
        match self {
            Access::Read => "Read",
            Access::Write => "Write",
        }
    }
}

#[derive(Clone)]
pub struct VariableReference {
    pub variable_name: String,
    pub access: Access,
    pub context: String,
}

#[derive(Clone)]
pub struct VariableUsageEntry {
    pub topic_name: String,
    pub access: Access,
    pub context: String,
}

#[derive(Clone, Default)]
pub struct ConnectedAgentInfo {
    pub name: String,
    pub bot_schema_name: String,
    pub description: String,
    pub history_type: String,
    pub connection_type: String,
}

#[derive(Clone, Default)]
pub struct AgentToolInfo {
    pub name: String,
    pub tool_type: String,
    pub available_to: String,
    pub trigger: String,
    pub enabled: bool,
    pub description: String,
    pub connection_reference: Option<String>,
    pub operation_id: Option<String>,
    pub flow_id: Option<String>,
    pub agent_flow_name: Option<String>,
    pub response_activity: Option<String>,
    pub response_mode: Option<String>,
    pub output_mode: Option<String>,
    pub operation_details_kind: Option<String>,
    pub connection_mode: Option<String>,
    pub tool_filter_kind: Option<String>,
    pub allowed_tools: Vec<String>,
    pub connector: Option<AgentConnector>,
    pub inputs: Vec<ToolInputInfo>,
    pub outputs: Vec<ToolOutputInfo>,
    pub prompt_text: Option<String>,
    pub model_parameters: Option<String>,
}

#[derive(Clone, Default, Debug)]
pub struct TopicActionNode {
    pub kind: String,
    pub id: String,
    pub display_name: String,
    pub properties: Vec<(String, String)>,
    pub children: Vec<TopicActionNode>,
    pub branch_label: Option<String>,
}

#[derive(Default)]
pub struct ToolDetails {
    pub action_kind: String,
    pub connection_reference: String,
    pub operation_id: String,
    pub flow_id: String,
    pub model_display_name: String,
    pub model_description: String,
    pub response_activity: String,
    pub response_mode: String,
    pub output_mode: String,
    pub trigger_condition: String,
    pub operation_details_kind: String,
    pub connection_mode: String,
    pub tool_filter_kind: String,
    pub allowed_tools: Vec<String>,
    pub inputs: Vec<ToolInputInfo>,
    pub outputs: Vec<ToolOutputInfo>,
}

pub struct ConnectedAgentDetails {
    pub bot_schema_name: String,
    pub history_type: String,
    pub model_display_name: String,
    pub model_description: String,
}

/// C# `string.IsNullOrEmpty(s) ? a : b` helper.
fn ne(s: &str) -> bool {
    !s.is_empty()
}

fn opt_ne(s: &Option<String>) -> bool {
    s.as_deref().is_some_and(ne)
}

/// Stable sort by a string key with the culture comparison (LINQ OrderBy).
pub fn order_by<T>(v: &mut [T], key: impl Fn(&T) -> String) {
    v.sort_by(|a, b| culture_cmp(&key(a), &key(b)));
}

// ----- configuration.json (Newtonsoft: property names are case-insensitive) -----

fn get_ci<'a>(v: &'a Value, key: &str) -> Option<&'a Value> {
    v.as_object()?
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(key))
        .map(|(_, v)| v)
}

fn cfg_bool(cfg: &Option<Value>, path: &[&str]) -> bool {
    let mut v = match cfg {
        Some(v) => v,
        None => return false,
    };
    for p in path {
        match get_ci(v, p) {
            Some(n) => v = n,
            None => return false,
        }
    }
    v.as_bool().unwrap_or(false)
}

fn cfg_str(cfg: &Option<Value>, path: &[&str]) -> Option<String> {
    let mut v = cfg.as_ref()?;
    for p in path {
        v = get_ci(v, p)?;
    }
    match v {
        Value::String(s) => Some(s.clone()),
        Value::Null => None,
        other => Some(other.to_string()),
    }
}

impl Agent {
    fn bot_components_of(&self, kind: i32, sub: &str) -> Vec<&BotComponent> {
        let prefix = format!("{}.{}.", self.schema_name, sub);
        self.bot_components
            .iter()
            .filter(|b| b.component_type == kind && b.schema_name.starts_with(&prefix))
            .collect()
    }

    pub fn topics(&self) -> Vec<&BotComponent> {
        self.bot_components_of(9, "topic")
    }

    pub fn knowledge(&self) -> Vec<&BotComponent> {
        self.bot_components
            .iter()
            .filter(|b| b.component_type == 16)
            .collect()
    }

    pub fn tools(&self) -> Vec<&BotComponent> {
        let c = format!("{}.component.", self.schema_name);
        let a = format!("{}.action.", self.schema_name);
        self.bot_components
            .iter()
            .filter(|b| {
                b.component_type == 9
                    && (b.schema_name.starts_with(&c) || b.schema_name.starts_with(&a))
                    && b.topic_kind() == "TaskDialog"
            })
            .collect()
    }

    pub fn connected_agents(&self) -> Vec<&BotComponent> {
        self.bot_components
            .iter()
            .filter(|b| {
                b.component_type == 9 && b.schema_name.contains(".InvokeConnectedAgentTaskAction.")
            })
            .collect()
    }

    pub fn all_connected_agent_infos(&self) -> Vec<ConnectedAgentInfo> {
        self.connected_agents()
            .into_iter()
            .map(|c| {
                let d = c.connected_agent_details();
                ConnectedAgentInfo {
                    name: if ne(&d.model_display_name) {
                        d.model_display_name
                    } else {
                        c.name.clone()
                    },
                    bot_schema_name: d.bot_schema_name,
                    description: if ne(&d.model_description) {
                        d.model_description
                    } else {
                        c.description.clone().unwrap_or_default()
                    },
                    history_type: d.history_type,
                    connection_type: "Child Agent".into(),
                }
            })
            .collect()
    }

    pub fn all_tool_infos(&self) -> Vec<AgentToolInfo> {
        let mut result = Vec::new();
        for tool in self.tools() {
            let d = tool.tool_details();
            let tool_type = match d.action_kind.as_str() {
                "InvokeConnectorTaskAction" => "Connector".to_string(),
                "InvokeFlowTaskAction" => "Flow".to_string(),
                "InvokeExternalAgentTaskAction"
                    if d.operation_details_kind == "ModelContextProtocolMetadata" =>
                {
                    "MCP Server".to_string()
                }
                "InvokeExternalAgentTaskAction" => "External Agent".to_string(),
                other => other.to_string(),
            };
            let connector = if ne(&d.connection_reference) {
                self.connection_references
                    .iter()
                    .find(|cr| {
                        cr.logical_name
                            .as_deref()
                            .is_some_and(|l| l.eq_ignore_ascii_case(&d.connection_reference))
                    })
                    .and_then(|cr| {
                        let cid = cr.custom_connector_id.clone().unwrap_or_default();
                        self.connectors.iter().find(|c| {
                            c.id.as_deref()
                                .is_some_and(|i| i.eq_ignore_ascii_case(&cid))
                        })
                    })
                    .cloned()
            } else {
                None
            };
            result.push(AgentToolInfo {
                name: if ne(&d.model_display_name) {
                    d.model_display_name.clone()
                } else {
                    tool.name.clone()
                },
                tool_type,
                available_to: self.name.clone(),
                trigger: if d.trigger_condition == "false" {
                    "None".into()
                } else {
                    "By agent".into()
                },
                enabled: tool.state_code == 0,
                description: if ne(&d.model_description) {
                    d.model_description.clone()
                } else {
                    tool.description.clone().unwrap_or_default()
                },
                connection_reference: Some(d.connection_reference.clone()),
                operation_id: Some(d.operation_id.clone()),
                // GetToolDetails returns "" when there is no flowId; the C#
                // code checks `FlowId != null`, so "" counts as a value.
                flow_id: Some(d.flow_id.clone()),
                agent_flow_name: None,
                response_activity: Some(d.response_activity.clone()),
                response_mode: Some(d.response_mode.clone()),
                output_mode: Some(d.output_mode.clone()),
                operation_details_kind: Some(d.operation_details_kind.clone()),
                connection_mode: Some(d.connection_mode.clone()),
                tool_filter_kind: Some(d.tool_filter_kind.clone()),
                allowed_tools: d.allowed_tools.clone(),
                connector,
                inputs: d.inputs,
                outputs: d.outputs,
                prompt_text: None,
                model_parameters: None,
            });
        }

        for plugin in &self.ai_plugins {
            if plugin.plugin_type != 0 {
                continue;
            }
            let operation = self
                .ai_plugin_operations
                .iter()
                .find(|op| op.ai_plugin_name == plugin.name);
            let model = operation
                .and_then(|o| o.ai_model_id.as_deref())
                .and_then(|id| {
                    let id = trim_braces(id);
                    self.ai_models
                        .iter()
                        .find(|m| trim_braces(&m.id()).eq_ignore_ascii_case(id))
                });
            let custom_api = operation
                .and_then(|o| o.custom_api_unique_name.as_ref())
                .and_then(|u| {
                    self.custom_apis
                        .iter()
                        .find(|c| c.unique_name.as_ref() == Some(u))
                });
            let mut inputs = Vec::new();
            let mut outputs = Vec::new();
            if let Some(api) = custom_api {
                let mut req: Vec<_> = api.request_parameters.iter().collect();
                order_by(&mut req, |p| p.name.clone().unwrap_or_default());
                for p in req {
                    inputs.push(ToolInputInfo {
                        name: p.display_name.clone(),
                        description: p.description.clone(),
                        data_type: Some(custom_api_type_name(p.kind)),
                        is_required: !p.is_optional,
                        fill_using: Some("Dynamically fill with AI".into()),
                    });
                }
                let mut res: Vec<_> = api.response_properties.iter().collect();
                order_by(&mut res, |p| p.name.clone().unwrap_or_default());
                for p in res {
                    outputs.push(ToolOutputInfo {
                        name: p.display_name.clone(),
                        description: p.description.clone(),
                        data_type: Some(custom_api_type_name(p.kind)),
                    });
                }
            }
            let mut prompt_text = None;
            let mut model_params = None;
            let mut model_inputs: Option<Vec<ToolInputInfo>> = None;
            if let Some(m) = model {
                prompt_text = Some(m.prompt());
                model_inputs = Some(
                    m.inputs()
                        .into_iter()
                        .map(|i| ToolInputInfo {
                            name: Some(if i.text.is_empty() { i.id } else { i.text }),
                            description: Some(String::new()),
                            data_type: Some(if i.kind.is_empty() {
                                "text".into()
                            } else {
                                i.kind
                            }),
                            is_required: true,
                            fill_using: Some("Dynamically fill with AI".into()),
                        })
                        .collect(),
                );
                if let Some(mp) = m
                    .custom_configuration()
                    .as_ref()
                    .and_then(|c| c.get("modelParameters"))
                {
                    let tok = |v: Option<&Value>| match v {
                        Some(Value::String(s)) => s.clone(),
                        Some(Value::Null) | None => String::new(),
                        Some(Value::Bool(b)) => if *b { "True" } else { "False" }.into(),
                        Some(other) => other.to_string(),
                    };
                    model_params = Some(format!(
                        "Model: {}, Temperature: {}",
                        tok(mp.get("modelType")),
                        tok(mp.get("gptParameters").and_then(|g| g.get("temperature")))
                    ));
                }
            }
            if inputs.is_empty()
                && let Some(mi) = model_inputs
            {
                inputs = mi;
            }
            result.push(AgentToolInfo {
                name: plugin.human_name.clone().unwrap_or_default(),
                tool_type: "Prompt".into(),
                available_to: self.name.clone(),
                trigger: "None".into(),
                enabled: plugin.state_code == 0,
                description: model
                    .map(|m| m.name())
                    .or_else(|| plugin.model_name.clone())
                    .unwrap_or_default(),
                inputs,
                outputs,
                prompt_text,
                model_parameters: model_params,
                ..Default::default()
            });
        }
        order_by(&mut result, |t| t.name.clone());
        result
    }

    pub fn entities(&self) -> Vec<&BotComponent> {
        self.bot_components_of(11, "entity")
    }

    pub fn variables(&self) -> Vec<&BotComponent> {
        let c = format!("{}.component.", self.schema_name);
        let g = format!("{}.GlobalVariableComponent.", self.schema_name);
        self.bot_components
            .iter()
            .filter(|b| {
                b.component_type == 12
                    && (b.schema_name.starts_with(&c) || b.schema_name.starts_with(&g))
            })
            .collect()
    }

    pub fn triggers(&self) -> Vec<&BotComponent> {
        self.bot_components
            .iter()
            .filter(|b| b.component_type == 17)
            .collect()
    }

    pub fn file_knowledge(&self) -> Vec<&BotComponent> {
        self.bot_components
            .iter()
            .filter(|b| b.component_type == 14)
            .collect()
    }

    pub fn gpt_default(&self) -> Option<&BotComponent> {
        self.bot_components_of(15, "gpt").into_iter().next()
    }

    pub fn description(&self) -> Option<String> {
        self.gpt_default().and_then(|g| g.description.clone())
    }

    pub fn instructions(&self) -> String {
        self.gpt_default()
            .and_then(|g| g.yaml.as_ref())
            .and_then(|y| match y.get("instructions") {
                Some(Y::Scalar(s)) => Some(s.clone()),
                _ => None,
            })
            .unwrap_or_default()
    }

    /// GetSuggestedPrompts: title → text (a repeated title keeps its first
    /// place and takes the last text, as a Dictionary).
    pub fn suggested_prompts(&self) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = Vec::new();
        let Some(seq) = self
            .gpt_default()
            .and_then(|g| g.yaml.as_ref())
            .and_then(|y| y.seq("conversationStarters"))
        else {
            return out;
        };
        for cs in seq {
            let (Some(title), Some(text)) = (cs.s("title"), cs.s("text")) else {
                continue;
            };
            match out.iter_mut().find(|(k, _)| *k == title) {
                Some(e) => e.1 = text,
                None => out.push((title, text)),
            }
        }
        out
    }

    pub fn orchestration(&self) -> &'static str {
        if cfg_bool(
            &self.configuration,
            &["settings", "GenerativeActionsEnabled"],
        ) {
            "Enabled"
        } else {
            "Disabled"
        }
    }

    fn ai_model_value(&self, key: &str) -> Option<String> {
        self.gpt_default()?
            .yaml
            .as_ref()?
            .map("aISettings")?
            .map("model")?
            .s(key)
    }

    pub fn response_model(&self) -> String {
        self.ai_model_value("kind").unwrap_or_default()
    }

    pub fn response_model_display_name(&self) -> String {
        let kind = self.response_model();
        match kind.as_str() {
            "CustomModels" => "Custom Models",
            "CurrentModels" | "CurrentModelsNoKind" => "Current Models",
            "PreviewModels" => "Preview Models",
            "ExperimentalModels" => "Experimental Models",
            "TurboProductionModels" => "Turbo Production Models",
            "TurboPreviewModels" => "Turbo Preview Models",
            "TurboExperimentalModels" => "Turbo Experimental Models",
            "ReasoningProductionModels" => "Reasoning Production Models",
            "ReasoningPreviewModels" => "Reasoning Preview Models",
            "ReasoningExperimentalModels" => "Reasoning Experimental Models",
            "DeferredUpdateModels" => "Deferred Update Models",
            _ => return kind,
        }
        .to_string()
    }

    pub fn model_name_hint(&self) -> String {
        let hint = self.ai_model_value("modelNameHint").unwrap_or_default();
        match hint.as_str() {
            "GPT5Chat" => "GPT-5 Chat",
            "GPT5Auto" => "GPT-5 Auto",
            "GPT5Reasoning" => "GPT-5 Reasoning",
            "sonnet4-5" => "Claude Sonnet 4.5",
            "Sonnet46" => "Claude Sonnet 4.6",
            "opus4-1" => "Claude Opus 4.5",
            _ => return hint,
        }
        .to_string()
    }

    pub fn authentication_mode_display_name(&self) -> String {
        match self.authentication_mode {
            0 => "No authentication".into(),
            1 => "Only for Teams and Power Apps".into(),
            2 => "Microsoft Entra ID".into(),
            n => format!("Unknown ({n})"),
        }
    }

    pub fn authentication_trigger_display_name(&self) -> String {
        match self.authentication_trigger {
            0 => "Always".into(),
            1 => "As needed".into(),
            n => format!("Unknown ({n})"),
        }
    }

    pub fn language_display_name(&self) -> String {
        match self.language {
            1033 => "English (en-US)".into(),
            1031 => "German (de-DE)".into(),
            1036 => "French (fr-FR)".into(),
            1034 => "Spanish (es-ES)".into(),
            1040 => "Italian (it-IT)".into(),
            1041 => "Japanese (ja-JP)".into(),
            1042 => "Korean (ko-KR)".into(),
            1046 => "Portuguese (pt-BR)".into(),
            2052 => "Chinese Simplified (zh-CN)".into(),
            1028 => "Chinese Traditional (zh-TW)".into(),
            1043 => "Dutch (nl-NL)".into(),
            1053 => "Swedish (sv-SE)".into(),
            1044 => "Norwegian (nb-NO)".into(),
            1030 => "Danish (da-DK)".into(),
            1035 => "Finnish (fi-FI)".into(),
            n => format!("LCID {n}"),
        }
    }

    pub fn recognizer_display_name(&self) -> String {
        match cfg_str(&self.configuration, &["recognizer", "kind"]) {
            Some(k) if !k.is_empty() => k.replace("Recognizer", " Recognizer"),
            _ => "Unknown".into(),
        }
    }

    /// Settings from configuration.json (aISettings).
    pub fn ai_setting_bool(&self, key: &str) -> bool {
        cfg_bool(&self.configuration, &["aISettings", key])
    }
    pub fn content_moderation(&self) -> Option<String> {
        cfg_str(&self.configuration, &["aISettings", "contentModeration"])
    }
    pub fn generative_actions_enabled(&self) -> bool {
        cfg_bool(
            &self.configuration,
            &["settings", "GenerativeActionsEnabled"],
        )
    }

    pub fn dataverse_tables_for_knowledge(&self, k: &BotComponent) -> Vec<&DvTableSearchEntity> {
        let (_, skill) = k.knowledge_source_details();
        let Some(skill) = skill.filter(|s| !s.is_empty()) else {
            return Vec::new();
        };
        let Some(search) = self
            .dv_table_searches
            .iter()
            .find(|d| d.name.as_deref() == Some(skill.as_str()))
        else {
            return Vec::new();
        };
        self.dv_table_search_entities
            .iter()
            .filter(|e| e.dv_table_search_id == search.id)
            .collect()
    }

    pub fn synonyms_for_entity(&self, e: &DvTableSearchEntity) -> Vec<&CopilotSynonym> {
        self.copilot_synonyms
            .iter()
            .filter(|s| s.dv_table_search_entity_id == e.id)
            .collect()
    }

    pub fn knowledge_details_summary(&self, k: &BotComponent) -> String {
        if let Some(site) = k.knowledge_source_site().filter(|s| !s.is_empty()) {
            return site;
        }
        let tables = self.dataverse_tables_for_knowledge(k);
        tables
            .iter()
            .map(|t| t.name.clone().unwrap_or_default())
            .collect::<Vec<_>>()
            .join(", ")
    }
}

fn trim_braces(s: &str) -> &str {
    s.trim_matches(|c| c == '{' || c == '}')
}

fn custom_api_type_name(t: i32) -> String {
    match t {
        0 => "Boolean".into(),
        1 => "DateTime".into(),
        2 => "Decimal".into(),
        3 => "Entity".into(),
        4 => "EntityCollection".into(),
        5 => "EntityReference".into(),
        6 => "Float".into(),
        7 => "Integer".into(),
        8 => "Money".into(),
        9 => "Picklist".into(),
        10 => "String".into(),
        11 => "StringArray".into(),
        12 => "Guid".into(),
        n => format!("Type {n}"),
    }
}

static VARIABLE_REF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:Topic|Global|System)\.\w+(?:\.\w+)*").unwrap());
static INTERPOLATION_REF: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\{((?:Topic|Global|System)\.\w+(?:\.\w+)*)\}").unwrap());

fn binding<'a>(m: &'a Y, key: &str) -> Option<&'a [(Y, Y)]> {
    m.map(key)?.map("binding")?.as_map()
}

/// `activity.text` when activity is a mapping with text, else activity.ToString().
fn activity_text(act: &Y) -> String {
    match act {
        Y::Map(_) => act.s("text").unwrap_or_else(|| act.to_string()),
        other => other.to_string(),
    }
}

fn with_name(prefix: &str, name: &str) -> String {
    if name.is_empty() {
        prefix.to_string()
    } else {
        format!("{prefix} ({name})")
    }
}

pub fn extract_topic_name(schema: &str) -> String {
    match schema.rfind('.') {
        Some(i) => schema[i + 1..].to_string(),
        None => schema.to_string(),
    }
}

impl BotComponent {
    fn y(&self) -> Option<&Y> {
        self.yaml.as_ref()
    }

    pub fn topic_kind(&self) -> String {
        self.y()
            .and_then(|y| y.s("kind"))
            .unwrap_or_else(|| "Unknown".into())
    }

    pub fn model_description(&self) -> Option<String> {
        self.y()?.s("modelDescription")
    }

    pub fn start_behavior(&self) -> Option<String> {
        self.y()?.s("startBehavior")
    }

    pub fn trigger_type_for_topic(&self) -> String {
        let Some(y) = self.y() else {
            return "Unknown".into();
        };
        match y.map("beginDialog") {
            None => self.topic_kind(),
            Some(bd) => match bd.s("kind") {
                Some(k) => trigger_type_display_name(&k),
                None => "Unknown".into(),
            },
        }
    }

    pub fn trigger_queries(&self) -> Vec<String> {
        self.y()
            .and_then(|y| y.map("beginDialog"))
            .and_then(|b| b.map("intent"))
            .and_then(|i| i.seq("triggerQueries"))
            .map(|s| s.iter().map(|q| q.to_string()).collect())
            .unwrap_or_default()
    }

    pub fn topic_trigger_kind_raw(&self) -> Option<String> {
        self.y()?.map("beginDialog")?.s("kind")
    }

    pub fn topic_action_nodes(&self) -> Vec<TopicActionNode> {
        self.y()
            .and_then(|y| y.map("beginDialog"))
            .and_then(|b| b.seq("actions"))
            .map(parse_action_list)
            .unwrap_or_default()
    }

    pub fn component_type_display_name(&self) -> String {
        match self.component_type {
            9 => "Topic".into(),
            11 => "Entity".into(),
            12 => "Variable".into(),
            14 => "File Knowledge".into(),
            15 => "GPT".into(),
            16 => "Knowledge".into(),
            17 => "Trigger".into(),
            n => format!("Type {n}"),
        }
    }

    pub fn topic_variables(&self) -> Vec<(String, String)> {
        let mut vars = Vec::new();
        if let Some(y) = self.y() {
            collect_variables(y, &mut vars);
        }
        let mut seen = HashSet::new();
        let mut out: Vec<(String, String)> = vars
            .into_iter()
            .filter(|(v, c)| seen.insert(format!("{v}|{c}")))
            .collect();
        order_by(&mut out, |v| v.0.clone());
        out
    }

    /// GetTopicActionStepMap: action display name or id → step label ("2.1.3").
    /// Keys are compared case-insensitively; the first one wins.
    pub fn topic_action_step_map(&self) -> Vec<(String, String)> {
        let mut map = Vec::new();
        build_step_map(&self.topic_action_nodes(), "", 0, &mut map);
        map
    }

    pub fn input_type_properties(&self) -> Vec<TopicTypeProperty> {
        self.type_properties("inputType")
    }
    pub fn output_type_properties(&self) -> Vec<TopicTypeProperty> {
        self.type_properties("outputType")
    }

    fn type_properties(&self, key: &str) -> Vec<TopicTypeProperty> {
        let Some(props) = self
            .y()
            .and_then(|y| y.map(key))
            .and_then(|t| t.map("properties"))
            .and_then(Y::as_map)
        else {
            return Vec::new();
        };
        props
            .iter()
            .map(|(k, v)| TopicTypeProperty {
                name: k.to_string(),
                kind: match v {
                    Y::Scalar(s) => s.clone(),
                    Y::Map(_) => v
                        .s("kind")
                        .or_else(|| v.s("type"))
                        .unwrap_or_else(|| "Object".into()),
                    Y::Seq(_) => "Unknown".into(),
                },
            })
            .collect()
    }

    pub fn topic_calls(&self) -> Vec<TopicCallInfo> {
        let mut calls = Vec::new();
        if let Some(y) = self.y() {
            self.collect_topic_calls(y, &mut calls);
        }
        calls
    }

    fn collect_topic_calls(&self, node: &Y, calls: &mut Vec<TopicCallInfo>) {
        match node {
            Y::Map(m) => {
                if let Some(kind) = node.s("kind")
                    && (kind == "BeginDialog" || kind == "ReplaceDialog")
                    && let Some(dialog) = node.s("dialog")
                {
                    let mut call = TopicCallInfo {
                        source_topic_schema_name: self.schema_name.clone(),
                        source_topic_name: self.name.clone(),
                        target_topic_name: extract_topic_name(&dialog),
                        target_topic_schema_name: dialog,
                        call_kind: kind,
                        ..Default::default()
                    };
                    let put = |list: &mut Vec<(String, String)>, k: String, v: String| match list
                        .iter_mut()
                        .find(|(e, _)| *e == k)
                    {
                        Some(e) => e.1 = v,
                        None => list.push((k, v)),
                    };
                    for (k, v) in binding(node, "input").unwrap_or_default() {
                        put(&mut call.input_bindings, k.to_string(), v.to_string());
                    }
                    for (k, v) in binding(node, "output").unwrap_or_default() {
                        put(&mut call.output_bindings, k.to_string(), v.to_string());
                    }
                    calls.push(call);
                }
                for (_, v) in m {
                    self.collect_topic_calls(v, calls);
                }
            }
            Y::Seq(items) => {
                for i in items {
                    self.collect_topic_calls(i, calls);
                }
            }
            Y::Scalar(_) => {}
        }
    }

    pub fn variable_references(&self) -> Vec<VariableReference> {
        let mut refs = Vec::new();
        if let Some(y) = self.y() {
            collect_variable_refs(y, &mut refs);
        }
        let mut seen = HashSet::new();
        let mut out: Vec<VariableReference> = refs
            .into_iter()
            .filter(|r| seen.insert(format!("{}|{:?}|{}", r.variable_name, r.access, r.context)))
            .collect();
        order_by(&mut out, |r| r.variable_name.clone());
        out
    }

    /// (SourceKind, SkillConfiguration); (None, None) when there is no source.
    pub fn knowledge_source_details(&self) -> (Option<String>, Option<String>) {
        match self.y().and_then(|y| y.map("source")) {
            Some(src) => (Some(src.se("kind")), Some(src.se("skillConfiguration"))),
            None => (None, None),
        }
    }

    pub fn topic_file_name(&self) -> String {
        extract_topic_name(&self.schema_name)
    }

    pub fn knowledge_source_site(&self) -> Option<String> {
        self.y()?.map("source")?.s("site")
    }

    pub fn source_kind_display_name(&self) -> String {
        let (kind, _) = self.knowledge_source_details();
        match kind.as_deref() {
            Some("DataverseStructuredSearchSource") => "Dataverse".into(),
            Some("SharePointSearchSource") => "SharePoint".into(),
            Some("PublicSiteSearchSource") => "Public Website".into(),
            Some(k) => k.into(),
            None => "Unknown".into(),
        }
    }

    pub fn official_source_display_name(&self) -> String {
        match self.category.as_deref() {
            None | Some("") => String::new(),
            Some(c) if c.eq_ignore_ascii_case("Authoritative") => "Yes".into(),
            Some(_) => "No".into(),
        }
    }

    pub fn entity_items(&self) -> Vec<(String, String)> {
        self.y()
            .and_then(|y| y.seq("items"))
            .map(|items| {
                items
                    .iter()
                    .filter(|i| i.is_map())
                    .map(|i| (i.se("id"), i.se("displayName")))
                    .collect()
            })
            .unwrap_or_default()
    }

    pub fn entity_pattern(&self) -> Option<String> {
        self.y()?.s("pattern")
    }

    /// (Scope, AIVisibility, DataType, IsExternalInitializationAllowed)
    pub fn variable_details(&self) -> (String, String, String, bool) {
        let Some(y) = self.y() else {
            return (String::new(), String::new(), String::new(), false);
        };
        let scope = y.se("scope");
        let ai = y.se("aIVisibility");
        let data_type = if let Some(d) = y.s("displayNameForDataType") {
            d
        } else if let Some(dt) = y.get("dataType") {
            match dt {
                Y::Map(_) => dt.s("$kind").unwrap_or_else(|| dt.to_string()),
                other => other.to_string(),
            }
        } else {
            String::new()
        };
        // bool.TryParse: "true"/"false" in any case, with spaces around.
        let ext = y
            .s("isExternalInitializationAllowed")
            .is_some_and(|v| v.trim().eq_ignore_ascii_case("true"));
        (scope, ai, data_type, ext)
    }

    pub fn tool_details(&self) -> ToolDetails {
        let mut d = ToolDetails::default();
        let Some(y) = self.y() else {
            return d;
        };
        d.model_display_name = y.se("modelDisplayName");
        d.model_description = y.se("modelDescription");
        d.output_mode = y.se("outputMode");
        d.trigger_condition = y.se("triggerCondition");
        if let Some(r) = y.map("response") {
            d.response_activity = r.se("activity");
            d.response_mode = r.se("mode");
        }
        if let Some(a) = y.map("action") {
            d.action_kind = a.se("kind");
            d.connection_reference = a.se("connectionReference");
            d.operation_id = a.se("operationId");
            d.flow_id = a.se("flowId");
            if let Some(od) = a.map("operationDetails") {
                d.operation_details_kind = od.se("kind");
                if d.operation_id.is_empty()
                    && let Some(o) = od.s("operationId")
                {
                    d.operation_id = o;
                }
                if let Some(t) = od.map("tools") {
                    d.tool_filter_kind = t.se("kind");
                    if let Some(list) = t.seq("tools") {
                        d.allowed_tools = list.iter().map(|i| i.to_string()).collect();
                    }
                }
            }
            if let Some(cp) = a.map("connectionProperties") {
                d.connection_mode = cp.se("mode");
            }
        }
        if let Some(inputs) = y.seq("inputs") {
            for i in inputs.iter().filter(|i| i.is_map()) {
                d.inputs.push(ToolInputInfo {
                    name: Some(i.se("propertyName")),
                    description: Some(i.se("description")),
                    data_type: Some(i.se("entity")),
                    is_required: i
                        .s("isRequired")
                        .is_some_and(|r| r.eq_ignore_ascii_case("true")),
                    fill_using: Some("Dynamically fill with AI".into()),
                });
            }
        }
        if let Some(outputs) = y.seq("outputs") {
            for o in outputs.iter().filter(|o| o.is_map()) {
                d.outputs.push(ToolOutputInfo {
                    name: Some(o.se("propertyName")),
                    description: Some(o.se("description")),
                    data_type: None,
                });
            }
        }
        d
    }

    pub fn connected_agent_details(&self) -> ConnectedAgentDetails {
        let mut d = ConnectedAgentDetails {
            bot_schema_name: String::new(),
            history_type: String::new(),
            model_display_name: String::new(),
            model_description: String::new(),
        };
        if let Some(y) = self.y() {
            d.model_display_name = y.se("modelDisplayName");
            d.model_description = y.se("modelDescription");
            if let Some(a) = y.map("action") {
                d.bot_schema_name = a.se("botSchemaName");
                if let Some(h) = a.map("historyType") {
                    d.history_type = h.se("kind");
                }
            }
        }
        d
    }

    /// (TriggerKind, FlowId, TriggerConnectionType)
    pub fn trigger_details(&self) -> (String, String, String) {
        let Some(y) = self.y() else {
            return Default::default();
        };
        let (mut kind, mut flow, mut conn) = (String::new(), String::new(), String::new());
        if let Some(s) = y.map("externalTriggerSource") {
            kind = s.se("kind");
            flow = s.se("flowId");
        }
        if let Some(e) = y.map("extensionData") {
            conn = e.se("triggerConnectionType");
        }
        (kind, flow, conn)
    }
}

fn trigger_type_display_name(t: &str) -> String {
    match t {
        "OnRecognizedIntent" => "By agent",
        "OnEscalate" => "On Talk to Representative",
        "OnUnknownIntent" => "Unknown topic",
        "OnConversationStart" => "On Conversation Start",
        "OnSystemRedirect" | "OnRedirect" => "Redirect",
        "OnError" => "On Error",
        "OnSignIn" => "On Sign In",
        "OnSelectIntent" => "Selection",
        other => return other.to_string(),
    }
    .to_string()
}

fn parse_action_list(seq: &[Y]) -> Vec<TopicActionNode> {
    seq.iter()
        .filter(|i| i.is_map())
        .map(parse_action_node)
        .collect()
}

fn add_bindings(m: &Y, node: &mut TopicActionNode) {
    for (k, v) in binding(m, "input").unwrap_or_default() {
        node.properties.push((format!("Input: {k}"), v.to_string()));
    }
    for (k, v) in binding(m, "output").unwrap_or_default() {
        node.properties
            .push((format!("Output: {k}"), v.to_string()));
    }
}

fn parse_action_node(m: &Y) -> TopicActionNode {
    let mut node = TopicActionNode {
        kind: m.s("kind").unwrap_or_else(|| "Unknown".into()),
        id: m.se("id"),
        display_name: m.se("displayName"),
        ..Default::default()
    };
    match node.kind.as_str() {
        "SetVariable" => {
            if let Some(v) = m.s("variable") {
                node.properties.push(("Variable".into(), v));
            }
            if let Some(v) = m.s("value") {
                node.properties.push(("Value".into(), v));
            }
        }
        "Question" => {
            if let Some(a) = m.get("activity") {
                node.properties.push(("Question".into(), activity_text(a)));
            }
            if let Some(v) = m.s("variable") {
                node.properties.push(("Response Variable".into(), v));
            }
            if let Some(v) = m.s("questionType") {
                node.properties.push(("Question Type".into(), v));
            }
            if let Some(choices) = m.seq("choices") {
                let labels: Vec<String> = choices
                    .iter()
                    .map(|c| match c {
                        Y::Map(_) => c.s("displayName").unwrap_or_else(|| c.to_string()),
                        other => other.to_string(),
                    })
                    .collect();
                if !labels.is_empty() {
                    node.properties.push(("Choices".into(), labels.join(", ")));
                }
            }
        }
        "SendActivity" => {
            if let Some(a) = m.get("activity") {
                node.properties.push(("Message".into(), activity_text(a)));
            }
        }
        "BeginDialog" | "ReplaceDialog" => {
            if let Some(d) = m.s("dialog") {
                node.properties
                    .push(("Target Topic".into(), extract_topic_name(&d)));
            }
            add_bindings(m, &mut node);
        }
        "ConditionGroup" => {
            for c in m.seq("conditions").unwrap_or_default() {
                if !c.is_map() {
                    continue;
                }
                let expr = c.se("condition");
                let mut branch = TopicActionNode {
                    kind: "Branch".into(),
                    branch_label: Some(if expr.is_empty() {
                        "Else".into()
                    } else {
                        format!("If: {expr}")
                    }),
                    ..Default::default()
                };
                if let Some(acts) = c.seq("actions") {
                    branch.children = parse_action_list(acts);
                }
                node.children.push(branch);
            }
        }
        "ForEach" | "ForEachWithCondition" => {
            if let Some(i) = m.s("items") {
                node.properties.push(("Items".into(), i));
            }
            if let Some(acts) = m.seq("actions") {
                node.children = parse_action_list(acts);
            }
        }
        _ => add_bindings(m, &mut node),
    }
    node
}

fn build_step_map(
    nodes: &[TopicActionNode],
    prefix: &str,
    start: usize,
    map: &mut Vec<(String, String)>,
) -> usize {
    let mut index = start;
    let put = |map: &mut Vec<(String, String)>, k: &str, v: &str| {
        if !k.is_empty() && !map.iter().any(|(e, _)| e.eq_ignore_ascii_case(k)) {
            map.push((k.to_string(), v.to_string()));
        }
    };
    for n in nodes {
        if n.kind == "Branch" {
            index = build_step_map(&n.children, prefix, index, map);
        } else {
            index += 1;
            let label = if prefix.is_empty() {
                index.to_string()
            } else {
                format!("{prefix}.{index}")
            };
            put(map, &n.display_name, &label);
            put(map, &n.id, &label);
            if !n.children.is_empty() {
                build_step_map(&n.children, &label, 0, map);
            }
        }
    }
    index
}

/// Case-insensitive lookup in a step map.
pub fn step_lookup<'a>(map: &'a [(String, String)], key: &str) -> Option<&'a str> {
    map.iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(key))
        .map(|(_, v)| v.as_str())
}

fn display_or_id(m: &Y) -> String {
    let d = m.se("displayName");
    if d.is_empty() { m.se("id") } else { d }
}

fn collect_variables(node: &Y, vars: &mut Vec<(String, String)>) {
    match node {
        Y::Map(children) => {
            if node.s("kind").as_deref() == Some("SetVariable")
                && let Some(v) = node.s("variable")
            {
                vars.push((v, with_name("SetVariable", &display_or_id(node))));
            }
            if let Some(b) = binding(node, "output") {
                let ctx = with_name("Output binding", &display_or_id(node));
                for (_, v) in b {
                    let v = v.to_string();
                    if !v.starts_with('=') {
                        vars.push((v, ctx.clone()));
                    }
                }
            }
            if let Some(b) = binding(node, "input") {
                let ctx = with_name("Input binding", &display_or_id(node));
                for (_, v) in b {
                    let v = v.to_string();
                    if !v.starts_with('=') {
                        vars.push((v, ctx.clone()));
                    }
                }
            }
            if node.s("kind").as_deref() == Some("Question")
                && let Some(v) = node.s("variable")
            {
                vars.push((v, "Question response".into()));
            }
            for (_, v) in children {
                collect_variables(v, vars);
            }
        }
        Y::Seq(items) => items.iter().for_each(|i| collect_variables(i, vars)),
        Y::Scalar(_) => {}
    }
}

fn collect_variable_refs(node: &Y, refs: &mut Vec<VariableReference>) {
    let add = |refs: &mut Vec<VariableReference>, name: &str, access: Access, ctx: &str| {
        refs.push(VariableReference {
            variable_name: name.to_string(),
            access,
            context: ctx.to_string(),
        })
    };
    match node {
        Y::Map(children) => {
            if let Some(kind) = node.s("kind") {
                if kind == "SetVariable" {
                    let ctx = with_name("SetVariable", &node.se("displayName"));
                    if let Some(v) = node.s("variable") {
                        add(refs, &v, Access::Write, &ctx);
                    }
                    if let Some(v) = node.s("value") {
                        for m in VARIABLE_REF.find_iter(&v) {
                            add(refs, m.as_str(), Access::Read, &ctx);
                        }
                    }
                }
                if kind == "Question"
                    && let Some(v) = node.s("variable")
                {
                    add(refs, &v, Access::Write, "Question response");
                }
                if kind == "SendActivity"
                    && let Some(a) = node.get("activity")
                {
                    let text = activity_text(a);
                    for c in INTERPOLATION_REF.captures_iter(&text) {
                        add(refs, &c[1], Access::Read, "Message");
                    }
                }
                if kind == "ConditionGroup" {
                    for c in node.seq("conditions").unwrap_or_default() {
                        if c.is_map()
                            && let Some(e) = c.s("condition")
                        {
                            for m in VARIABLE_REF.find_iter(&e) {
                                add(refs, m.as_str(), Access::Read, "Condition");
                            }
                        }
                    }
                }
            }
            if let Some(b) = binding(node, "output") {
                let ctx = with_name("Output binding", &node.se("displayName"));
                for (_, v) in b {
                    let v = v.to_string();
                    if !v.starts_with('=') {
                        add(refs, &v, Access::Write, &ctx);
                    } else {
                        for m in VARIABLE_REF.find_iter(&v) {
                            add(refs, m.as_str(), Access::Read, &ctx);
                        }
                    }
                }
            }
            if let Some(b) = binding(node, "input") {
                let ctx = with_name("Input binding", &node.se("displayName"));
                for (_, v) in b {
                    let v = v.to_string();
                    for m in VARIABLE_REF.find_iter(&v) {
                        add(refs, m.as_str(), Access::Read, &ctx);
                    }
                }
            }
            for (_, v) in children {
                collect_variable_refs(v, refs);
            }
        }
        Y::Seq(items) => items.iter().for_each(|i| collect_variable_refs(i, refs)),
        Y::Scalar(_) => {}
    }
}

// ----- parsing (AgentParser) -----

fn int_at(n: &XNode, path: &str) -> i32 {
    n.text_at(path)
        .and_then(|t| t.trim().parse().ok())
        .unwrap_or(0)
}

fn root_named(data: &[u8], name: &str) -> Option<XNode> {
    let doc = xml::parse(bytes_to_string(data)).ok()?;
    let r = doc.root_element();
    (r.tag_name().name() == name).then_some(r)
}

/// `label/@description ?? @default` for display names and descriptions.
fn label_or_default(n: &XNode, path: &str) -> Option<String> {
    n.attr_at(&format!("{path}/label"), "description")
        .or_else(|| n.attr_at(path, "default"))
}

fn yaml_for(data: Option<&str>) -> Option<Y> {
    let text = data?;
    let y = yaml::load(&yaml::sanitize(text))?;
    y.is_map().then_some(y)
}

/// AgentParser: all agents of a solution package.
pub fn parse_agents(
    files: &SolutionFiles,
    customizations: Option<&Customizations>,
    ai_models: Vec<AiModel>,
) -> Vec<Agent> {
    let mut agents = Vec::new();
    for (path, data) in files.find_ordered("bots/", ".xml") {
        let Some(bot) = root_named(data, "bot") else {
            continue;
        };
        let config_path = path.replace("bot.xml", "configuration.json");
        let configuration = files
            .get_text(&config_path)
            .and_then(|t| serde_json::from_str::<Value>(&t).ok());
        agents.push(Agent {
            schema_name: bot.attr("schemaname").unwrap_or_default(),
            authentication_mode: int_at(&bot, "authenticationmode"),
            authentication_trigger: int_at(&bot, "authenticationtrigger"),
            icon_base64: bot.text_at("iconbase64"),
            is_customizable: int_at(&bot, "iscustomizable"),
            language: int_at(&bot, "language"),
            name: bot.text_at("name").unwrap_or_default(),
            runtime_provider: int_at(&bot, "runtimeprovider"),
            synchronization_status: bot.text_at("synchronizationstatus"),
            template: bot.text_at("template"),
            time_zone_rule_version_number: int_at(&bot, "timezoneruleversionnumber"),
            configuration,
            bot_components: Vec::new(),
            dv_table_searches: Vec::new(),
            dv_table_search_entities: Vec::new(),
            copilot_synonyms: Vec::new(),
            ai_plugins: Vec::new(),
            ai_plugin_operations: Vec::new(),
            custom_apis: Vec::new(),
            ai_models: Vec::new(),
            connectors: Vec::new(),
            connection_references: Vec::new(),
        });
    }

    for agent in agents.iter_mut() {
        let prefix = format!("botcomponents/{}.", agent.schema_name);
        for (path, data) in files.find_ordered(&prefix, "botcomponent.xml") {
            let mut bc = BotComponent::default();
            if let Some(n) = root_named(data, "botcomponent") {
                bc.schema_name = n.attr("schemaname").unwrap_or_default();
                bc.component_type = int_at(&n, "componenttype");
                bc.is_customizable = int_at(&n, "iscustomizable");
                bc.name = n.text_at("name").unwrap_or_default();
                bc.parent_bot_schema_name = n.text_at("parentbotid/schemaname");
                bc.state_code = int_at(&n, "statecode");
                bc.status_code = int_at(&n, "statuscode");
                bc.description = n.text_at("description");
                bc.category = n.text_at("category");
                if let Some(fd) = n.child("filedata") {
                    bc.file_data_mime_type = fd.attr("mimetype");
                    bc.file_data_name = Some(fd.inner_text());
                }
            }
            let data_path = path.replace("botcomponent.xml", "data");
            bc.yaml_data = files.get_text(&data_path);
            bc.yaml = yaml_for(bc.yaml_data.as_deref());
            agent.bot_components.push(bc);
        }
    }

    let dv_searches: Vec<DvTableSearch> = files
        .find_ordered("dvtablesearchs/", ".xml")
        .into_iter()
        .filter_map(|(_, d)| root_named(d, "dvtablesearch"))
        .map(|n| DvTableSearch {
            id: n.attr("dvtablesearchid"),
            name: n.text_at("name"),
            search_type: int_at(&n, "searchtype"),
            state_code: int_at(&n, "statecode"),
            status_code: int_at(&n, "statuscode"),
        })
        .collect();
    let dv_entities: Vec<DvTableSearchEntity> = files
        .find_ordered("dvtablesearchentities/", ".xml")
        .into_iter()
        .filter_map(|(_, d)| root_named(d, "dvtablesearchentity"))
        .map(|n| DvTableSearchEntity {
            id: n.attr("dvtablesearchentityid"),
            dv_table_search_id: n.text_at("dvtablesearch/dvtablesearchid"),
            entity_logical_name: n.text_at("entitylogicalname"),
            name: n.text_at("name"),
            state_code: int_at(&n, "statecode"),
            status_code: int_at(&n, "statuscode"),
        })
        .collect();
    let synonyms: Vec<CopilotSynonym> = files
        .find_ordered("copilotsynonyms/", ".xml")
        .into_iter()
        .filter_map(|(_, d)| root_named(d, "copilotsynonyms"))
        .map(|n| CopilotSynonym {
            id: n.attr("copilotsynonymsid"),
            column_logical_name: n.text_at("columnlogicalname"),
            description: label_or_default(&n, "description"),
            dv_table_search_entity_id: n.text_at("skillentity/dvtablesearchentityid"),
            state_code: int_at(&n, "statecode"),
            status_code: int_at(&n, "statuscode"),
        })
        .collect();
    let plugins: Vec<AiPlugin> = files
        .find_ordered("aiplugins/", ".xml")
        .into_iter()
        .filter_map(|(_, d)| root_named(d, "aiplugin"))
        .map(|n| AiPlugin {
            name: n.attr("name"),
            human_name: n.text_at("humanname"),
            model_name: n.text_at("modelname"),
            plugin_sub_type: int_at(&n, "pluginsubtype"),
            plugin_type: int_at(&n, "plugintype"),
            state_code: int_at(&n, "statecode"),
            status_code: int_at(&n, "statuscode"),
        })
        .collect();
    let operations: Vec<AiPluginOperation> = files
        .find_ordered("aipluginoperations/", ".xml")
        .into_iter()
        .filter_map(|(_, d)| root_named(d, "aipluginoperation"))
        .map(|n| AiPluginOperation {
            ai_plugin_name: n.attr("aiplugin.name"),
            operation_id: n.attr("operationid"),
            name: n.text_at("name"),
            ai_model_id: n.text_at("msdyn_aimodel/msdyn_aimodelid"),
            custom_api_unique_name: n.text_at("customapi/uniquename"),
            is_consequential: int_at(&n, "isconsequential"),
            state_code: int_at(&n, "statecode"),
            status_code: int_at(&n, "statuscode"),
        })
        .collect();
    let mut apis = Vec::new();
    for (path, data) in files.find_ordered("customapis/", "customapi.xml") {
        let Some(n) = root_named(data, "customapi") else {
            continue;
        };
        let mut api = CustomApi {
            unique_name: n.attr("uniquename"),
            name: n.text_at("name"),
            display_name: label_or_default(&n, "displayname"),
            description: label_or_default(&n, "description"),
            ..Default::default()
        };
        let dir = path.replace("customapi.xml", "");
        for (_, d) in files.find_ordered(&format!("{dir}customapirequestparameters/"), ".xml") {
            if let Some(p) = root_named(d, "customapirequestparameter") {
                api.request_parameters.push(CustomApiParameter {
                    unique_name: p.attr("uniquename"),
                    name: p.text_at("name"),
                    display_name: label_or_default(&p, "displayname"),
                    description: label_or_default(&p, "description"),
                    kind: int_at(&p, "type"),
                    is_optional: p.text_at("isoptional").as_deref() == Some("1"),
                });
            }
        }
        for (_, d) in files.find_ordered(&format!("{dir}customapiresponseproperties/"), ".xml") {
            if let Some(p) = root_named(d, "customapiresponseproperty") {
                api.response_properties.push(CustomApiParameter {
                    unique_name: p.attr("uniquename"),
                    name: p.text_at("name"),
                    display_name: label_or_default(&p, "displayname"),
                    description: label_or_default(&p, "description"),
                    kind: int_at(&p, "type"),
                    is_optional: false,
                });
            }
        }
        apis.push(api);
    }

    let mut connectors: Vec<AgentConnector> = Vec::new();
    let mut connection_refs: Vec<ConnectionReferenceDefinition> = Vec::new();
    if let Some(c) = customizations {
        connectors = c.connectors().into_iter().map(connector_from).collect();
        connection_refs = c.connection_references();
    }
    for c in connectors.iter_mut() {
        let Some(name) = c.name.clone().filter(|n| !n.is_empty()) else {
            continue;
        };
        c.open_api_definition_json =
            files.get_text(&format!("Connector/{name}_openapidefinition.json"));
        c.connection_parameters_json =
            files.get_text(&format!("Connector/{name}_connectionparameters.json"));
        c.policy_template_instances_json = files
            .get_text(&format!("Connector/{name}_policytemplateinstances.json"))
            .filter(|p| !p.trim().is_empty() && p.trim() != "null");
        for ext in ["Png", "png", "jpg", "jpeg", "svg"] {
            if let Some(b) = files.get(&format!("Connector/{name}_iconblob.{ext}")) {
                use base64::Engine;
                c.icon_blob_base64 = Some(base64::engine::general_purpose::STANDARD.encode(b));
                break;
            }
        }
    }

    for a in agents.iter_mut() {
        a.dv_table_searches = dv_searches.clone();
        a.dv_table_search_entities = dv_entities.clone();
        a.copilot_synonyms = synonyms.clone();
        a.ai_plugins = plugins.clone();
        a.ai_plugin_operations = operations.clone();
        a.custom_apis = apis.clone();
        a.ai_models = ai_models.clone();
        a.connectors = connectors.clone();
        a.connection_references = connection_refs.clone();
    }
    agents
}

fn connector_from(d: ConnectorDefinition) -> AgentConnector {
    AgentConnector {
        id: d.id,
        name: d.name,
        display_name: d.display_name,
        description: d.description,
        connector_type: d.connector_type,
        icon_brand_color: d.icon_brand_color,
        ..Default::default()
    }
}

#[allow(dead_code)]
fn _unused(s: &Option<String>) -> bool {
    opt_ne(s)
}
