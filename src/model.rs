//! Data model of a documented solution.

#[derive(Debug, Default)]
pub struct Solution {
    pub unique_name: String,
    pub display_name: String,
    pub description: String,
    pub version: String,
    pub managed: bool,
    pub publisher: Publisher,
    pub components: Vec<Component>,
    pub missing_dependencies: Vec<Dependency>,
    pub tables: Vec<Table>,
    pub relationships: Vec<Relationship>,
    pub option_sets: Vec<OptionSet>,
    pub flows: Vec<Flow>,
    pub canvas_apps: Vec<CanvasApp>,
    pub model_driven_apps: Vec<ModelDrivenApp>,
    pub environment_variables: Vec<EnvironmentVariable>,
    pub connection_references: Vec<ConnectionReference>,
    pub security_roles: Vec<SecurityRole>,
    pub web_resources: Vec<WebResource>,
}

#[derive(Debug, Default)]
pub struct Publisher {
    pub unique_name: String,
    pub display_name: String,
    pub prefix: String,
    pub option_value_prefix: String,
}

#[derive(Debug)]
pub struct Component {
    pub type_name: String,
    pub name: String,
}

#[derive(Debug)]
pub struct Dependency {
    pub required_type: String,
    pub required_name: String,
    pub required_solution: String,
    pub dependent_type: String,
    pub dependent_name: String,
}

#[derive(Debug, Default)]
pub struct Table {
    pub schema_name: String,
    pub display_name: String,
    pub description: String,
    pub entity_set_name: String,
    pub ownership: String,
    pub is_activity: bool,
    pub audit_enabled: bool,
    pub change_tracking: bool,
    pub columns: Vec<Column>,
    pub forms: Vec<String>,
    pub views: Vec<String>,
}

#[derive(Debug, Default)]
pub struct Column {
    pub logical_name: String,
    pub display_name: String,
    pub data_type: String,
    pub required: bool,
    pub custom: bool,
    pub is_default: bool,
    pub max_length: Option<String>,
}

#[derive(Debug, Default)]
pub struct Relationship {
    pub name: String,
    pub kind: String,
    pub referenced: String,
    pub referencing: String,
    pub lookup: String,
    pub cascade_delete: String,
}

#[derive(Debug, Default)]
pub struct OptionSet {
    pub name: String,
    pub display_name: String,
    pub is_global: bool,
    pub options: Vec<(String, String)>,
}

#[derive(Debug, Default)]
pub struct Flow {
    pub id: String,
    pub name: String,
    pub description: String,
    pub trigger: Option<Action>,
    pub actions: Vec<Action>,
    /// connection reference key in the flow -> connector api name
    pub connectors: Vec<String>,
    pub parameters: Vec<(String, String)>,
}

#[derive(Debug, Default, Clone)]
pub struct Action {
    pub name: String,
    pub action_type: String,
    pub connector: Option<String>,
    pub operation: Option<String>,
    pub description: Option<String>,
    pub run_after: Vec<String>,
    pub expression: Option<String>,
    /// Child branches: (branch label, actions in order)
    pub branches: Vec<(String, Vec<Action>)>,
}

impl Action {
    pub fn count(&self) -> usize {
        1 + self
            .branches
            .iter()
            .map(|(_, a)| a.iter().map(Action::count).sum::<usize>())
            .sum::<usize>()
    }
}

#[derive(Debug, Default)]
pub struct CanvasApp {
    pub name: String,
    pub display_name: String,
    pub description: String,
    pub connectors: Vec<String>,
    pub tables: Vec<String>,
}

#[derive(Debug, Default)]
pub struct ModelDrivenApp {
    pub unique_name: String,
    pub display_name: String,
    pub tables: Vec<String>,
}

#[derive(Debug, Default)]
pub struct EnvironmentVariable {
    pub schema_name: String,
    pub display_name: String,
    pub description: String,
    pub var_type: String,
    pub default_value: Option<String>,
    pub required: bool,
}

#[derive(Debug, Default)]
pub struct ConnectionReference {
    pub logical_name: String,
    pub display_name: String,
    pub connector: String,
}

#[derive(Debug, Default)]
pub struct SecurityRole {
    pub name: String,
    pub privileges: Vec<(String, String)>,
}

#[derive(Debug, Default)]
pub struct WebResource {
    pub name: String,
    pub display_name: String,
    pub kind: String,
}
