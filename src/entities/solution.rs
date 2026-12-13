//! Port of SolutionEntity.cs, SolutionParser.cs, EnvironmentVariable*,
//! AppAction*, SettingDefinition*, FormulaDefinitionEntity.cs.

use super::customizations::Customizations;
use crate::common::source::SolutionFiles;
use crate::common::xml::{self, NodeExt, XNode, localized_map};
use anyhow::{Context, Result};
use std::collections::BTreeMap;

#[derive(Default)]
pub struct Solution {
    pub unique_name: String,
    pub version: String,
    pub is_managed: bool,
    pub publisher: Publisher,
    pub components: Vec<SolutionComponent>,
    pub dependencies: Vec<SolutionDependency>,
    pub localized_names: Vec<(String, String)>,
    pub descriptions: Vec<(String, String)>,
    pub customizations: Option<Customizations>,
    pub environment_variables: Vec<EnvironmentVariable>,
    pub app_actions: Vec<AppAction>,
    pub setting_definitions: Vec<SettingDefinition>,
    pub formula_definitions: Vec<FormulaDefinition>,
    /// path in zip -> XAML text
    pub workflow_xaml_files: BTreeMap<String, String>,
}

#[derive(Default)]
pub struct Publisher {
    pub unique_name: String,
    pub email_address: String,
    pub supporting_website_url: String,
    pub customization_prefix: String,
    pub customization_option_value_prefix: String,
    pub descriptions: Vec<(String, String)>,
    pub localized_names: Vec<(String, String)>,
    pub addresses: Vec<Vec<(&'static str, String)>>,
}

#[derive(Default, Clone)]
pub struct SolutionComponent {
    pub kind: String,
    pub schema_name: String,
    pub id: String,
    pub reqdep_display_name: String,
    pub reqdep_solution: String,
    pub reqdep_parent_schema_name: String,
    pub reqdep_parent_display_name: String,
    pub reqdep_id_schema_name: String,
}

pub struct SolutionDependency {
    pub required: SolutionComponent,
    pub dependent: SolutionComponent,
}

#[derive(Default, Clone)]
pub struct EnvironmentVariable {
    pub name: String,
    pub display_name: String,
    pub default_value: Option<String>,
    pub introduced_version: String,
    pub is_customizable: bool,
    pub is_required: bool,
    pub kind: String,
    pub description_default: Option<String>,
    pub descriptions: Vec<(String, String)>,
    pub localized_names: Vec<(String, String)>,
}

impl EnvironmentVariable {
    pub fn type_display_name(&self) -> String {
        match self.kind.as_str() {
            "100000000" => "String",
            "100000001" => "Number",
            "100000002" => "Boolean",
            "100000003" => "JSON",
            "100000004" => "Data Source",
            "100000005" => "Secret",
            o => return o.to_string(),
        }
        .to_string()
    }
}

#[derive(Default, Clone)]
pub struct AppAction {
    pub unique_name: Option<String>,
    pub name: Option<String>,
    pub button_label: Option<String>,
    pub context_entity: Option<String>,
    pub app_module_name: Option<String>,
    pub font_icon: Option<String>,
    pub is_hidden: bool,
    pub on_click_event_type: Option<String>,
    pub on_click_function_name: Option<String>,
    pub visibility_type: Option<String>,
}

#[derive(Default, Clone)]
pub struct SettingDefinition {
    pub unique_name: Option<String>,
    pub display_name: Option<String>,
    pub description: Option<String>,
    pub data_type: Option<String>,
    pub default_value: Option<String>,
    pub is_customizable: bool,
    pub is_hidden: bool,
    pub is_overridable: bool,
}

impl SettingDefinition {
    pub fn data_type_display_name(&self) -> String {
        match self.data_type.as_deref() {
            Some("0") => "String".into(),
            Some("1") => "Number".into(),
            Some("2") => "Boolean".into(),
            Some("3") => "JSON".into(),
            Some(o) => o.into(),
            None => "Unknown".into(),
        }
    }
}

#[derive(Default, Clone)]
pub struct FormulaDefinition {
    pub table_name: String,
    pub column_name: String,
    pub kind: String,
    pub content: Option<String>,
}

impl Solution {
    /// Distinct component types, sorted (GetComponentTypes).
    pub fn component_types(&self) -> Vec<String> {
        let mut v: Vec<String> = self.components.iter().map(|c| c.kind.clone()).collect();
        v.sort();
        v.dedup();
        v
    }

    pub fn display_name_for_component(&self, c: &SolutionComponent) -> String {
        let fallback = || {
            if c.schema_name.is_empty() {
                c.id.clone()
            } else {
                c.schema_name.clone()
            }
        };
        let cust = self.customizations.as_ref();
        let name = match c.kind.as_str() {
            "Canvas App" => cust.and_then(|x| x.app_name_by_schema_name(&c.schema_name)),
            "Workflow" => cust.and_then(|x| x.flow_name_by_id(&c.id)),
            _ => Some(fallback()),
        };
        name.unwrap_or_else(fallback)
    }

    pub fn customizations(&self) -> &Customizations {
        self.customizations
            .as_ref()
            .expect("customizations.xml is missing")
    }
}

/// Port of SolutionParser.
pub fn parse_solution(files: &SolutionFiles) -> Result<Solution> {
    let solution_xml = files
        .get_text("solution.xml")
        .context("solution.xml is missing")?;
    let doc = xml::parse(solution_xml).context("cannot parse solution.xml")?;
    let mut s = parse_solution_definition(doc.root_element())
        .context("solution.xml has no SolutionManifest")?;

    if let Some(cust) = files.get_text("customizations.xml") {
        let doc = xml::parse(cust).context("cannot parse customizations.xml")?;
        s.customizations = Some(Customizations::new(doc.root_element(), files));
    }

    for (_, data) in files.find(
        "environmentvariabledefinitions/",
        "environmentvariabledefinition.xml",
    ) {
        if let Ok(doc) = xml::parse(crate::common::source::bytes_to_string(data)) {
            s.environment_variables
                .push(parse_environment_variable(doc.root_element()));
        }
    }
    for (_, data) in files.find("appactions/", "appaction.xml") {
        if let Ok(doc) = xml::parse(crate::common::source::bytes_to_string(data)) {
            let r = doc.root_element();
            s.app_actions.push(AppAction {
                unique_name: r.attr("uniquename"),
                name: r.text_at("name"),
                button_label: r.attr_at("buttonlabeltext", "default"),
                context_entity: r.text_at("contextentity/logicalname"),
                app_module_name: r.text_at("appmoduleid/uniquename"),
                font_icon: r.text_at("fonticon"),
                is_hidden: r.is_one("hidden"),
                on_click_event_type: r.text_at("onclickeventtype"),
                on_click_function_name: r.text_at("onclickeventjavascriptfunctionname"),
                visibility_type: r.text_at("visibilitytype"),
            });
        }
    }
    for (_, data) in files.find("settingdefinitions/", "settingdefinition.xml") {
        if let Ok(doc) = xml::parse(crate::common::source::bytes_to_string(data)) {
            let r = doc.root_element();
            s.setting_definitions.push(SettingDefinition {
                unique_name: r.attr("uniquename"),
                display_name: r.attr_at("displayname", "default"),
                description: r.attr_at("description", "default"),
                data_type: r.text_at("datatype"),
                default_value: r.text_at("defaultvalue"),
                is_customizable: r.is_one("iscustomizable"),
                is_hidden: r.is_one("ishidden"),
                is_overridable: r.is_one("isoverridable"),
            });
        }
    }
    for (name, data) in files.find("Formulas/", ".yaml") {
        let content = crate::common::source::bytes_to_string(data);
        let table_name = name
            .replace("Formulas/", "")
            .replace("-FormulaDefinitions.yaml", "");
        for line in content.split('\n') {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            if let Some(idx) = trimmed.find(':').filter(|i| *i > 0) {
                s.formula_definitions.push(FormulaDefinition {
                    table_name: table_name.clone(),
                    column_name: trimmed[..idx].trim().to_string(),
                    kind: "PowerFx".into(),
                    content: Some(trimmed[idx + 1..].trim().to_string()),
                });
            }
        }
    }
    for (name, _) in files.find("Formulas/", ".xaml") {
        let base = name.replace("Formulas/", "").replace(".xaml", "");
        if let Some(idx) = base.find('-').filter(|i| *i > 0) {
            s.formula_definitions.push(FormulaDefinition {
                table_name: base[..idx].to_string(),
                column_name: base[idx + 1..].to_string(),
                kind: "Calculated/Rollup".into(),
                content: None,
            });
        }
    }
    for (name, data) in files.find("Workflows/", ".xaml") {
        s.workflow_xaml_files.insert(
            name.to_string(),
            crate::common::source::bytes_to_string(data),
        );
    }
    Ok(s)
}

fn parse_solution_definition(root: XNode) -> Option<Solution> {
    let m = root.child("SolutionManifest")?;
    let t = |p: &str| m.text_or_empty(p);
    let mut s = Solution {
        unique_name: t("UniqueName"),
        version: t("Version"),
        is_managed: t("Managed") == "1",
        ..Default::default()
    };
    let p = &mut s.publisher;
    p.unique_name = t("Publisher/UniqueName");
    p.email_address = t("Publisher/EMailAddress");
    p.supporting_website_url = t("Publisher/SupportingWebsiteUrl");
    p.customization_prefix = t("Publisher/CustomizationPrefix");
    p.customization_option_value_prefix = t("Publisher/CustomizationOptionValuePrefix");
    p.localized_names = localized_map(m.select("Publisher/LocalizedNames"));
    p.descriptions = localized_map(m.select("Publisher/Descriptions"));
    if let Some(addrs) = m.select("Publisher/Addresses") {
        const FIELDS: &[&str] = &[
            "Name",
            "AddressNumber",
            "AddressTypeCode",
            "City",
            "County",
            "Country",
            "Fax",
            "FreightTermsCode",
            "ImportSequenceNumber",
            "Latitude",
            "Line1",
            "Line2",
            "Line3",
            "Longitude",
            "PostalCode",
            "PostOfficeBox",
            "PrimaryContactName",
            "ShippingMethodCode",
            "StateOrProvince",
            "Telephone1",
            "Telephone2",
            "Telephone3",
            "TimeZoneRuleVersionNumber",
            "UPSZone",
            "UTCOffset",
            "UTCConversionTimeZoneCode",
        ];
        for a in addrs.elements() {
            p.addresses
                .push(FIELDS.iter().map(|f| (*f, a.text_or_empty(f))).collect());
        }
    }
    if let Some(rc) = m.child("RootComponents") {
        for c in rc.elements() {
            s.components.push(SolutionComponent {
                schema_name: c.attr("schemaName").unwrap_or_default(),
                id: c
                    .attr("id")
                    .unwrap_or_default()
                    .trim_matches(['{', '}'])
                    .to_string(),
                kind: component_type(&c.attr("type").unwrap_or_default()).to_string(),
                ..Default::default()
            });
        }
    }
    if let Some(md) = m.child("MissingDependencies") {
        for d in md.elements() {
            let (Some(r), Some(dep)) = (d.child("Required"), d.child("Dependent")) else {
                continue;
            };
            let comp = |n: XNode| SolutionComponent {
                schema_name: n.attr("schemaName").unwrap_or_default(),
                reqdep_display_name: n.attr("displayName").unwrap_or_default(),
                reqdep_solution: n.attr("solution").unwrap_or_default(),
                id: n
                    .attr("id")
                    .unwrap_or_default()
                    .trim_matches(['{', '}'])
                    .to_string(),
                reqdep_parent_display_name: n.attr("parentDisplayName").unwrap_or_default(),
                reqdep_parent_schema_name: n.attr("parentSchemaName").unwrap_or_default(),
                reqdep_id_schema_name: n.attr("id.schemaname").unwrap_or_default(),
                kind: component_type(&n.attr("type").unwrap_or_default()).to_string(),
            };
            s.dependencies.push(SolutionDependency {
                required: comp(r),
                dependent: comp(dep),
            });
        }
    }
    s.localized_names = localized_map(m.child("LocalizedNames"));
    // PowerDocu reads "LocalizedNames" for Descriptions too (kept as in the original).
    s.descriptions = localized_map(m.child("LocalizedNames"));
    Some(s)
}

fn parse_environment_variable(root: XNode) -> EnvironmentVariable {
    let mut descriptions = Vec::new();
    for l in root.select_all("description/label") {
        if let (Some(k), Some(v)) = (l.attr("languagecode"), l.attr("description"))
            && !k.is_empty()
            && !v.is_empty()
            && !descriptions.iter().any(|(x, _): &(String, String)| *x == k)
        {
            descriptions.push((k, v));
        }
    }
    let mut localized_names = Vec::new();
    for l in root.select_all("displayname/label") {
        if let (Some(k), Some(v)) = (l.attr("languagecode"), l.attr("description"))
            && !k.is_empty()
            && !v.is_empty()
            && !localized_names
                .iter()
                .any(|(x, _): &(String, String)| *x == k)
        {
            localized_names.push((k, v));
        }
    }
    EnvironmentVariable {
        name: root.attr("schemaname").unwrap_or_default(),
        default_value: root.text_at("defaultvalue"),
        description_default: root.attr_at("description", "default"),
        display_name: root.attr_at("displayname", "default").unwrap_or_default(),
        introduced_version: root.text_or_empty("introducedversion"),
        is_customizable: root.text_at("iscustomizable").as_deref() == Some("1"),
        is_required: root.text_at("isrequired").as_deref() == Some("1"),
        kind: root.text_or_empty("type"),
        descriptions,
        localized_names,
    }
}

/// Port of SolutionComponentHelper.GetComponentType.
pub fn component_type(id: &str) -> &'static str {
    match id {
        "1" => "Entity",
        "2" => "Attribute",
        "3" => "Relationship",
        "4" => "Attribute Picklist Value",
        "5" => "Attribute Lookup Value",
        "6" => "View Attribute",
        "7" => "Localized Label",
        "8" => "Relationship Extra Condition",
        "9" => "Option Set",
        "10" => "Entity Relationship",
        "11" => "Entity Relationship Role",
        "12" => "Entity Relationship Relationships",
        "13" => "Managed Property",
        "14" => "Entity Key",
        "16" => "Privilege",
        "17" => "PrivilegeObjectTypeCode",
        "18" => "Index",
        "20" => "Role",
        "21" => "Role Privilege",
        "22" => "Display String",
        "23" => "Display String Map",
        "24" => "Form",
        "25" => "Organization",
        "26" => "Saved Query",
        "29" => "Workflow",
        "31" => "Report",
        "32" => "Report Entity",
        "33" => "Report Category",
        "34" => "Report Visibility",
        "35" => "Attachment",
        "36" => "Email Template",
        "37" => "Contract Template",
        "38" => "KB Article Template",
        "39" => "Mail Merge Template",
        "44" => "Duplicate Rule",
        "45" => "Duplicate Rule Condition",
        "46" => "Entity Map",
        "47" => "Attribute Map",
        "48" => "Ribbon Command",
        "49" => "Ribbon Context Group",
        "50" => "Ribbon Customization",
        "52" => "Ribbon Rule",
        "53" => "Ribbon Tab To Command Map",
        "55" => "Ribbon Diff",
        "59" => "Saved Query Visualization",
        "60" => "System Form",
        "61" => "Web Resource",
        "62" => "Site Map",
        "63" => "Connection Role",
        "64" => "Complex Control",
        "65" => "Hierarchy Rule",
        "66" => "Custom Control",
        "68" => "Custom Control Default Config",
        "70" => "Field Security Profile",
        "71" => "Field Permission",
        "80" => "Model-Driven App",
        "90" => "Plugin Type",
        "91" => "Plugin Assembly",
        "92" => "SDK Message Processing Step",
        "93" => "SDK Message Processing Step Image",
        "95" => "Service Endpoint",
        "150" => "Routing Rule",
        "151" => "Routing Rule Item",
        "152" => "SLA",
        "153" => "SLA Item",
        "154" => "Convert Rule",
        "155" => "Convert Rule Item",
        "161" => "Mobile Offline Profile",
        "162" => "Mobile Offline Profile Item",
        "165" => "Similarity Rule",
        "166" => "Data Source Mapping",
        "201" => "SDKMessage",
        "202" => "SDKMessageFilter",
        "203" => "SdkMessagePair",
        "204" => "SdkMessageRequest",
        "205" => "SdkMessageRequestField",
        "206" => "SdkMessageResponse",
        "207" => "SdkMessageResponseField",
        "210" => "WebWizard",
        "208" => "Import Map",
        "300" => "Canvas App",
        "371" | "372" => "Connector",
        "380" | "EnvironmentVariableDefinition" => "Environment Variable Definition",
        "381" => "Environment Variable Value",
        "400" => "AI Project Type",
        "401" => "AI Project",
        "402" => "AI Configuration",
        "430" => "Entity Analytics Configuration",
        "431" => "Attribute Image Configuration",
        "432" => "Entity Image Configuration",
        "connectionreference" => "Connection Reference",
        _ => "Unknown",
    }
}
