//! Port of ClassicWorkflowEntity.cs, ClassicWorkflowXamlParser.cs and
//! CustomizationsEntity.getClassicWorkflows (classic workflows, Category 0).

use regex::Regex;
use roxmltree::Node;

use super::table::culture_cmp;
use crate::common::xml::{NodeExt, XNode, localized_map};

#[derive(Debug, Clone, Default)]
pub struct ClassicWorkflow {
    pub id: String,
    pub name: Option<String>,
    pub unique_name: Option<String>,
    pub description: Option<String>,
    pub primary_entity: Option<String>,
    pub category: i32,
    pub mode: i32,
    pub scope: i32,
    pub on_demand: bool,
    pub trigger_on_create: bool,
    pub trigger_on_delete: bool,
    pub trigger_on_update_attribute_list: Option<String>,
    pub state_code: i32,
    pub status_code: i32,
    pub introduced_version: Option<String>,
    pub is_customizable: bool,
    pub rank: i32,
    pub owner_id: Option<String>,
    pub xaml_file_name: Option<String>,
    pub localized_names: Vec<(String, String)>,
    pub descriptions: Vec<(String, String)>,
    pub steps: Vec<Step>,
    pub table_references: Vec<TableReference>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum StepType {
    CheckCondition,
    ConditionBranch,
    CreateRecord,
    UpdateRecord,
    SendEmail,
    Assign,
    ChangeStatus,
    Stop,
    ChildWorkflow,
    Wait,
    SetVisibility,
    SetDisplayMode,
    SetFieldRequired,
    SetAttributeValue,
    SetDefaultValue,
    SetMessage,
    #[default]
    Custom,
}

impl StepType {
    /// `ClassicWorkflowStepType.ToString()`
    pub fn enum_name(self) -> &'static str {
        match self {
            StepType::CheckCondition => "CheckCondition",
            StepType::ConditionBranch => "ConditionBranch",
            StepType::CreateRecord => "CreateRecord",
            StepType::UpdateRecord => "UpdateRecord",
            StepType::SendEmail => "SendEmail",
            StepType::Assign => "Assign",
            StepType::ChangeStatus => "ChangeStatus",
            StepType::Stop => "Stop",
            StepType::ChildWorkflow => "ChildWorkflow",
            StepType::Wait => "Wait",
            StepType::SetVisibility => "SetVisibility",
            StepType::SetDisplayMode => "SetDisplayMode",
            StepType::SetFieldRequired => "SetFieldRequired",
            StepType::SetAttributeValue => "SetAttributeValue",
            StepType::SetDefaultValue => "SetDefaultValue",
            StepType::SetMessage => "SetMessage",
            StepType::Custom => "Custom",
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct Step {
    pub step_id: Option<String>,
    pub name: Option<String>,
    pub step_type: StepType,
    pub target_entity: Option<String>,
    pub custom_activity_name: Option<String>,
    pub custom_activity_class: Option<String>,
    pub custom_activity_assembly: Option<String>,
    pub custom_activity_friendly_name: Option<String>,
    pub custom_activity_description: Option<String>,
    pub custom_activity_group_name: Option<String>,
    pub condition_description: Option<String>,
    pub condition_tree: Option<ConditionExpression>,
    pub step_description: Option<String>,
    pub fields: Vec<FieldAssignment>,
    pub child_steps: Vec<Step>,
    pub nesting_level: usize,
}

impl Step {
    pub fn step_type_label(&self) -> String {
        match self.step_type {
            StepType::CheckCondition => "Check Condition",
            StepType::ConditionBranch => "Condition Branch",
            StepType::CreateRecord => "Create Record",
            StepType::UpdateRecord => "Update Record",
            StepType::SendEmail => "Send Email",
            StepType::Assign => "Assign",
            StepType::ChangeStatus => "Change Status",
            StepType::Stop => "Stop",
            StepType::ChildWorkflow => "Child Workflow",
            StepType::Wait => "Wait",
            StepType::SetVisibility => "Set Visibility",
            StepType::SetDisplayMode => "Set Display Mode",
            StepType::SetFieldRequired => "Set Field Required",
            StepType::SetAttributeValue => "Set Attribute Value",
            StepType::SetDefaultValue => "Set Default Value",
            StepType::SetMessage => "Set Message",
            StepType::Custom => {
                return match self.custom_activity_name.as_deref() {
                    Some(n) if !n.is_empty() => n.to_string(),
                    _ => "Custom".to_string(),
                };
            }
        }
        .to_string()
    }
}

#[derive(Debug, Clone, Default)]
pub struct FieldAssignment {
    pub field_name: String,
    pub value: String,
    pub source_type: String,
}

fn fa(name: &str, value: impl Into<String>, source: &str) -> FieldAssignment {
    FieldAssignment {
        field_name: name.to_string(),
        value: value.into(),
        source_type: source.to_string(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReferenceType {
    Trigger,
    Create,
    Update,
    Read,
    Assign,
    ChangeStatus,
    ChildWorkflow,
    SendEmail,
}

impl ReferenceType {
    pub fn name(self) -> &'static str {
        match self {
            ReferenceType::Trigger => "Trigger",
            ReferenceType::Create => "Create",
            ReferenceType::Update => "Update",
            ReferenceType::Read => "Read",
            ReferenceType::Assign => "Assign",
            ReferenceType::ChangeStatus => "ChangeStatus",
            ReferenceType::ChildWorkflow => "ChildWorkflow",
            ReferenceType::SendEmail => "SendEmail",
        }
    }
}

#[derive(Debug, Clone)]
pub struct TableReference {
    pub table_logical_name: String,
    pub reference_type: ReferenceType,
}

/// Tree of a workflow condition. Leaves are comparisons; groups are AND/OR.
#[derive(Debug, Clone, Default)]
pub struct ConditionExpression {
    pub logical_operator: Option<String>,
    pub field: Option<String>,
    pub operator: Option<String>,
    pub value: Option<String>,
    pub children: Vec<ConditionExpression>,
}

impl ConditionExpression {
    pub fn is_leaf(&self) -> bool {
        self.logical_operator.as_deref().unwrap_or("").is_empty()
    }
    pub fn is_group(&self) -> bool {
        !self.is_leaf()
    }

    fn leaf_text(&self) -> String {
        let f = self.field.as_deref().unwrap_or("");
        let o = self.operator.as_deref().unwrap_or("");
        match self.value.as_deref() {
            None | Some("") => format!("{f} {o}"),
            Some(v) => format!("{f} {o} {v}"),
        }
    }

    pub fn to_flat_string(&self) -> String {
        if self.is_leaf() {
            return self.leaf_text();
        }
        let parts: Vec<String> = self
            .children
            .iter()
            .map(|c| {
                if c.is_group() && c.children.len() > 1 {
                    format!("({})", c.to_flat_string())
                } else {
                    c.to_flat_string()
                }
            })
            .collect();
        parts.join(&format!(
            " {} ",
            self.logical_operator.as_deref().unwrap_or("")
        ))
    }

    pub fn to_indented_lines(&self, base: usize) -> Vec<(usize, String)> {
        let mut lines = Vec::new();
        if self.is_leaf() {
            lines.push((base, self.leaf_text()));
        } else {
            let op = self.logical_operator.clone().unwrap_or_default();
            for (i, c) in self.children.iter().enumerate() {
                if c.is_group() {
                    lines.push((
                        base,
                        format!("Group ({}):", c.logical_operator.as_deref().unwrap_or("")),
                    ));
                    lines.extend(c.to_indented_lines(base + 1));
                } else {
                    lines.extend(c.to_indented_lines(base));
                }
                if i + 1 < self.children.len() {
                    lines.push((base, op.clone()));
                }
            }
        }
        lines
    }
}

impl ClassicWorkflow {
    pub fn display_name(&self) -> String {
        if let Some((_, n)) = self.localized_names.iter().find(|(k, _)| k == "1033") {
            return n.clone();
        }
        match self.name.as_deref() {
            Some(n) if !n.is_empty() => n.to_string(),
            _ => self.unique_name.clone().unwrap_or_else(|| self.id.clone()),
        }
    }

    pub fn state_label(&self) -> &'static str {
        match self.state_code {
            0 => "Draft",
            1 => "Active",
            2 => "Suspended",
            _ => "Unknown",
        }
    }

    pub fn mode_label(&self) -> &'static str {
        match self.mode {
            0 => "Background",
            1 => "Real-time",
            _ => "Unknown",
        }
    }

    pub fn scope_label(&self) -> &'static str {
        match self.scope {
            1 => "User",
            2 => "Business Unit",
            3 => "Parent-Child Business Units",
            4 => "Organization",
            _ => "Unknown",
        }
    }

    pub fn run_as_label(&self) -> &'static str {
        if self.rank == 1 {
            "Owner"
        } else {
            "Calling User"
        }
    }

    pub fn category_label(&self) -> String {
        match self.category {
            0 => "Workflow".into(),
            1 => "Dialog".into(),
            2 => "Business Rule".into(),
            3 => "Action".into(),
            4 => "Business Process Flow".into(),
            5 => "Modern Flow".into(),
            6 => "Desktop Flow".into(),
            c => format!("Unknown ({c})"),
        }
    }

    pub fn trigger_description(&self) -> String {
        let mut parts = Vec::new();
        if self.on_demand {
            parts.push("On-Demand".to_string());
        }
        if self.trigger_on_create {
            parts.push("Record Created".to_string());
        }
        if self.trigger_on_delete {
            parts.push("Record Deleted".to_string());
        }
        if let Some(l) = self
            .trigger_on_update_attribute_list
            .as_deref()
            .filter(|l| !l.is_empty())
        {
            parts.push(format!("Record Updated ({l})"));
        }
        if parts.is_empty() {
            "None".into()
        } else {
            parts.join(", ")
        }
    }
}

/// CustomizationsEntity.getClassicWorkflows
pub fn parse_classic_workflows(root: &XNode) -> Vec<ClassicWorkflow> {
    let mut out = Vec::new();
    for w in root.select_all("Workflows/Workflow") {
        let Some(cat) = w.text_at("Category") else {
            continue;
        };
        if cat != "0" {
            continue;
        }
        let int = |p: &str, d: i32| {
            w.text_at(p)
                .and_then(|t| t.trim().parse().ok())
                .unwrap_or(d)
        };
        let mut wf = ClassicWorkflow {
            id: w
                .attr("WorkflowId")
                .map(|s| s.trim_matches(|c| c == '{' || c == '}').to_string())
                .unwrap_or_default(),
            name: w.attr("Name"),
            xaml_file_name: w.text_at("XamlFileName"),
            primary_entity: w.text_at("PrimaryEntity"),
            unique_name: w.text_at("UniqueName").or_else(|| w.attr("Name")),
            category: 0,
            mode: int("Mode", 0),
            scope: int("Scope", 1),
            on_demand: w.is_one("OnDemand"),
            trigger_on_create: w.is_one("TriggerOnCreate"),
            trigger_on_delete: w.is_one("TriggerOnDelete"),
            trigger_on_update_attribute_list: w.text_at("TriggerOnUpdateAttributeList"),
            state_code: int("StateCode", 0),
            status_code: int("StatusCode", 0),
            introduced_version: w.text_at("IntroducedVersion"),
            is_customizable: w.is_one("IsCustomizable"),
            rank: int("Rank", 0),
            owner_id: w.text_at("OwnerId"),
            localized_names: localized_map(w.child("LocalizedNames")),
            descriptions: localized_map(w.child("Descriptions")),
            ..Default::default()
        };
        wf.description = wf
            .descriptions
            .iter()
            .find(|(k, _)| k == "1033")
            .or_else(|| wf.descriptions.first())
            .map(|(_, d)| d.clone());
        out.push(wf);
    }
    out.sort_by(|a, b| culture_cmp(&a.display_name(), &b.display_name()));
    out
}

/// Parse the XAML files of the classic workflows (SolutionDocumentationGenerator).
pub fn attach_xaml(
    workflows: &mut [ClassicWorkflow],
    files: &std::collections::BTreeMap<String, String>,
) {
    for wf in workflows.iter_mut() {
        let Some(x) = wf.xaml_file_name.clone().filter(|x| !x.is_empty()) else {
            continue;
        };
        let normalized = x.trim_start_matches('/').to_string();
        let file_name = normalized
            .rsplit(['/', '\\'])
            .next()
            .unwrap_or("")
            .to_lowercase();
        if let Some((_, content)) = files.iter().find(|(k, _)| {
            k.eq_ignore_ascii_case(&normalized) || k.to_lowercase().ends_with(&file_name)
        }) {
            let content = content.clone();
            parse_classic_workflow_xaml(wf, &content);
        }
    }
}

// ───────────────────────────── XAML parser ─────────────────────────────

type N<'a> = Node<'a, 'a>;

fn lname<'a>(n: N<'a>) -> &'a str {
    if n.is_element() {
        n.tag_name().name()
    } else {
        ""
    }
}

fn attr(n: N, local: &str) -> Option<String> {
    n.attributes()
        .find(|a| a.name() == local)
        .map(|a| a.value().to_string())
}

fn inner_text(n: N) -> String {
    n.descendants()
        .filter(|d| d.is_text())
        .map(|d| d.text().unwrap_or(""))
        .collect()
}

fn trim_brackets(s: &str) -> &str {
    s.trim_matches(|c| c == '[' || c == ']')
}

fn nonempty(s: &Option<String>) -> bool {
    s.as_deref().is_some_and(|s| !s.is_empty())
}

/// Dictionary with OrdinalIgnoreCase keys that keeps insertion order.
#[derive(Default)]
struct CiMap<V> {
    items: Vec<(String, V)>,
}

impl<V: Clone> CiMap<V> {
    fn get(&self, k: &str) -> Option<&V> {
        self.items
            .iter()
            .find(|(key, _)| key.eq_ignore_ascii_case(k))
            .map(|(_, v)| v)
    }
    fn set(&mut self, k: &str, v: V) {
        if let Some(e) = self
            .items
            .iter_mut()
            .find(|(key, _)| key.eq_ignore_ascii_case(k))
        {
            e.1 = v;
        } else {
            self.items.push((k.to_string(), v));
        }
    }
    fn contains(&self, k: &str) -> bool {
        self.get(k).is_some()
    }
}

struct Parser {
    vars: CiMap<String>,
    conds: CiMap<ConditionExpression>,
}

pub fn parse_classic_workflow_xaml(wf: &mut ClassicWorkflow, xaml: &str) {
    if xaml.is_empty() {
        return;
    }
    let Ok(doc) = roxmltree::Document::parse_with_options(
        xaml,
        roxmltree::ParsingOptions {
            allow_dtd: true,
            ..Default::default()
        },
    ) else {
        return;
    };
    let root = doc.root_element();
    let workflow_node = find_workflow_node(root).unwrap_or(root);
    let mut p = Parser {
        vars: CiMap::default(),
        conds: CiMap::default(),
    };
    p.build_variable_map(workflow_node);
    let mut steps = Vec::new();
    p.parse_steps_recursive(workflow_node, &mut steps, 0);
    wf.steps = steps;
    p.build_table_references(wf);
}

fn find_workflow_node(root: N) -> Option<N> {
    for c in root.children() {
        if lname(c) == "Workflow" {
            return Some(c);
        }
        if let Some(f) = find_workflow_node(c) {
            return Some(f);
        }
    }
    None
}

fn get_argument_value(n: N, key: &str) -> Option<String> {
    for c in n.children() {
        if lname(c) == "ActivityReference.Arguments" {
            for a in c.children() {
                if attr(a, "Key").as_deref() == Some(key) {
                    return Some(trim_brackets(inner_text(a).trim()).to_string());
                }
            }
        }
    }
    None
}

fn re(p: &str) -> Regex {
    Regex::new(p).unwrap()
}

fn extract_literal_from_create_crm_type(raw: &str) -> Option<String> {
    if raw.is_empty() {
        return None;
    }
    re(r#"WorkflowPropertyType\.\w+,\s*"([^"]*)"\s*(?:,\s*"[^"]*")?"#)
        .captures(raw)
        .map(|c| c[1].to_string())
}

fn extract_variable_from_params(raw: &str) -> Option<String> {
    re(r"\{\s*(\w+)\s*\}")
        .captures(raw)
        .map(|c| c[1].to_string())
}

fn all_params(raw: &str) -> Vec<String> {
    match re(r"\{(.+)\}").captures(raw) {
        Some(c) => c[1]
            .split(',')
            .map(|p| p.trim().to_string())
            .filter(|p| !p.is_empty())
            .collect(),
        None => Vec::new(),
    }
}

fn human_operator(op: &str) -> String {
    match op {
        "Equal" => "Equals",
        "NotEqual" => "Does Not Equal",
        "GreaterThan" => ">",
        "LessThan" => "<",
        "GreaterEqual" | "GreaterOrEqual" => ">=",
        "LessEqual" | "LessOrEqual" => "<=",
        "NotNull" => "Contains Data",
        "Null" => "Does Not Contain Data",
        "In" => "Is In",
        "NotIn" => "Is Not In",
        "Like" => "Like",
        "NotLike" => "Not Like",
        "BeginsWith" => "Begins With",
        "EndsWith" => "Ends With",
        "Contains" => "Contains",
        "DoesNotContain" => "Does Not Contain",
        "DoesNotBeginWith" => "Does Not Begin With",
        "DoesNotEndWith" => "Does Not End With",
        other => other,
    }
    .to_string()
}

fn extract_type_name(aqn: &str) -> String {
    let full = aqn.split(',').next().unwrap_or("").trim();
    full.rsplit('.').next().unwrap_or(full).to_string()
}

fn display_name_description(n: N) -> Option<String> {
    let d = attr(n, "DisplayName").filter(|d| !d.is_empty())?;
    if let Some(i) = d.find(':') {
        let desc = d[i + 1..].trim();
        if !desc.is_empty() {
            return Some(desc.to_string());
        }
    }
    Some(d)
}

fn step_id_from_display_name(n: N) -> Option<String> {
    let d = attr(n, "DisplayName").filter(|d| !d.is_empty())?;
    Some(match d.find(':') {
        Some(i) => d[..i].trim().to_string(),
        None => d,
    })
}

fn extract_step_description(step_node: N) -> Option<String> {
    let mut seq = step_node.parent();
    for _ in 0..2 {
        let s = seq?;
        if lname(s) == "Sequence" {
            for c in s.children() {
                if lname(c) == "Sequence.Variables" {
                    for v in c.children() {
                        if lname(v) == "Variable"
                            && attr(v, "Name").as_deref() == Some("stepLabelDescription")
                            && let Some(d) = attr(v, "Default").filter(|d| !d.is_empty())
                        {
                            return Some(d);
                        }
                    }
                }
            }
            return None;
        }
        seq = s.parent();
    }
    None
}

fn find_option_set_value(n: N) -> Option<String> {
    if lname(n) == "OptionSetValue" {
        return attr(n, "Value");
    }
    n.children().find_map(find_option_set_value)
}

fn extract_option_set_value(n: N, prop: &str) -> Option<String> {
    for c in n.children() {
        let l = lname(c);
        if l == format!("SetState.{prop}") || l.ends_with(&format!(".{prop}")) {
            return find_option_set_value(c);
        }
    }
    None
}

fn find_reference_literal_value(n: N) -> Option<String> {
    if lname(n) == "ReferenceLiteral"
        && let Some(v) = attr(n, "Value").filter(|v| !v.is_empty())
    {
        return Some(match v.find(':') {
            Some(i) => v[i + 1..].to_string(),
            None => v,
        });
    }
    n.children().find_map(find_reference_literal_value)
}

fn extract_target_type_name(n: N) -> Option<String> {
    for c in n.children() {
        let l = lname(c);
        if l == "SetEntityProperty.TargetType" || l.ends_with(".TargetType") {
            return find_reference_literal_value(c);
        }
    }
    None
}

fn find_property_node<'a>(n: N<'a>, key: &str) -> Option<N<'a>> {
    for c in n.children() {
        if lname(c) == "ActivityReference.Properties" {
            for p in c.children() {
                if attr(p, "Key").as_deref() == Some(key) {
                    return Some(p);
                }
            }
        }
        if attr(c, "Key").as_deref() == Some(key) {
            return Some(c);
        }
    }
    None
}

fn is_skippable(n: N) -> bool {
    matches!(
        lname(n),
        "Variable"
            | "Members"
            | "Property"
            | "VisualBasic.Settings"
            | "Persist"
            | "GetEntityProperty"
            | "RetrieveEntity"
            | "SetEntityProperty"
    )
}

const EMAIL_LABELS: &[(&str, &str)] = &[
    ("from", "From"),
    ("to", "To"),
    ("cc", "CC"),
    ("bcc", "BCC"),
    ("subject", "Subject"),
    ("description", "Body"),
    ("regardingobjectid", "Regarding"),
    ("prioritycode", "Priority"),
    ("deliveryprioritycode", "Delivery Priority"),
    ("directioncode", "Direction"),
    ("transactioncurrencyid", "Currency"),
];

const EMAIL_SKIP: &[&str] = &[
    "correlatedsubjectchanged",
    "followemailuserpreference",
    "isduplicatesenderunresolved",
    "notifications",
];

fn is_custom_aqn(aqn: &str) -> bool {
    !aqn.starts_with("Microsoft.Crm.Workflow") && !aqn.starts_with("Microsoft.Xrm.Sdk")
}

impl Parser {
    fn build_variable_map(&mut self, node: N) {
        let ln = lname(node);
        if ln == "GetEntityProperty" {
            let a = attr(node, "Attribute");
            let entity_name = attr(node, "EntityName");
            let value_var = attr(node, "Value");
            if let (Some(v), Some(a)) = (
                value_var.filter(|s| !s.is_empty()),
                a.filter(|s| !s.is_empty()),
            ) {
                let var_name = trim_brackets(&v).to_string();
                let mut entity_part = match entity_name.filter(|s| !s.is_empty()) {
                    Some(e) => format!("{e}."),
                    None => String::new(),
                };
                let entity_ref = attr(node, "Entity").unwrap_or_default();
                if entity_ref.contains("related_")
                    && let Some(c) = re(r"related_[^#]*#(\w+)").captures(&entity_ref)
                {
                    entity_part = format!("{} (Related).", &c[1]);
                }
                self.vars.set(&var_name, format!("{{{entity_part}{a}}}"));
            }
        }

        if ln == "ActivityReference" {
            let aqn = attr(node, "AssemblyQualifiedName");
            if let Some(aqn) = aqn {
                if aqn.contains("EvaluateExpression") {
                    let op = get_argument_value(node, "ExpressionOperator");
                    let result = get_argument_value(node, "Result").filter(|s| !s.is_empty());
                    let params = get_argument_value(node, "Parameters").unwrap_or_default();
                    match (op.as_deref(), result) {
                        (Some("CreateCrmType"), Some(r)) => {
                            if let Some(l) = extract_literal_from_create_crm_type(&params)
                                .filter(|l| !l.is_empty())
                            {
                                self.vars.set(&r, format!("\"{l}\""));
                            }
                        }
                        (Some("SelectFirstNonNull"), Some(r)) => {
                            if let Some(src) = extract_variable_from_params(&params)
                                && let Some(v) = self.vars.get(&src).cloned()
                            {
                                self.vars.set(&r, v);
                            }
                        }
                        (Some("Add"), Some(r)) => {
                            if let Some(res) = self.resolve_add_expression(&params) {
                                self.vars.set(&r, res);
                            }
                        }
                        (Some(op), Some(r)) if !op.is_empty() => {
                            let label = match op {
                                "RetrieveCurrentTime" => Some("{Process.Execution Time}"),
                                "RetrieveActivityCount" => Some("{Process.Activity Count}"),
                                "RetrieveUserId" => Some("{Process.Initiating User}"),
                                _ => None,
                            };
                            if let Some(l) = label {
                                self.vars.set(&r, l.to_string());
                            }
                        }
                        _ => {}
                    }
                } else if aqn.contains("ConvertCrmXrmTypes") {
                    let value_var = get_argument_value(node, "Value").filter(|s| !s.is_empty());
                    let result = get_argument_value(node, "Result").filter(|s| !s.is_empty());
                    if let (Some(v), Some(r)) = (value_var, result)
                        && let Some(m) = self.vars.get(&v).cloned()
                    {
                        self.vars.set(&r, m);
                    }
                } else if aqn.contains("EvaluateCondition") {
                    let cond_op = get_argument_value(node, "ConditionOperator");
                    let operand = get_argument_value(node, "Operand");
                    let params = get_argument_value(node, "Parameters");
                    let result = get_argument_value(node, "Result");
                    if let (Some(r), Some(op)) = (
                        result.filter(|s| !s.is_empty()),
                        cond_op.filter(|s| !s.is_empty()),
                    ) {
                        let operand_desc = self.resolve_variable_ref(operand.as_deref());
                        let mut param_desc = String::new();
                        if let Some(p) = params.filter(|s| !s.is_empty()) {
                            let vars = all_params(&p);
                            if !vars.is_empty() {
                                param_desc = vars
                                    .iter()
                                    .map(|v| self.resolve_variable_ref(Some(v)))
                                    .collect::<Vec<_>>()
                                    .join(", ");
                            }
                        }
                        let leaf = ConditionExpression {
                            field: Some(operand_desc),
                            operator: Some(human_operator(&op)),
                            value: if param_desc.is_empty() {
                                None
                            } else {
                                Some(param_desc)
                            },
                            ..Default::default()
                        };
                        self.conds.set(&r, leaf);
                    }
                } else if aqn.contains("EvaluateLogicalCondition") {
                    let logical_op = get_argument_value(node, "LogicalOperator");
                    let left = get_argument_value(node, "LeftOperand").unwrap_or_default();
                    let right = get_argument_value(node, "RightOperand").unwrap_or_default();
                    let result = get_argument_value(node, "Result");
                    if let Some(r) = result.filter(|s| !s.is_empty()) {
                        let op = logical_op
                            .map(|s| s.to_uppercase())
                            .unwrap_or_else(|| "AND".into());
                        let lt = self.conds.get(&left).cloned();
                        let rt = self.conds.get(&right).cloned();
                        let same = |t: &Option<ConditionExpression>| {
                            t.as_ref().is_some_and(|t| {
                                t.is_group() && t.logical_operator.as_deref() == Some(op.as_str())
                            })
                        };
                        let (ls, rs) = (same(&lt), same(&rt));
                        let tree = if ls && rs {
                            let mut l = lt.unwrap();
                            l.children.extend(rt.unwrap().children);
                            l
                        } else if ls {
                            let mut l = lt.unwrap();
                            if let Some(rt) = rt {
                                l.children.push(rt);
                            }
                            l
                        } else if rs {
                            let mut rt = rt.unwrap();
                            if let Some(lt) = lt {
                                rt.children.insert(0, lt);
                            }
                            rt
                        } else {
                            let mut g = ConditionExpression {
                                logical_operator: Some(op.clone()),
                                ..Default::default()
                            };
                            if let Some(lt) = lt {
                                g.children.push(lt);
                            }
                            if let Some(rt) = rt {
                                g.children.push(rt);
                            }
                            g
                        };
                        self.conds.set(&r, tree);
                    }
                }
            }
        }

        for c in node.children() {
            self.build_variable_map(c);
        }
    }

    fn resolve_variable_ref(&self, v: Option<&str>) -> String {
        match v {
            None | Some("") => "(unknown)".into(),
            Some(v) => self.vars.get(v).cloned().unwrap_or_else(|| v.to_string()),
        }
    }

    fn resolve_add_expression(&self, raw: &str) -> Option<String> {
        if raw.is_empty() {
            return None;
        }
        let c = re(r"\{(.+)\}").captures(raw)?;
        let parts: Vec<String> = c[1]
            .split(',')
            .map(|p| {
                let v = p.trim();
                self.vars
                    .get(v)
                    .cloned()
                    .unwrap_or_else(|| format!("{{{v}}}"))
            })
            .collect();
        Some(parts.join(" + "))
    }

    fn clean_dynamic_expression(&self, raw: &str) -> String {
        if raw.is_empty() || !raw.starts_with('[') || !raw.ends_with(']') || raw.len() < 2 {
            return raw.to_string();
        }
        let inner = &raw[1..raw.len() - 1];
        if let Some(rest) = inner.strip_prefix("DirectCast(") {
            if let Some(comma) = inner.rfind(',') {
                if comma < 11 {
                    return "(Dynamic)".into();
                }
                let var_name = inner[11..comma].trim();
                let _ = rest;
                if let Some(r) = self.vars.get(var_name) {
                    return r.clone();
                }
                let base = var_name.replace("_converted", "");
                if let Some(r) = self.vars.get(&base) {
                    return r.clone();
                }
                let type_part = inner[comma + 1..].trim_end_matches(')').trim();
                let short = type_part.rsplit('.').next().unwrap_or(type_part);
                return format!("(Dynamic {short})");
            }
            return "(Dynamic)".into();
        }
        if !inner.contains(' ')
            && !inner.contains('(')
            && let Some(r) = self.vars.get(inner)
        {
            return r.clone();
        }
        if inner.starts_with("New ") {
            return match extract_literal_from_create_crm_type(inner).filter(|l| !l.is_empty()) {
                Some(l) => format!("\"{l}\""),
                None => "(Expression)".into(),
            };
        }
        "(Dynamic)".into()
    }

    fn parse_steps_recursive(&self, parent: N, steps: &mut Vec<Step>, level: usize) {
        for c in parent.children() {
            if let Some(mut s) = self.try_parse_as_step(c, level) {
                if !nonempty(&s.step_description) {
                    s.step_description = extract_step_description(c);
                }
                steps.push(s);
            } else if !is_skippable(c) {
                self.parse_steps_recursive(c, steps, level);
            }
        }
    }

    fn try_parse_as_step(&self, node: N, level: usize) -> Option<Step> {
        if !node.is_element() {
            return None;
        }
        let ln = lname(node);
        match ln {
            "UpdateEntity" => return Some(self.parse_direct(node, StepType::UpdateRecord, level)),
            "CreateEntity" => return Some(self.parse_direct(node, StepType::CreateRecord, level)),
            "SendEmail" => return Some(self.parse_send_email(node, level)),
            "SetState" => return Some(self.parse_set_state(node, level)),
            "AssignEntity" => return Some(self.parse_assign(node, level)),
            "Postpone" => return Some(self.parse_postpone(node, level)),
            _ => {}
        }

        if ln == "TerminateWorkflow" {
            let user = display_name_description(node);
            let name = match user {
                Some(u) if !u.is_empty() && !u.starts_with("StopWorkflowStep") => u,
                _ => "Stop Workflow".into(),
            };
            let mut step = Step {
                step_type: StepType::Stop,
                name: Some(name),
                step_id: step_id_from_display_name(node),
                nesting_level: level,
                ..Default::default()
            };
            let exception = attr(node, "Exception").unwrap_or_default();
            if exception.contains("Succeeded") {
                step.fields.push(fa("Status", "Succeeded", "Static"));
            } else if exception.contains("Canceled") || exception.contains("Failed") {
                step.fields.push(fa("Status", "Canceled", "Static"));
            }
            let reason = attr(node, "Reason").unwrap_or_default();
            let resolved = self.clean_dynamic_expression(&reason);
            if !resolved.is_empty() && resolved != "(Dynamic)" {
                step.fields.push(fa("Message", resolved, "Static"));
            }
            return Some(step);
        }

        if ln == "InvokeSdkMessageActivity" {
            let user = display_name_description(node);
            let name = match user {
                Some(u) if !u.is_empty() && !u.starts_with("InvokeSdkMessageStep") => u,
                _ => "Run Action".into(),
            };
            let mut step = Step {
                step_type: StepType::ChildWorkflow,
                name: Some(name),
                step_id: step_id_from_display_name(node),
                nesting_level: level,
                ..Default::default()
            };
            let msg = attr(node, "SdkMessageName");
            let ent = attr(node, "SdkMessageEntityName");
            if let Some(m) = msg.filter(|s| !s.is_empty()) {
                step.fields.push(fa("Action Name", m, "Static"));
            }
            match ent.as_deref() {
                Some("none") => step.fields.push(fa("Entity", "Global (none)", "Static")),
                Some(e) if !e.is_empty() => step.target_entity = Some(e.to_string()),
                _ => {}
            }
            if let Some(args) = node
                .children()
                .find(|c| lname(*c) == "InvokeSdkMessageActivity.Arguments")
            {
                for a in args.children() {
                    if lname(a).starts_with("InArgument")
                        && let Some(k) = attr(a, "Key").filter(|k| !k.is_empty() && k != "Target")
                    {
                        let raw = inner_text(a).trim().to_string();
                        step.fields.push(fa(
                            &k,
                            self.clean_dynamic_expression(&raw),
                            if raw.starts_with('[') {
                                "Dynamic"
                            } else {
                                "Static"
                            },
                        ));
                    }
                }
            }
            return Some(step);
        }

        let client = match ln {
            "SetDisplayMode" => Some(StepType::SetDisplayMode),
            "SetVisibility" => Some(StepType::SetVisibility),
            "SetFieldRequiredLevel" => Some(StepType::SetFieldRequired),
            "SetAttributeValue" => Some(StepType::SetAttributeValue),
            "SetDefaultValue" => Some(StepType::SetDefaultValue),
            "SetMessage" => Some(StepType::SetMessage),
            _ => None,
        };
        if let Some(t) = client {
            return Some(self.parse_client_activity(node, t, level));
        }

        if ln == "ActivityReference" {
            let aqn = attr(node, "AssemblyQualifiedName").filter(|s| !s.is_empty())?;
            return match extract_type_name(&aqn).as_str() {
                "ConditionSequence" => Some(self.parse_condition_sequence(node, level)),
                "ConditionBranch" => Some(self.parse_condition_branch(node, level)),
                "Composite" => self.parse_composite(node, level),
                "EvaluateCondition"
                | "EvaluateExpression"
                | "EvaluateLogicalCondition"
                | "ConvertCrmXrmTypes"
                | "EntityComposite"
                | "StageComposite"
                | "StepComposite"
                | "StageRelationshipCollectionComposite" => None,
                _ if is_custom_aqn(&aqn) => Some(self.parse_custom_activity(node, &aqn, level)),
                _ => None,
            };
        }
        None
    }

    fn parse_direct(&self, node: N, t: StepType, level: usize) -> Step {
        let entity = attr(node, "EntityName");
        let mut name = match t {
            StepType::UpdateRecord => {
                format!(
                    "Update {}",
                    entity.clone().unwrap_or_else(|| "Record".into())
                )
            }
            StepType::CreateRecord => {
                format!(
                    "Create {}",
                    entity.clone().unwrap_or_else(|| "Record".into())
                )
            }
            _ => display_name_description(node).unwrap_or_else(|| t.enum_name().into()),
        };
        if let Some(u) = display_name_description(node)
            && !u.is_empty()
            && !u.starts_with("UpdateStep")
            && !u.starts_with("CreateStep")
        {
            name = u;
        }
        let mut step = Step {
            step_type: t,
            name: Some(name),
            step_id: step_id_from_display_name(node),
            target_entity: entity,
            nesting_level: level,
            ..Default::default()
        };
        if matches!(t, StepType::UpdateRecord | StepType::CreateRecord) {
            self.collect_field_assignments(node, &mut step.fields);
        }
        step
    }

    fn parse_set_state(&self, node: N, level: usize) -> Step {
        let entity = attr(node, "EntityName");
        let user = display_name_description(node);
        let name = match (&user, &entity) {
            (Some(u), _) if !u.is_empty() && !u.starts_with("SetStateStep") => u.clone(),
            (_, Some(e)) if !e.is_empty() => format!("Change Status: {e}"),
            _ => "Change Status".into(),
        };
        let mut step = Step {
            step_type: StepType::ChangeStatus,
            name: Some(name),
            step_id: step_id_from_display_name(node),
            target_entity: entity,
            nesting_level: level,
            ..Default::default()
        };
        if let Some(v) = extract_option_set_value(node, "State").filter(|s| !s.is_empty()) {
            step.fields.push(fa("State", v, "Static"));
        }
        if let Some(v) = extract_option_set_value(node, "Status").filter(|s| !s.is_empty()) {
            step.fields.push(fa("Status", v, "Static"));
        }
        step
    }

    fn parse_postpone(&self, node: N, level: usize) -> Step {
        let mut step = Step {
            step_type: StepType::Wait,
            name: Some(display_name_description(node).unwrap_or_else(|| "Wait".into())),
            step_id: step_id_from_display_name(node),
            nesting_level: level,
            ..Default::default()
        };
        if let Some(b) = attr(node, "BlockExecution").filter(|s| !s.is_empty()) {
            step.fields.push(fa("Block Execution", b, "Static"));
        }
        if let Some(p) = attr(node, "PostponeUntil").filter(|s| !s.is_empty()) {
            step.fields.push(fa(
                "Wait Until",
                self.clean_dynamic_expression(&p),
                if p.starts_with('[') {
                    "Dynamic"
                } else {
                    "Static"
                },
            ));
        }
        step
    }

    fn parse_send_email(&self, node: N, level: usize) -> Step {
        let mut step = Step {
            step_type: StepType::SendEmail,
            name: Some("Create Message".into()),
            step_id: step_id_from_display_name(node),
            target_entity: Some("email".into()),
            nesting_level: level,
            ..Default::default()
        };
        let mut fields = Vec::new();
        self.collect_field_assignments(node, &mut fields);
        step.fields = fields
            .into_iter()
            .filter(|f| {
                !EMAIL_SKIP
                    .iter()
                    .any(|s| s.eq_ignore_ascii_case(&f.field_name))
            })
            .map(|mut f| {
                if let Some((_, l)) = EMAIL_LABELS
                    .iter()
                    .find(|(k, _)| k.eq_ignore_ascii_case(&f.field_name))
                {
                    f.field_name = l.to_string();
                }
                f
            })
            .collect();
        step
    }

    fn parse_assign(&self, node: N, level: usize) -> Step {
        let entity = attr(node, "EntityName");
        let user = display_name_description(node);
        let name = match (&user, &entity) {
            (Some(u), _) if !u.is_empty() && !u.starts_with("AssignStep") => u.clone(),
            (_, Some(e)) if !e.is_empty() => format!("Assign {e}"),
            _ => "Assign".into(),
        };
        let mut step = Step {
            step_type: StepType::Assign,
            name: Some(name),
            step_id: step_id_from_display_name(node),
            target_entity: entity,
            nesting_level: level,
            ..Default::default()
        };
        if let Some(o) = attr(node, "Owner").filter(|s| !s.is_empty()) {
            step.fields.push(fa(
                "Assign To",
                self.clean_dynamic_expression(&o),
                if o.starts_with('[') {
                    "Dynamic"
                } else {
                    "Static"
                },
            ));
        }
        step
    }

    fn parse_client_activity(&self, node: N, t: StepType, level: usize) -> Step {
        let mut step = Step {
            step_type: t,
            name: Some(display_name_description(node).unwrap_or_else(|| t.enum_name().into())),
            step_id: step_id_from_display_name(node),
            target_entity: attr(node, "EntityName"),
            nesting_level: level,
            ..Default::default()
        };
        if let Some(control) = attr(node, "ControlId").filter(|s| !s.is_empty()) {
            let detail = match t {
                StepType::SetVisibility => attr(node, "IsVisible"),
                StepType::SetDisplayMode => attr(node, "IsReadOnly")
                    .map(|v| if v == "True" { "Read-Only" } else { "Editable" }.to_string()),
                StepType::SetFieldRequired => attr(node, "RequiredLevel"),
                _ => None,
            };
            step.fields
                .push(fa(&control, detail.unwrap_or_default(), "Static"));
        }
        step
    }

    fn parse_condition_sequence(&self, node: N, level: usize) -> Step {
        let mut is_wait = false;
        if let Some(args) = node
            .children()
            .find(|c| lname(*c) == "ActivityReference.Arguments")
        {
            for a in args.children() {
                if attr(a, "Key").as_deref() == Some("Wait") && inner_text(a).trim() == "True" {
                    is_wait = true;
                    break;
                }
            }
        }
        let mut step = Step {
            step_type: if is_wait {
                StepType::Wait
            } else {
                StepType::CheckCondition
            },
            name: Some(display_name_description(node).unwrap_or_else(|| {
                if is_wait {
                    "Wait Condition"
                } else {
                    "Check Condition"
                }
                .into()
            })),
            step_id: step_id_from_display_name(node),
            nesting_level: level,
            ..Default::default()
        };
        if let Some(acts) = find_property_node(node, "Activities") {
            self.parse_steps_recursive(acts, &mut step.child_steps, level + 1);
        }
        let mut first = true;
        for c in step.child_steps.iter_mut() {
            if c.step_type != StepType::ConditionBranch {
                continue;
            }
            if c.name.as_deref() == Some("Otherwise (Default)") {
                continue;
            }
            c.name = Some(if first { "If" } else { "Otherwise If" }.into());
            first = false;
        }
        step
    }

    fn parse_condition_branch(&self, node: N, level: usize) -> Step {
        let mut step = Step {
            step_type: StepType::ConditionBranch,
            name: Some(display_name_description(node).unwrap_or_else(|| "Condition Branch".into())),
            step_id: step_id_from_display_name(node),
            nesting_level: level,
            ..Default::default()
        };
        let mut cond_ref = None;
        for c in node.children() {
            if lname(c) == "ActivityReference.Arguments" {
                for a in c.children() {
                    if attr(a, "Key").as_deref() == Some("Condition") {
                        cond_ref = Some(trim_brackets(inner_text(a).trim()).to_string());
                        break;
                    }
                }
            }
        }
        if let Some(r) = cond_ref.filter(|s| !s.is_empty()) {
            if r == "True" {
                step.condition_description = Some("Otherwise (Default)".into());
                step.name = Some("Otherwise (Default)".into());
            } else if let Some(t) = self.conds.get(&r) {
                step.condition_description = Some(t.to_flat_string());
                step.condition_tree = Some(t.clone());
            }
        }
        if let Some(then) = find_property_node(node, "Then") {
            self.parse_steps_recursive(then, &mut step.child_steps, level + 1);
        }
        if let Some(els) = find_property_node(node, "Else")
            && lname(els) != "Null"
        {
            self.parse_steps_recursive(els, &mut step.child_steps, level + 1);
        }
        step
    }

    fn parse_composite(&self, node: N, level: usize) -> Option<Step> {
        if let Some(d) = attr(node, "DisplayName")
            && (d.starts_with("CustomActivityStep") || d.starts_with("InvokeSdkMessageStep"))
        {
            if let Some(s) = self.find_nested_custom_activity(node, level) {
                return Some(s);
            }
            if let Some(s) = self.find_nested_invoke_sdk_message(node, level) {
                return Some(s);
            }
        }
        let mut step = Step {
            step_type: StepType::Custom,
            name: Some(display_name_description(node).unwrap_or_else(|| "Composite".into())),
            step_id: step_id_from_display_name(node),
            nesting_level: level,
            ..Default::default()
        };
        if let Some(acts) = find_property_node(node, "Activities") {
            self.parse_steps_recursive(acts, &mut step.child_steps, level + 1);
        }
        if step.child_steps.is_empty() && !nonempty(&step.name) {
            return None;
        }
        Some(step)
    }

    fn find_nested_custom_activity(&self, n: N, level: usize) -> Option<Step> {
        for c in n.children() {
            if lname(c) == "ActivityReference"
                && let Some(aqn) = attr(c, "AssemblyQualifiedName").filter(|s| !s.is_empty())
                && is_custom_aqn(&aqn)
            {
                return Some(self.parse_custom_activity(c, &aqn, level));
            }
            if let Some(f) = self.find_nested_custom_activity(c, level) {
                return Some(f);
            }
        }
        None
    }

    fn find_nested_invoke_sdk_message(&self, n: N, level: usize) -> Option<Step> {
        for c in n.children() {
            if lname(c) == "InvokeSdkMessageActivity" {
                return self.try_parse_as_step(c, level);
            }
            if let Some(f) = self.find_nested_invoke_sdk_message(c, level) {
                return Some(f);
            }
        }
        None
    }

    fn parse_custom_activity(&self, node: N, aqn: &str, level: usize) -> Step {
        let parts: Vec<&str> = aqn.split(',').collect();
        let full = parts[0].trim().to_string();
        let assembly = parts.get(1).map(|s| s.trim()).unwrap_or("");
        let mut desc = assembly.to_string();
        for p in parts.iter().skip(2) {
            let p = p.trim();
            if p.starts_with("Version=") || p.starts_with("PublicKeyToken=") {
                desc.push_str(", ");
                desc.push_str(p);
            }
        }
        let short = full.rsplit('.').next().unwrap_or(&full).to_string();
        let mut step = Step {
            step_type: StepType::Custom,
            name: Some(display_name_description(node).unwrap_or_else(|| short.clone())),
            step_id: step_id_from_display_name(node),
            custom_activity_name: Some(short),
            custom_activity_class: Some(full),
            custom_activity_assembly: Some(desc),
            nesting_level: level,
            ..Default::default()
        };
        if let Some(args) = node
            .children()
            .find(|c| lname(*c) == "ActivityReference.Arguments")
        {
            for a in args.children() {
                if let Some(k) = attr(a, "Key").filter(|k| !k.is_empty())
                    && lname(a) != "OutArgument"
                    && k != "Result"
                {
                    let raw = inner_text(a).trim().to_string();
                    let dynamic = raw.starts_with('[') && raw.ends_with(']');
                    step.fields.push(fa(
                        &k,
                        self.clean_dynamic_expression(&raw),
                        if dynamic { "Dynamic" } else { "Static" },
                    ));
                }
            }
        }
        step
    }

    fn collect_field_assignments(&self, step_node: N, fields: &mut Vec<FieldAssignment>) {
        let Some(parent) = step_node.parent() else {
            return;
        };
        let target = attr(step_node, "EntityName");
        for s in parent.children() {
            if lname(s) != "SetEntityProperty" {
                continue;
            }
            let Some(a) = attr(s, "Attribute").filter(|s| !s.is_empty()) else {
                continue;
            };
            let entity = attr(s, "EntityName");
            let matches = !nonempty(&target)
                || !nonempty(&entity)
                || entity
                    .as_deref()
                    .unwrap()
                    .eq_ignore_ascii_case(target.as_deref().unwrap());
            if !matches {
                continue;
            }
            let (value, source) = match attr(s, "Value").filter(|s| !s.is_empty()) {
                None => ("(Clear)".to_string(), "Static"),
                Some(v) => {
                    let var = trim_brackets(&v);
                    let val = match self.vars.get(var) {
                        Some(m) => m.clone(),
                        None => match extract_target_type_name(s).filter(|t| !t.is_empty()) {
                            Some(t) => format!("({t})"),
                            None => "(Dynamic)".into(),
                        },
                    };
                    (val, "Dynamic")
                }
            };
            fields.push(fa(&a, value, source));
        }
    }

    fn build_table_references(&self, wf: &mut ClassicWorkflow) {
        let mut seen: Vec<String> = Vec::new();
        let mut add = |refs: &mut Vec<TableReference>, name: &str, t: ReferenceType| {
            let key = format!("{name}|{}", t.name()).to_lowercase();
            if !seen.contains(&key) {
                seen.push(key);
                refs.push(TableReference {
                    table_logical_name: name.to_string(),
                    reference_type: t,
                });
            }
        };
        let mut refs = Vec::new();
        if let Some(p) = wf.primary_entity.as_deref().filter(|p| !p.is_empty()) {
            add(&mut refs, p, ReferenceType::Trigger);
        }
        fn walk(
            steps: &[Step],
            refs: &mut Vec<TableReference>,
            add: &mut dyn FnMut(&mut Vec<TableReference>, &str, ReferenceType),
        ) {
            for s in steps {
                if let Some(t) = s.target_entity.as_deref().filter(|t| !t.is_empty()) {
                    let rt = match s.step_type {
                        StepType::CreateRecord => ReferenceType::Create,
                        StepType::UpdateRecord => ReferenceType::Update,
                        StepType::Assign => ReferenceType::Assign,
                        StepType::ChangeStatus => ReferenceType::ChangeStatus,
                        StepType::SendEmail => ReferenceType::SendEmail,
                        _ => ReferenceType::Read,
                    };
                    add(refs, t, rt);
                }
                walk(&s.child_steps, refs, add);
            }
        }
        walk(&wf.steps, &mut refs, &mut add);
        for (_, entry) in &self.vars.items {
            if entry.is_empty() || !entry.contains("(Related)") {
                continue;
            }
            let clean = entry.trim_matches(|c| c == '{' || c == '}');
            let Some(dot) = clean.find('.').filter(|d| *d > 0) else {
                continue;
            };
            let entity = clean[..dot].replace(" (Related)", "");
            let entity = entity.trim();
            if entity.is_empty() {
                continue;
            }
            add(&mut refs, entity, ReferenceType::Read);
        }
        wf.table_references = refs;
    }
}

/// SolutionDocumentationGenerator.EnrichCustomActivityMetadata and helpers:
/// custom activity metadata from plug-in assemblies, display names of
/// tables and columns, option set labels.
pub mod enrich {
    use super::*;
    use crate::context::Context;

    pub fn workflow_activity_metadata(
        root: &XNode,
        full_type_name: &str,
    ) -> (Option<String>, Option<String>, Option<String>) {
        if full_type_name.is_empty() {
            return (None, None, None);
        }
        for path in [
            "SolutionPluginAssemblies/PluginAssembly/PluginTypes/PluginType",
            "PluginAssemblies/PluginAssembly/PluginTypes/PluginType",
        ] {
            for pt in root.select_all(path) {
                if pt
                    .text_at("TypeName")
                    .is_some_and(|t| t.eq_ignore_ascii_case(full_type_name))
                {
                    return (
                        pt.text_at("FriendlyName"),
                        pt.text_at("Description"),
                        pt.text_at("WorkflowActivityGroupName"),
                    );
                }
            }
        }
        (None, None, None)
    }

    fn column<'a>(
        ctx: &'a Context,
        entity: &str,
        field: &str,
    ) -> Option<&'a crate::entities::table::ColumnEntity> {
        let t = ctx
            .tables()
            .iter()
            .find(|t| t.name().eq_ignore_ascii_case(entity))?;
        t.columns()
            .iter()
            .find(|c| c.logical_name().eq_ignore_ascii_case(field))
    }

    pub fn field_display_name(ctx: &Context, entity: &str, field: &str) -> String {
        let Some(c) = column(ctx, entity, field) else {
            return field.to_string();
        };
        let d = c.display_name();
        if !d.is_empty() && !d.eq_ignore_ascii_case(field) {
            format!("{d} ({field})")
        } else {
            field.to_string()
        }
    }

    pub fn option_set_values(ctx: &Context, entity: &str, field: &str, raw: &str) -> String {
        let Some(c) = column(ctx, entity, field) else {
            return raw.to_string();
        };
        raw.split(',')
            .map(|p| {
                let t = p.trim().trim_matches('"');
                match c.option_set_label(t).filter(|l| !l.is_empty()) {
                    Some(l) => format!("{l} ({t})"),
                    None => format!("\"{t}\""),
                }
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    fn table_display_name(ctx: &Context, s: &str) -> String {
        if s.is_empty() {
            return s.to_string();
        }
        ctx.table_display_name(s)
    }

    fn condition_field_names(ctx: &Context, e: &mut ConditionExpression) {
        if e.is_leaf() && e.field.as_deref().is_some_and(|f| !f.is_empty()) {
            let f = e.field.clone().unwrap();
            let field = f.trim_matches(|c| c == '{' || c == '}');
            let mut entity_logical = None;
            let mut field_logical = None;
            if let Some(dot) = field.find('.').filter(|d| *d > 0) {
                let ent = &field[..dot];
                let clean = ent.replace(" (Related)", "");
                let fl = &field[dot + 1..];
                let related = ent.contains("(Related)");
                let ed = table_display_name(ctx, &clean);
                let fd = field_display_name(ctx, &clean, fl);
                e.field = Some(if related {
                    format!("{fd} on {ed} (Related)")
                } else {
                    format!("{fd} on {ed}")
                });
                entity_logical = Some(clean);
                field_logical = Some(fl.to_string());
            }
            if let (Some(v), Some(el), Some(fl)) = (
                e.value.clone().filter(|v| !v.is_empty()),
                entity_logical.filter(|s| !s.is_empty()),
                field_logical.filter(|s| !s.is_empty()),
            ) {
                e.value = Some(option_set_values(ctx, &el, &fl, &v));
            }
        } else if e.is_group() {
            for c in e.children.iter_mut() {
                condition_field_names(ctx, c);
            }
        }
    }

    pub fn entity_field_references(ctx: &Context, value: &str) -> String {
        if value.is_empty() {
            return value.to_string();
        }
        re(r"\{([^}]+)\}")
            .replace_all(value, |c: &regex::Captures| {
                let inner = &c[1];
                if inner
                    .get(..8)
                    .is_some_and(|p| p.eq_ignore_ascii_case("Process."))
                {
                    return c[0].to_string();
                }
                let Some(dot) = inner.find('.').filter(|d| *d > 0) else {
                    return c[0].to_string();
                };
                let ent = &inner[..dot];
                let fp = &inner[dot + 1..];
                let related = ent.contains("(Related)");
                let clean = ent.replace(" (Related)", "");
                let clean = clean.trim();
                let mut ed = table_display_name(ctx, clean);
                if ed.is_empty() {
                    ed = clean.to_string();
                }
                let fd = field_display_name(ctx, clean, fp);
                format!("{fd} on {ed}{}", if related { " (Related)" } else { "" })
            })
            .into_owned()
    }

    pub fn enrich_steps(ctx: &Context, root: Option<&XNode>, steps: &mut [Step]) {
        for s in steps.iter_mut() {
            if s.step_type == StepType::Custom
                && let Some(cls) = s.custom_activity_class.clone().filter(|c| !c.is_empty())
                && let Some(root) = root
            {
                let (f, d, g) = workflow_activity_metadata(root, &cls);
                s.custom_activity_friendly_name = f;
                s.custom_activity_description = d;
                s.custom_activity_group_name = g;
            }
            if let Some(tree) = s.condition_tree.as_mut() {
                condition_field_names(ctx, tree);
                s.condition_description = Some(tree.to_flat_string());
            }
            let target = s.target_entity.clone().filter(|t| !t.is_empty());
            for f in s.fields.iter_mut() {
                if let Some(t) = &target
                    && f.value.len() >= 2
                    && f.value.starts_with('"')
                    && f.value.ends_with('"')
                    && f.value.trim_matches('"').parse::<i32>().is_ok()
                {
                    let r = option_set_values(ctx, t, &f.field_name, &f.value);
                    if r != f.value {
                        f.value = r;
                    }
                }
                if !f.value.is_empty() {
                    f.value = entity_field_references(ctx, &f.value);
                }
                if !f.field_name.is_empty()
                    && let Some(t) = &target
                {
                    let d = field_display_name(ctx, t, &f.field_name);
                    if d != f.field_name {
                        f.field_name = format!("{d} ({})", f.field_name);
                    }
                }
            }
            if !s.child_steps.is_empty() {
                enrich_steps(ctx, root, &mut s.child_steps);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> ClassicWorkflow {
        let xaml = include_str!("../../tests/fixtures/classic-workflow.xaml");
        let mut wf = ClassicWorkflow {
            primary_entity: Some("account".into()),
            ..Default::default()
        };
        parse_classic_workflow_xaml(&mut wf, xaml);
        wf
    }

    #[test]
    fn parses_steps_and_conditions() {
        let wf = sample();
        assert_eq!(wf.steps.len(), 3, "{:#?}", wf.steps);
        let check = &wf.steps[0];
        assert_eq!(check.step_type, StepType::CheckCondition);
        assert_eq!(check.name.as_deref(), Some("Check credit limit"));
        assert_eq!(check.child_steps.len(), 2);
        let yes = &check.child_steps[0];
        assert_eq!(yes.name.as_deref(), Some("If"));
        assert_eq!(
            yes.condition_description.as_deref(),
            Some("{account.creditlimit} > \"10000\" AND {account.statecode} Contains Data")
        );
        assert_eq!(yes.child_steps.len(), 2);
        let upd = &yes.child_steps[0];
        assert_eq!(upd.step_type, StepType::UpdateRecord);
        assert_eq!(upd.name.as_deref(), Some("Mark as key account"));
        assert_eq!(
            upd.step_description.as_deref(),
            Some("Flag accounts with a high credit limit")
        );
        assert_eq!(upd.fields[0].field_name, "description");
        assert_eq!(upd.fields[0].value, "\"Key account\"");
        let mail = &yes.child_steps[1];
        assert_eq!(mail.step_type, StepType::SendEmail);
        assert_eq!(mail.fields.len(), 1);
        assert_eq!(mail.fields[0].field_name, "Subject");
        assert_eq!(mail.fields[0].value, "{systemuser (Related).fullname}");
        let other = &check.child_steps[1];
        assert_eq!(other.name.as_deref(), Some("Otherwise (Default)"));
        let state = &other.child_steps[0];
        assert_eq!(state.step_type, StepType::ChangeStatus);
        assert_eq!(state.fields[0].value, "1");
        assert_eq!(state.fields[1].value, "2");
        let custom = &wf.steps[1];
        assert_eq!(custom.step_type_label(), "ToUpper");
        assert_eq!(
            custom.custom_activity_assembly.as_deref(),
            Some("Contoso.Activities, Version=1.0.0.0, PublicKeyToken=2fb77a038cccb985")
        );
        assert_eq!(custom.fields.len(), 1);
        let stop = &wf.steps[2];
        assert_eq!(stop.name.as_deref(), Some("Stop Workflow"));
        assert_eq!(stop.fields[0].value, "Succeeded");
        assert_eq!(stop.fields[1].value, "Done");

        let refs: Vec<String> = wf
            .table_references
            .iter()
            .map(|r| format!("{}|{}", r.table_logical_name, r.reference_type.name()))
            .collect();
        assert_eq!(
            refs,
            [
                "account|Trigger",
                "account|Update",
                "email|SendEmail",
                "account|ChangeStatus",
                "systemuser|Read"
            ]
        );
    }

    #[test]
    fn condition_lines() {
        let wf = sample();
        let tree = wf.steps[0].child_steps[0].condition_tree.as_ref().unwrap();
        let lines = tree.to_indented_lines(0);
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[1], (0, "AND".to_string()));
    }
}
