//! Port of BPFEntity.cs, BPFXamlParser.cs and
//! CustomizationsEntity.getBusinessProcessFlows (business process flows).

use roxmltree::Node;

use super::table::culture_cmp;
use crate::common::xml::{NodeExt, XNode};

#[derive(Debug, Clone, Default)]
pub struct Bpf {
    pub id: String,
    pub name: Option<String>,
    pub unique_name: Option<String>,
    pub description: Option<String>,
    pub primary_entity: Option<String>,
    pub xaml_file_name: Option<String>,
    pub business_process_type: i32,
    pub state_code: i32,
    pub status_code: i32,
    pub introduced_version: Option<String>,
    pub is_customizable: bool,
    pub trigger_on_create: bool,
    pub stages: Vec<BpfStage>,
    pub localized_names: Vec<(String, String)>,
    pub descriptions: Vec<(String, String)>,
    pub stage_labels: Vec<(String, String)>,
}

#[derive(Debug, Clone, Default)]
pub struct BpfStage {
    pub stage_id: Option<String>,
    pub name: Option<String>,
    pub entity_name: Option<String>,
    pub stage_category: i32,
    pub next_stage_id: Option<String>,
    pub steps: Vec<BpfStep>,
    pub condition_branches: Vec<BpfConditionBranch>,
}

#[derive(Debug, Clone, Default)]
pub struct BpfStep {
    pub step_id: Option<String>,
    pub description: Option<String>,
    pub is_required: bool,
    pub controls: Vec<BpfControl>,
}

#[derive(Debug, Clone, Default)]
pub struct BpfControl {
    pub control_id: Option<String>,
    pub display_name: Option<String>,
    pub data_field_name: Option<String>,
    pub class_id: Option<String>,
    pub is_system_control: bool,
    pub is_unbound: bool,
}

#[derive(Debug, Clone, Default)]
pub struct BpfConditionBranch {
    pub description: Option<String>,
    pub parent_stage_id: Option<String>,
    pub target_stage_id: Option<String>,
}

impl Bpf {
    pub fn display_name(&self) -> String {
        if let Some((_, n)) = self.localized_names.iter().find(|(l, _)| l == "1033") {
            return n.clone();
        }
        if let Some(n) = self.name.as_ref().filter(|n| !n.is_empty()) {
            return n.clone();
        }
        self.unique_name.clone().unwrap_or_else(|| self.id.clone())
    }
    pub fn state_label(&self) -> &'static str {
        match self.state_code {
            0 => "Draft",
            1 => "Active",
            2 => "Suspended",
            _ => "Unknown",
        }
    }
    pub fn stage_by_id(&self, id: &str) -> Option<&BpfStage> {
        self.stages
            .iter()
            .find(|s| s.stage_id.as_deref() == Some(id))
    }
}

impl BpfStage {
    pub fn category_label(&self) -> String {
        match self.stage_category {
            0 => "Qualify".into(),
            1 => "Develop".into(),
            2 => "Propose".into(),
            3 => "Close".into(),
            4 => "Identify".into(),
            5 => "Research".into(),
            6 => "Resolve".into(),
            7 => "Approval".into(),
            n => format!("Stage {n}"),
        }
    }
}

fn set(map: &mut Vec<(String, String)>, k: String, v: String) {
    match map.iter_mut().find(|(a, _)| *a == k) {
        Some(e) => e.1 = v,
        None => map.push((k, v)),
    }
}

/// getBusinessProcessFlows: Workflows with Category 4, sorted by display name.
pub fn parse_bpfs(root: &XNode) -> Vec<Bpf> {
    let mut out = Vec::new();
    for w in root.select_all("Workflows/Workflow") {
        if w.text_at("Category").as_deref() != Some("4") {
            continue;
        }
        let int = |p: &str| {
            w.text_at(p)
                .and_then(|t| t.trim().parse().ok())
                .unwrap_or(0)
        };
        let mut b = Bpf {
            id: w
                .attr("WorkflowId")
                .map(|s| s.trim_matches(|c| c == '{' || c == '}').to_string())
                .unwrap_or_default(),
            name: w.attr("Name"),
            xaml_file_name: w.text_at("XamlFileName"),
            primary_entity: w.text_at("PrimaryEntity"),
            unique_name: w.text_at("UniqueName"),
            business_process_type: int("BusinessProcessType"),
            state_code: int("StateCode"),
            status_code: int("StatusCode"),
            introduced_version: w.text_at("IntroducedVersion"),
            is_customizable: w.is_one("IsCustomizable"),
            trigger_on_create: w.is_one("TriggerOnCreate"),
            ..Default::default()
        };
        if let Some(ln) = w.child("LocalizedNames") {
            for n in ln.children_named("LocalizedName") {
                if let (Some(l), Some(d)) = (n.attr("languagecode"), n.attr("description")) {
                    set(&mut b.localized_names, l, d);
                }
            }
        }
        if let Some(ds) = w.child("Descriptions") {
            for n in ds.children_named("Description") {
                if let (Some(l), Some(d)) = (n.attr("languagecode"), n.attr("description")) {
                    set(&mut b.descriptions, l, d);
                }
            }
        }
        if let Some(labels) = w.child("labels") {
            for sl in labels.children_named("steplabels") {
                let label = sl.child("label").and_then(|l| l.attr("description"));
                if let (Some(id), Some(d)) = (sl.attr("id"), label) {
                    set(&mut b.stage_labels, id, d);
                }
            }
        }
        b.description = b
            .descriptions
            .iter()
            .find(|(l, _)| l == "1033")
            .or(b.descriptions.first())
            .map(|d| d.1.clone());
        out.push(b);
    }
    out.sort_by(|a, b| culture_cmp(&a.display_name(), &b.display_name()));
    out
}

// ---------------------------------------------------------------------------
// BPFXamlParser
// ---------------------------------------------------------------------------

type N<'a> = Node<'a, 'a>;

fn attr<'a>(n: N<'a>, local: &str) -> Option<String> {
    n.attributes()
        .find(|a| a.name() == local)
        .map(|a| a.value().to_string())
}

fn inner_text(n: N) -> String {
    n.descendants()
        .filter(|d| d.is_text())
        .filter_map(|d| d.text())
        .collect()
}

fn find_activity_references<'a>(parent: N<'a>, type_name: &str, out: &mut Vec<N<'a>>) {
    for c in parent.children().filter(|c| c.is_element()) {
        if c.tag_name().name() == "ActivityReference"
            && attr(c, "AssemblyQualifiedName").is_some_and(|v| v.contains(type_name))
        {
            out.push(c);
        } else {
            find_activity_references(c, type_name, out);
        }
    }
}

fn name_after_colon(n: N) -> Option<String> {
    let d = attr(n, "DisplayName").filter(|d| !d.is_empty())?;
    Some(match d.find(':') {
        Some(i) => d[i + 1..].trim().to_string(),
        None => d,
    })
}

/// FindPropertyByKey. Outer None = not found; Some(None) = x:Null.
fn find_property(n: N, key: &str) -> Option<Option<String>> {
    if !n.is_element() {
        return None;
    }
    if attr(n, "Key").as_deref() == Some(key) {
        if n.tag_name().name() == "Null" {
            return None;
        }
        return Some(Some(inner_text(n)));
    }
    if key == "Description"
        && let Some(d) = attr(n, "Description")
    {
        return Some(Some(d));
    }
    for c in n.children() {
        if let Some(r) = find_property(c, key) {
            return Some(r);
        }
    }
    None
}

fn property(n: N, key: &str) -> Option<String> {
    for c in n.children() {
        if let Some(Some(v)) = find_property(c, key) {
            return Some(v);
        }
    }
    None
}

fn step_label_description(n: N) -> Option<String> {
    for c in n.children().filter(|c| c.is_element()) {
        if c.tag_name().name() == "StepLabel" {
            return attr(c, "Description");
        }
        if attr(c, "Key").as_deref() == Some("StepLabels") {
            for l in c.children().filter(|l| l.is_element()) {
                if l.tag_name().name() == "StepLabel" {
                    return attr(l, "Description");
                }
            }
        }
        if let Some(r) = step_label_description(c) {
            return Some(r);
        }
    }
    None
}

fn find_controls(n: N, out: &mut Vec<BpfControl>) {
    if !n.is_element() {
        return;
    }
    if n.tag_name().name() == "Control" {
        let is_true = |k: &str| {
            attr(n, k)
                .map(|v| v.eq_ignore_ascii_case("true"))
                .unwrap_or(false)
        };
        out.push(BpfControl {
            class_id: attr(n, "ClassId"),
            display_name: attr(n, "ControlDisplayName"),
            control_id: attr(n, "ControlId"),
            data_field_name: attr(n, "DataFieldName"),
            is_system_control: is_true("IsSystemControl"),
            is_unbound: is_true("IsUnbound"),
        });
        return;
    }
    for c in n.children() {
        find_controls(c, out);
    }
}

fn find_set_next_stage(n: N, stage: &mut BpfStage, branch: N) {
    if !n.is_element() {
        return;
    }
    if n.tag_name().name() == "SetNextStage" {
        stage.condition_branches.push(BpfConditionBranch {
            parent_stage_id: attr(n, "ParentStageId"),
            target_stage_id: attr(n, "StageId"),
            description: property(branch, "Description"),
        });
        return;
    }
    for c in n.children() {
        find_set_next_stage(c, stage, branch);
    }
}

fn parse_stage(n: N, entity: Option<String>) -> BpfStage {
    let mut s = BpfStage {
        entity_name: entity,
        name: name_after_colon(n),
        stage_id: property(n, "StageId"),
        next_stage_id: property(n, "NextStageId"),
        stage_category: property(n, "StageCategory")
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(0),
        ..Default::default()
    };
    if s.name
        .as_deref()
        .is_none_or(|n| n.is_empty() || n == "New Step")
        && let Some(l) = step_label_description(n).filter(|l| !l.is_empty())
    {
        s.name = Some(l);
    }
    let mut steps = Vec::new();
    find_activity_references(n, "StepComposite", &mut steps);
    for st in steps {
        let mut step = BpfStep {
            step_id: property(st, "ProcessStepId"),
            is_required: property(st, "IsProcessRequired")
                .map(|v| v.eq_ignore_ascii_case("true"))
                .unwrap_or(false),
            description: step_label_description(st),
            controls: Vec::new(),
        };
        find_controls(st, &mut step.controls);
        s.steps.push(step);
    }
    let mut conds = Vec::new();
    find_activity_references(n, "ConditionSequence", &mut conds);
    for c in conds {
        let mut branches = Vec::new();
        find_activity_references(c, "ConditionBranch", &mut branches);
        for b in branches {
            find_set_next_stage(b, &mut s, b);
        }
    }
    s
}

/// ParseBPFXaml: stages, steps and controls from the workflow XAML.
pub fn parse_bpf_xaml(bpf: &mut Bpf, xaml: &str) {
    let Ok(doc) = roxmltree::Document::parse_with_options(
        xaml,
        roxmltree::ParsingOptions {
            allow_dtd: true,
            ..Default::default()
        },
    ) else {
        return;
    };
    let mut entities = Vec::new();
    find_activity_references(doc.root_element(), "EntityComposite", &mut entities);
    for e in entities {
        let entity = name_after_colon(e);
        let mut stages = Vec::new();
        find_activity_references(e, "StageComposite", &mut stages);
        for s in stages {
            bpf.stages.push(parse_stage(s, entity.clone()));
        }
    }
}

/// Match the XAML file of each BPF (XamlFileName like "/Workflows/Name-GUID.xaml").
pub fn attach_xaml(bpfs: &mut [Bpf], files: &std::collections::BTreeMap<String, String>) {
    for b in bpfs.iter_mut() {
        let Some(x) = b.xaml_file_name.clone().filter(|x| !x.is_empty()) else {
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
            parse_bpf_xaml(b, &content);
        }
    }
}
