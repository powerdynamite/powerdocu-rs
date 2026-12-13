//! Port of FlowEntity.cs, Trigger.cs, ActionGraph.cs, ConnectionReference.cs
//! and FlowParser.cs.

use serde_json::{Map, Value};

use super::expression::{Expression, Operand, json_prettify, jvalue_to_string};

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

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FlowType {
    #[default]
    CloudFlow,
    DesktopFlow,
    BusinessProcessFlow,
    Unknown,
}

#[derive(Debug, Clone, Default)]
pub struct Trigger {
    pub name: String,
    pub kind: String,
    pub connector: String,
    pub description: String,
    pub inputs: Vec<Expression>,
    pub recurrence: Vec<(String, String)>,
    pub properties: Vec<Expression>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionType {
    Connector,
    ConnectorReference,
}

impl ConnectionType {
    pub fn label(&self) -> &'static str {
        match self {
            ConnectionType::Connector => "Connector",
            ConnectionType::ConnectorReference => "ConnectorReference",
        }
    }
}

#[derive(Debug, Clone)]
pub struct ConnectionReference {
    pub name: String,
    pub source: String,
    pub id: String,
    pub logical_name: String,
    pub kind: ConnectionType,
}

/// ActionNode. Links to other nodes are indexes into `ActionGraph::nodes`.
#[derive(Debug, Clone, Default)]
pub struct ActionNode {
    pub name: String,
    pub description: String,
    /// The raw "expression" value (text, or indented JSON for an object).
    pub expression: String,
    pub action_expression: Option<Expression>,
    pub kind: String,
    pub inputs: String,
    pub connection: String,
    pub action_inputs: Vec<Expression>,
    pub neighbours: Vec<usize>,
    pub subactions: Vec<usize>,
    pub elseactions: Vec<usize>,
    /// Run-after conditions per neighbour (None if the JSON had none).
    pub run_after: Vec<(usize, Option<Vec<String>>)>,
    /// Case value per subaction of a Switch.
    pub switch_relationship: Vec<(usize, String)>,
    pub order: usize,
    pub parent: Option<usize>,
}

impl ActionNode {
    pub fn run_after_conditions(&self, next: usize) -> Option<&Vec<String>> {
        self.run_after
            .iter()
            .find(|r| r.0 == next)
            .and_then(|r| r.1.as_ref())
    }
    pub fn switch_value(&self, sub: usize) -> Option<&str> {
        self.switch_relationship
            .iter()
            .find(|r| r.0 == sub)
            .map(|r| r.1.as_str())
    }
}

#[derive(Debug, Clone, Default)]
pub struct ActionGraph {
    pub nodes: Vec<ActionNode>,
    pub roots: Vec<usize>,
}

impl ActionGraph {
    pub fn find(&self, name: &str) -> Option<usize> {
        self.nodes.iter().position(|n| n.name == name)
    }
    pub fn find_or_create(&mut self, name: &str) -> usize {
        if let Some(i) = self.find(name) {
            return i;
        }
        self.nodes.push(ActionNode {
            name: name.to_string(),
            ..Default::default()
        });
        self.nodes.len() - 1
    }
    fn add_edge(&mut self, from: usize, to: usize, conditions: Option<Vec<String>>) {
        if self.nodes[from].neighbours.contains(&to) {
            return;
        }
        self.nodes[from].neighbours.push(to);
        self.nodes[from].run_after.push((to, conditions));
    }
    /// getPrecedingNeighbours
    pub fn preceding(&self, node: usize) -> Vec<usize> {
        (0..self.nodes.len())
            .filter(|&i| self.nodes[i].neighbours.contains(&node))
            .collect()
    }
}

#[derive(Debug, Clone, Default)]
pub struct Flow {
    pub id: String,
    pub name: String,
    pub description: String,
    pub flow_type: FlowType,
    pub modern_flow_type: ModernFlowType,
    pub trigger: Option<Trigger>,
    pub actions: ActionGraph,
    pub connection_references: Vec<ConnectionReference>,
}

fn s(v: Option<&Value>) -> String {
    v.map(jvalue_to_string).unwrap_or_default()
}

/// FlowParser.extractConnectorName
pub fn extract_connector_name(c: &str) -> String {
    if c.starts_with('@') {
        c.replace("@parameters('$connections')['shared_", "")
            .replace("']['connectionId']", "")
    } else if c.contains("/providers/Microsoft.PowerApps/apis/shared_") {
        c.replace("/providers/Microsoft.PowerApps/apis/shared_", "")
            .split('_')
            .next()
            .unwrap_or("")
            .to_string()
    } else if let Some(rest) = c.strip_prefix("shared_") {
        rest.to_string()
    } else {
        c.to_string()
    }
}

/// FlowParser.parseInputObject
fn parse_input_object(
    inputs: &Map<String, Value>,
    list: &mut Vec<Expression>,
    kind: &str,
    conn: &mut String,
) {
    for (name, value) in inputs {
        if kind == "ParseJson" && name == "schema" {
            let mut e = Expression::new(name.as_str());
            e.operands
                .push(Operand::Str(json_prettify(&jvalue_to_string(value))));
            list.push(e);
        } else {
            list.push(Expression::parse(name, value));
            if name == "host" {
                let token = value
                    .get("connection")
                    .and_then(|c| c.get("name"))
                    .or_else(|| value.get("apiId"));
                if let Some(t) = token {
                    *conn = extract_connector_name(&jvalue_to_string(t));
                }
            }
        }
    }
}

struct Parser {
    flow: Flow,
    order_counter: usize,
}

impl Parser {
    fn parse_actions(
        &mut self,
        actions: &Map<String, Value>,
        parent: Option<usize>,
        is_else: bool,
        switch_value: Option<&str>,
    ) {
        for (name, details) in actions {
            let a = self.flow.actions.find_or_create(name);
            if let Some(props) = details.as_object() {
                for (pname, value) in props {
                    match pname.as_str() {
                        "expression" => match value {
                            Value::Object(m) => {
                                self.flow.actions.nodes[a].expression = jvalue_to_string(value);
                                for (k, v) in m {
                                    self.flow.actions.nodes[a].action_expression =
                                        Some(Expression::parse(k, v));
                                }
                            }
                            Value::Array(_) => {}
                            v => self.flow.actions.nodes[a].expression = jvalue_to_string(v),
                        },
                        "inputs" => match value {
                            Value::Object(m) => {
                                let kind = self.flow.actions.nodes[a].kind.clone();
                                let mut list =
                                    std::mem::take(&mut self.flow.actions.nodes[a].action_inputs);
                                let mut conn =
                                    std::mem::take(&mut self.flow.actions.nodes[a].connection);
                                parse_input_object(m, &mut list, &kind, &mut conn);
                                self.flow.actions.nodes[a].action_inputs = list;
                                self.flow.actions.nodes[a].connection = conn;
                            }
                            Value::Array(_) => {}
                            v => self.flow.actions.nodes[a].inputs = jvalue_to_string(v),
                        },
                        "actions" => {
                            if let Some(m) = value.as_object() {
                                self.parse_actions(m, Some(a), false, None);
                            }
                        }
                        "cases" => {
                            if let Some(cases) = value.as_object() {
                                for (_, c) in cases {
                                    let case = s(c.get("case"));
                                    if let Some(m) = c.get("actions").and_then(Value::as_object) {
                                        self.parse_actions(m, Some(a), false, Some(&case));
                                    }
                                }
                            }
                        }
                        "default" => {
                            if let Some(m) = value.get("actions").and_then(Value::as_object) {
                                self.parse_actions(m, Some(a), false, Some("default"));
                            }
                        }
                        "runAfter" => {
                            let has_values = match value {
                                Value::Object(m) => !m.is_empty(),
                                Value::Array(v) => !v.is_empty(),
                                _ => false,
                            };
                            if !has_values && parent.is_none() {
                                self.flow.actions.roots.push(a);
                            } else if let Some(m) = value.as_object() {
                                for (ra, cond) in m {
                                    let from = self.flow.actions.find_or_create(ra);
                                    let conditions = cond.as_array().map(|arr| {
                                        arr.iter().map(jvalue_to_string).collect::<Vec<_>>()
                                    });
                                    self.flow.actions.add_edge(from, a, conditions);
                                }
                            }
                        }
                        "else" => {
                            if let Some(m) = value.get("actions").and_then(Value::as_object) {
                                self.parse_actions(m, Some(a), true, None);
                            }
                        }
                        "type" => self.flow.actions.nodes[a].kind = jvalue_to_string(value),
                        "description" => {
                            self.flow.actions.nodes[a].description = jvalue_to_string(value)
                        }
                        _ => self.flow.actions.nodes[a]
                            .action_inputs
                            .push(Expression::parse(pname, value)),
                    }
                }
            }
            if let Some(p) = parent {
                let list = if is_else {
                    &mut self.flow.actions.nodes[p].elseactions
                } else {
                    &mut self.flow.actions.nodes[p].subactions
                };
                if !list.contains(&a) {
                    list.push(a);
                    self.flow.actions.nodes[a].parent = Some(p);
                }
                if let Some(v) = switch_value
                    && !self.flow.actions.nodes[p]
                        .switch_relationship
                        .iter()
                        .any(|r| r.0 == a)
                {
                    self.flow.actions.nodes[p]
                        .switch_relationship
                        .push((a, v.to_string()));
                }
            }
        }
    }

    fn update_order_numbers(&mut self, list: Vec<usize>) {
        for n in list {
            if self.flow.actions.nodes[n].order == 0 {
                self.flow.actions.nodes[n].order = self.order_counter;
                self.order_counter += 1;
                let node = &self.flow.actions.nodes[n];
                let (sub, els, nb) = (
                    node.subactions.clone(),
                    node.elseactions.clone(),
                    node.neighbours.clone(),
                );
                self.update_order_numbers(sub);
                self.update_order_numbers(els);
                self.update_order_numbers(nb);
            }
        }
    }
}

fn parse_trigger(name: &str, details: &Value) -> Trigger {
    let mut t = Trigger {
        name: name.to_string(),
        ..Default::default()
    };
    if let Some(props) = details.as_object() {
        for (pname, value) in props {
            match pname.as_str() {
                "description" => t.description = jvalue_to_string(value),
                "type" => t.kind = jvalue_to_string(value),
                "recurrence" => {
                    if let Some(m) = value.as_object() {
                        for (k, v) in m {
                            t.recurrence.push((k.clone(), jvalue_to_string(v)));
                        }
                    }
                }
                "inputs" => {
                    if let Some(m) = value.as_object() {
                        parse_input_object(m, &mut t.inputs, "trigger", &mut t.connector);
                    }
                }
                _ => t.properties.push(Expression::parse(pname, value)),
            }
        }
    }
    t
}

fn parse_connection_references(v: &Value) -> Vec<ConnectionReference> {
    let mut list = Vec::new();
    let Some(refs) = v
        .get("properties")
        .and_then(|p| p.get("connectionReferences"))
        .and_then(Value::as_object)
    else {
        return list;
    };
    for (key, d) in refs {
        if let Some(api) = d.get("api") {
            list.push(ConnectionReference {
                name: extract_connector_name(&s(api.get("name"))),
                source: s(d.get("runtimeSource")),
                id: String::new(),
                logical_name: s(d
                    .get("connection")
                    .and_then(|c| c.get("connectionReferenceLogicalName"))),
                kind: ConnectionType::ConnectorReference,
            });
        }
        if d.get("connectionName").is_some() {
            list.push(ConnectionReference {
                name: extract_connector_name(&s(d.get("id"))),
                source: s(d.get("source")),
                id: key.clone(),
                logical_name: String::new(),
                kind: ConnectionType::Connector,
            });
        }
    }
    list
}

/// FlowParser.parseFlow plus the name and ID fall-backs from the file name.
pub fn parse_flow(json: &str, file_name: &str) -> Option<Flow> {
    let v: Value = serde_json::from_str(json).ok()?;
    let props = v.get("properties");
    let def = props.and_then(|p| p.get("definition"));
    let flow_type = if v.get("schemaVersion").and_then(Value::as_str) == Some("1.0.0.0")
        || v.get("type").and_then(Value::as_str) == Some("Microsoft.Flow/flows")
    {
        FlowType::CloudFlow
    } else if v
        .get("schemaversion")
        .map(|s| jvalue_to_string(s).contains("ROBIN"))
        .unwrap_or(false)
    {
        FlowType::DesktopFlow
    } else {
        FlowType::Unknown
    };
    let mut p = Parser {
        flow: Flow {
            id: s(v.get("name")),
            name: s(props.and_then(|p| p.get("displayName")))
                .trim()
                .to_string(),
            description: s(def.and_then(|d| d.get("description"))),
            flow_type,
            ..Default::default()
        },
        order_counter: 1,
    };
    if matches!(flow_type, FlowType::CloudFlow | FlowType::Unknown) {
        if let Some((name, t)) = def
            .and_then(|d| d.get("triggers"))
            .and_then(Value::as_object)
            .and_then(|m| m.iter().next())
        {
            p.flow.trigger = Some(parse_trigger(name, t));
        }
        if let Some(actions) = def
            .and_then(|d| d.get("actions"))
            .and_then(Value::as_object)
        {
            p.parse_actions(actions, None, false, None);
        }
        let roots = p.flow.actions.roots.clone();
        p.update_order_numbers(roots);
        p.flow.connection_references = parse_connection_references(&v);
    }
    let mut flow = p.flow;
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
    Some(flow)
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = r#"{
      "name": "abc", "properties": { "displayName": "My Flow ",
        "connectionReferences": { "shared_commondataserviceforapps": {
            "api": {"name": "shared_commondataserviceforapps"},
            "connection": {"connectionReferenceLogicalName": "x_ref"},
            "runtimeSource": "embedded" } },
        "definition": {
          "triggers": { "manual": { "type": "Request", "kind": "Button",
             "inputs": {"schema": {"type": "object"}} } },
          "actions": {
            "Init": { "runAfter": {}, "type": "InitializeVariable",
              "inputs": {"variables": [{"name": "v", "type": "string", "value": "a"}]} },
            "Cond": { "runAfter": {"Init": ["Succeeded"]}, "type": "If",
              "expression": {"equals": ["@variables('v')", "a"]},
              "actions": { "Yes": { "runAfter": {}, "type": "Compose", "inputs": "1" } },
              "else": { "actions": { "No": { "runAfter": {}, "type": "Compose", "inputs": "2" } } } },
            "Get": { "runAfter": {"Cond": ["Failed"]}, "type": "OpenApiConnection",
              "inputs": {"host": {"connectionName": "shared_commondataserviceforapps",
                 "operationId": "GetItem", "apiId": "/providers/Microsoft.PowerApps/apis/shared_commondataserviceforapps"},
                 "parameters": {"entityName": "accounts"}} }
          } } } }"#;

    #[test]
    fn parses_actions_and_order() {
        let f = parse_flow(SAMPLE, "x.json").unwrap();
        assert_eq!(f.name, "My Flow");
        assert_eq!(f.flow_type, FlowType::Unknown);
        let a = &f.actions;
        assert_eq!(a.nodes.len(), 5);
        assert_eq!(a.roots, vec![a.find("Init").unwrap()]);
        let cond = &a.nodes[a.find("Cond").unwrap()];
        assert_eq!(cond.subactions.len(), 1);
        assert_eq!(cond.elseactions.len(), 1);
        assert!(cond.action_expression.is_some());
        let get = &a.nodes[a.find("Get").unwrap()];
        assert_eq!(get.connection, "commondataserviceforapps");
        let order: Vec<_> = ["Init", "Cond", "Yes", "No", "Get"]
            .iter()
            .map(|n| a.nodes[a.find(n).unwrap()].order)
            .collect();
        assert_eq!(order, vec![1, 2, 3, 4, 5]);
        assert_eq!(f.connection_references[0].name, "commondataserviceforapps");
        assert_eq!(f.trigger.as_ref().unwrap().properties[0].operator, "kind");
    }
}
