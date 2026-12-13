//! Port of CustomizationsEntity.cs (the parts that read customizations.xml),
//! EntityRelationship.cs, OptionSetEntity.cs, WebResourceEntity.cs,
//! RibbonCustomizationEntity.cs, roles (SolutionEntity.cs) and Privileges.cs.
//! Model-driven apps, BPFs, workflows and the other process types are added
//! in their own modules.

use super::table::{TableEntity, culture_cmp};
use crate::common::source::SolutionFiles;
use crate::common::xml::{NodeExt, XNode};

pub struct Customizations {
    pub xml: XNode,
    pub tables: Vec<TableEntity>,
    pub web_resources: Vec<WebResource>,
}

impl Customizations {
    pub fn new(root: XNode, files: &SolutionFiles) -> Self {
        let mut tables: Vec<TableEntity> = root
            .select_all("Entities/Entity")
            .into_iter()
            .map(TableEntity::new)
            .collect();
        tables.sort_by(|a, b| culture_cmp(&a.localized_name(), &b.localized_name()));

        let mut web_resources: Vec<WebResource> = root
            .select_all("WebResources/WebResource")
            .into_iter()
            .map(|n| {
                let file_name = n.text_at("FileName");
                let content = file_name
                    .as_deref()
                    .and_then(|f| files.get(f.trim_start_matches('/')))
                    .map(|b| b.to_vec());
                WebResource {
                    id: n.text_at("WebResourceId"),
                    name: n.text_at("Name"),
                    display_name: n.text_at("DisplayName"),
                    web_resource_type: n.text_at("WebResourceType"),
                    introduced_version: n.text_at("IntroducedVersion"),
                    is_customizable: n.is_one("IsCustomizable"),
                    is_hidden: n.is_one("IsHidden"),
                    file_name,
                    content,
                }
            })
            .collect();
        web_resources.sort_by(|a, b| {
            culture_cmp(
                a.display_name
                    .as_deref()
                    .or(a.name.as_deref())
                    .unwrap_or(""),
                b.display_name
                    .as_deref()
                    .or(b.name.as_deref())
                    .unwrap_or(""),
            )
        });
        Customizations {
            xml: root,
            tables,
            web_resources,
        }
    }

    pub fn app_name_by_schema_name(&self, schema_name: &str) -> Option<String> {
        self.xml
            .select_all("CanvasApps/CanvasApp")
            .into_iter()
            .find(|a| a.text_at("Name").as_deref() == Some(schema_name))
            .and_then(|a| a.text_at("DisplayName"))
    }

    fn workflow_node(&self, id: &str) -> Option<XNode> {
        let normalized = format!("{{{}}}", id.trim_matches(['{', '}']).to_lowercase());
        self.xml
            .select_all("Workflows/Workflow")
            .into_iter()
            .find(|w| w.attr("WorkflowId").as_deref() == Some(normalized.as_str()))
    }

    pub fn flow_name_by_id(&self, id: &str) -> Option<String> {
        self.workflow_node(id).and_then(|w| w.attr("Name"))
    }

    /// ModernFlowType of a workflow (0 = cloud flow, 1 = agent flow, ...).
    pub fn modern_flow_type_by_id(&self, id: &str) -> i32 {
        self.workflow_node(id)
            .and_then(|w| w.text_at("ModernFlowType"))
            .and_then(|t| t.trim().parse().ok())
            .unwrap_or(0)
    }

    pub fn entities(&self) -> &[TableEntity] {
        &self.tables
    }

    pub fn entity_relationships(&self) -> Vec<EntityRelationship> {
        let mut v: Vec<EntityRelationship> = self
            .xml
            .select_all("EntityRelationships/EntityRelationship")
            .into_iter()
            .map(|x| EntityRelationship { xml: x })
            .collect();
        v.sort_by(|a, b| culture_cmp(&a.name(), &b.name()));
        v
    }

    pub fn entity_by_schema_name(&self, schema_name: &str) -> Option<XNode> {
        self.xml
            .select_all("Entities/Entity")
            .into_iter()
            .find(|e| e.text_at("Name").as_deref() == Some(schema_name))
    }

    pub fn option_sets(&self) -> Vec<OptionSet> {
        let mut v: Vec<OptionSet> = self
            .xml
            .select_all("optionsets/optionset")
            .into_iter()
            .map(OptionSet::new)
            .collect();
        v.sort_by(|a, b| culture_cmp(&a.display_name(), &b.display_name()));
        v
    }

    pub fn web_resources(&self) -> &[WebResource] {
        &self.web_resources
    }

    pub fn ribbon_customizations(&self) -> Vec<RibbonCustomization> {
        let mut out = Vec::new();
        for e in self.xml.select_all("Entities/Entity") {
            let Some(r) = e.child("RibbonDiffXml") else {
                continue;
            };
            let hide = r.select_all("CustomActions/HideCustomAction");
            let cmds = r.select_all("CommandDefinitions/CommandDefinition").len();
            let disp = r
                .select_all("RuleDefinitions/DisplayRules/DisplayRule")
                .len();
            let enab = r.select_all("RuleDefinitions/EnableRules/EnableRule").len();
            if hide.len() + cmds + disp + enab == 0 {
                continue;
            }
            out.push(RibbonCustomization {
                entity_name: e.text_at("Name"),
                hidden_actions: hide
                    .iter()
                    .filter_map(|h| h.attr("Location"))
                    .filter(|l| !l.is_empty())
                    .collect(),
                command_definition_count: cmds,
                display_rule_count: disp,
                enable_rule_count: enab,
            });
        }
        out.sort_by(|a, b| {
            culture_cmp(
                a.entity_name.as_deref().unwrap_or(""),
                b.entity_name.as_deref().unwrap_or(""),
            )
        });
        out
    }

    pub fn connectors(&self) -> Vec<ConnectorDefinition> {
        self.xml
            .select_all("Connectors/Connector")
            .into_iter()
            .map(|n| ConnectorDefinition {
                id: n.text_at("connectorid"),
                name: n.text_at("name"),
                display_name: n.text_at("displayname"),
                description: n.text_at("description"),
                connector_type: n
                    .text_at("connectortype")
                    .and_then(|t| t.parse().ok())
                    .unwrap_or(0),
                icon_brand_color: n.text_at("iconbrandcolor"),
            })
            .collect()
    }

    pub fn connection_references(&self) -> Vec<ConnectionReferenceDefinition> {
        self.xml
            .select_all("connectionreferences/connectionreference")
            .into_iter()
            .map(|n| ConnectionReferenceDefinition {
                logical_name: n.attr("connectionreferencelogicalname"),
                display_name: n.text_at("connectionreferencedisplayname"),
                connector_id: n.text_at("connectorid"),
                custom_connector_id: n.text_at("customconnectorid/connectorid"),
            })
            .collect()
    }

    pub fn roles(&self) -> Vec<Role> {
        let misc = misc_privileges();
        let mut roles = Vec::new();
        for r in self.xml.select_all("Roles/Role") {
            let mut role = Role {
                name: r.attr("name").unwrap_or_default(),
                id: r.attr("id").unwrap_or_default(),
                ..Default::default()
            };
            for p in r.select_all("RolePrivileges/RolePrivilege") {
                let pname = p.attr("name").unwrap_or_default();
                let level = p.attr("level").unwrap_or_default();
                if misc.iter().any(|(k, _)| *k == pname) {
                    if !role
                        .miscellaneous_privileges
                        .iter()
                        .any(|(k, _)| *k == pname)
                    {
                        role.miscellaneous_privileges.push((pname, level));
                    }
                    continue;
                }
                let rest = pname.get(3..).unwrap_or("").to_string();
                const PRIVS: &[&str] = &[
                    "Create",
                    "Read",
                    "Write",
                    "Delete",
                    "AppendTo",
                    "Append",
                    "Assign",
                    "Share",
                    "Flow",
                    "ExportToExcel",
                    "DocumentGeneration",
                    "GoOffline",
                    "MailMerge",
                    "Merge",
                    "OneDrive",
                    "Print",
                    "SyncToOutlook",
                    "UseOfficeApps",
                    "UseTabletApp",
                    "WebMailMerge",
                    "WorkflowExecution",
                ];
                let priv_ = PRIVS
                    .iter()
                    .find(|p| rest.starts_with(*p))
                    .copied()
                    .unwrap_or("Other");
                let table_name = rest.replace(priv_, "");
                let lvl = AccessLevel::parse(&level);
                let idx = match role.tables.iter().position(|t| t.name == table_name) {
                    Some(i) => i,
                    None => {
                        role.tables.push(TableAccess {
                            name: table_name,
                            ..Default::default()
                        });
                        role.tables.len() - 1
                    }
                };
                let ta = &mut role.tables[idx];
                match priv_ {
                    "Create" => ta.create = lvl,
                    "Read" => ta.read = lvl,
                    "Write" => ta.write = lvl,
                    "Delete" => ta.delete = lvl,
                    "Append" => ta.append = lvl,
                    "AppendTo" => ta.append_to = lvl,
                    "Assign" => ta.assign = lvl,
                    "Share" => ta.share = lvl,
                    _ => {}
                }
            }
            roles.push(role);
        }
        roles
    }

    /// AI models (AIModels/AIModel).
    pub fn ai_model_nodes(&self) -> Vec<XNode> {
        self.xml.select_all("AIModels/AIModel")
    }
}

pub struct EntityRelationship {
    pub xml: XNode,
}

impl EntityRelationship {
    fn t(&self, p: &str) -> String {
        self.xml.text_or_empty(p)
    }
    pub fn name(&self) -> String {
        self.xml.attr("Name").unwrap_or_default()
    }
    pub fn referencing_entity_name(&self) -> String {
        self.t("ReferencingEntityName")
    }
    pub fn referenced_entity_name(&self) -> String {
        self.t("ReferencedEntityName")
    }
    pub fn first_entity_name(&self) -> String {
        self.t("FirstEntityName")
    }
    pub fn second_entity_name(&self) -> String {
        self.t("SecondEntityName")
    }
    pub fn relationship_type(&self) -> String {
        self.t("EntityRelationshipType")
    }
    pub fn referencing_attribute_name(&self) -> String {
        self.t("ReferencingAttributeName")
    }
    pub fn intersect_entity_name(&self) -> String {
        self.t("IntersectEntityName")
    }
    pub fn is_customizable(&self) -> bool {
        self.xml.is_one("IsCustomizable")
    }
    pub fn introduced_version(&self) -> String {
        self.t("IntroducedVersion")
    }
    pub fn is_hierarchical(&self) -> bool {
        self.xml.is_one("IsHierarchical")
    }
    pub fn cascade(&self, kind: &str) -> String {
        self.t(&format!("Cascade{kind}"))
    }
}

pub struct OptionSet {
    pub name: String,
    pub localized_name: Option<String>,
    pub description: Option<String>,
    pub option_set_type: Option<String>,
    pub is_global: bool,
    pub is_customizable: bool,
    pub options: Vec<OptionSetOption>,
    pub localized_names: Vec<(String, String)>,
}

pub struct OptionSetOption {
    pub value: Option<String>,
    pub label: Option<String>,
}

impl OptionSet {
    fn new(n: XNode) -> Self {
        let pairs = |node: Option<XNode>| -> Vec<(String, String)> {
            let mut out: Vec<(String, String)> = Vec::new();
            if let Some(node) = node {
                for c in node.elements() {
                    if let (Some(l), Some(d)) = (c.attr("languagecode"), c.attr("description"))
                        && !l.is_empty()
                        && !d.is_empty()
                    {
                        out.retain(|(k, _)| *k != l);
                        out.push((l, d));
                    }
                }
            }
            out
        };
        let descriptions = pairs(n.child("Descriptions"));
        OptionSet {
            name: n.attr("Name").unwrap_or_default(),
            localized_name: n.attr("localizedName"),
            option_set_type: n.text_at("OptionSetType"),
            is_global: n.is_one("IsGlobal"),
            is_customizable: n.is_one("IsCustomizable"),
            localized_names: pairs(n.child("displaynames")),
            description: descriptions.first().map(|d| d.1.clone()),
            options: n
                .child("options")
                .map(|o| {
                    o.elements()
                        .into_iter()
                        .map(|op| OptionSetOption {
                            value: op.attr("value"),
                            label: pairs(op.child("labels")).first().map(|l| l.1.clone()),
                        })
                        .collect()
                })
                .unwrap_or_default(),
        }
    }

    pub fn display_name(&self) -> String {
        if let Some(l) = self.localized_name.as_ref().filter(|l| !l.is_empty()) {
            return l.clone();
        }
        if let Some((_, v)) = self
            .localized_names
            .iter()
            .find(|(k, v)| k == "1033" && !v.is_empty())
        {
            return v.clone();
        }
        self.localized_names
            .iter()
            .map(|(_, v)| v)
            .find(|v| !v.is_empty())
            .cloned()
            .unwrap_or_default()
    }
}

#[derive(Clone)]
pub struct WebResource {
    pub id: Option<String>,
    pub name: Option<String>,
    pub display_name: Option<String>,
    pub web_resource_type: Option<String>,
    pub introduced_version: Option<String>,
    pub is_customizable: bool,
    pub is_hidden: bool,
    pub file_name: Option<String>,
    pub content: Option<Vec<u8>>,
}

impl WebResource {
    fn ty(&self) -> &str {
        self.web_resource_type.as_deref().unwrap_or("")
    }
    pub fn type_display_name(&self) -> String {
        match self.ty() {
            "1" => "HTML",
            "2" => "CSS",
            "3" => "JScript",
            "4" => "XML",
            "5" => "PNG",
            "6" => "JPG",
            "7" => "GIF",
            "8" => "Silverlight (XAP)",
            "9" => "Stylesheet (XSL)",
            "10" => "ICO",
            "11" => "SVG",
            "12" => "RESX",
            _ => {
                return self
                    .web_resource_type
                    .clone()
                    .unwrap_or_else(|| "Unknown".into());
            }
        }
        .to_string()
    }
    pub fn is_image_type(&self) -> bool {
        matches!(self.ty(), "5" | "6" | "7" | "10" | "11")
    }
    pub fn is_text_type(&self) -> bool {
        matches!(self.ty(), "1" | "2" | "3" | "4" | "9" | "11" | "12")
    }
    pub fn file_extension(&self) -> &'static str {
        match self.ty() {
            "1" => ".html",
            "2" => ".css",
            "3" => ".js",
            "4" => ".xml",
            "5" => ".png",
            "6" => ".jpg",
            "7" => ".gif",
            "8" => ".xap",
            "9" => ".xsl",
            "10" => ".ico",
            "11" => ".svg",
            "12" => ".resx",
            _ => "",
        }
    }
    pub fn code_language(&self) -> &'static str {
        match self.ty() {
            "1" => "html",
            "2" => "css",
            "3" => "javascript",
            "4" | "9" | "11" | "12" => "xml",
            _ => "",
        }
    }
    /// `DisplayName ?? Name ?? ""`
    pub fn label(&self) -> String {
        self.display_name
            .clone()
            .or_else(|| self.name.clone())
            .unwrap_or_default()
    }
}

pub struct RibbonCustomization {
    pub entity_name: Option<String>,
    pub hidden_actions: Vec<String>,
    pub command_definition_count: usize,
    pub display_rule_count: usize,
    pub enable_rule_count: usize,
}

#[derive(Clone)]
pub struct ConnectorDefinition {
    pub id: Option<String>,
    pub name: Option<String>,
    pub display_name: Option<String>,
    pub description: Option<String>,
    pub connector_type: i32,
    pub icon_brand_color: Option<String>,
}

#[derive(Clone)]
pub struct ConnectionReferenceDefinition {
    pub logical_name: Option<String>,
    pub display_name: Option<String>,
    pub connector_id: Option<String>,
    pub custom_connector_id: Option<String>,
}

#[derive(Default, Clone)]
pub struct Role {
    pub name: String,
    pub id: String,
    pub tables: Vec<TableAccess>,
    pub miscellaneous_privileges: Vec<(String, String)>,
}

#[derive(Default, Clone)]
pub struct TableAccess {
    pub name: String,
    pub create: AccessLevel,
    pub read: AccessLevel,
    pub write: AccessLevel,
    pub delete: AccessLevel,
    pub append: AccessLevel,
    pub append_to: AccessLevel,
    pub assign: AccessLevel,
    pub share: AccessLevel,
}

#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
pub enum AccessLevel {
    Global,
    Deep,
    Local,
    Basic,
    #[default]
    None,
}

impl AccessLevel {
    pub fn parse(s: &str) -> Self {
        match s {
            "Basic" => AccessLevel::Basic,
            "Deep" => AccessLevel::Deep,
            "Global" => AccessLevel::Global,
            "Local" => AccessLevel::Local,
            _ => AccessLevel::None,
        }
    }
    pub fn name(&self) -> &'static str {
        match self {
            AccessLevel::Global => "Global",
            AccessLevel::Deep => "Deep",
            AccessLevel::Local => "Local",
            AccessLevel::Basic => "Basic",
            AccessLevel::None => "None",
        }
    }
    pub fn icon_file(&self) -> &'static str {
        match self {
            AccessLevel::Global => "global.png",
            AccessLevel::Deep => "deep.png",
            AccessLevel::Local => "local.png",
            AccessLevel::Basic => "basic.png",
            AccessLevel::None => "none.png",
        }
    }
}

/// Privileges.GetMiscellaneousPrivileges(): privilege name -> display name.
pub fn misc_privileges() -> &'static [(&'static str, &'static str)] {
    &[
        ("prvPublishRSReport", "Add Reporting Services Reports"),
        ("prvBulkDelete", "Bulk Delete"),
        ("prvDeleteAuditPartitions", "Delete Audit Partitions"),
        (
            "prvDeleteRecordChangeHistory",
            "Delete Audit Record Change History",
        ),
        (
            "prvRestoreSqlEncryptionKey",
            "Manage Data Encryption key - Activate",
        ),
        (
            "prvChangeSqlEncryptionKey",
            "Manage Data Encryption key - Change",
        ),
        (
            "prvReadSqlEncryptionKey",
            "Manage Data Encryption key - Read",
        ),
        ("prvAdminFilter", "Manage User Synchronization Filters"),
        (
            "prvPublishDuplicateRule",
            "Publish Duplicate Detection Rules",
        ),
        ("prvCreateOrgEmailTemplates", "Publish Email Templates"),
        (
            "prvPublishOrgMailMergeTemplate",
            "Publish Mail Merge Templates to Organization",
        ),
        ("prvPublishOrgReport", "Publish Reports"),
        (
            "prvConfigureSharePoint",
            "Run SharePoint Integration Wizard",
        ),
        ("prvReadRecordAuditHistory", "View Audit History"),
        ("prvReadAuditPartitions", "View Audit Partitions"),
        ("prvReadAuditSummary", "View Audit Summary"),
        (
            "prvConfigureInternetMarketing",
            "Configure Internet Marketing module",
        ),
        ("prvAllowQuickCampaign", "Create Quick Campaign"),
        ("prvUseInternetMarketing", "Use internet marketing module"),
        ("prvOverridePriceEngineInvoice", "Override Invoice Pricing"),
        (
            "prvOverridePriceEngineOpportunity",
            "Override Opportunity Pricing",
        ),
        ("prvOverridePriceEngineOrder", "Override Order Pricing"),
        (
            "prvQOIOverrideDelete",
            "Override Quote Order Invoice Delete",
        ),
        ("prvOverridePriceEngineQuote", "Override Quote Pricing"),
        ("prvApproveKnowledgeArticle", "Approve Knowledge Articles"),
        ("prvPublishArticle", "Publish Articles"),
        ("prvPublishKnowledgeArticle", "Publish Knowledge Articles"),
        (
            "prvActOnBehalfOfAnotherUser",
            "Act on Behalf of Another User",
        ),
        (
            "prvApproveRejectEmailAddress",
            "Approve Email Addresses for Users or Queues",
        ),
        ("prvAssignManager", "Assign manager for a user"),
        ("prvAssignPosition", "Assign position for a user"),
        ("prvAssignTerritory", "Assign Territory to User"),
        ("prvBulkEdit", "Bulk Edit"),
        (
            "prvWriteHierarchicalSecurityConfiguration",
            "Change Hierarchy Security Settings",
        ),
        ("prvAddressBook", "Dynamics 365 Address Book"),
        (
            "prvDisableBusinessUnit",
            "Enable or Disable a Business Unit",
        ),
        ("prvDisableUser", "Enable or Disable User"),
        ("prvLanguageSettings", "Language Settings"),
        ("prvMerge", "Merge"),
        (
            "prvOverrideCreatedOnCreatedBy",
            "Override Created on or Created by for Records during Data Import",
        ),
        ("prvRollupGoal", "Perform in sync rollups on goals"),
        ("prvReadLicense", "Read License info"),
        ("prvReparentBusinessUnit", "Reparent Business unit"),
        ("prvReparentTeam", "Reparent team"),
        ("prvReparentUser", "Reparent user"),
        ("prvSendAsUser", "Send Email as Another User"),
        ("prvSendInviteForLive", "Send Invitation"),
        ("prvWebMailMerge", "Web Mail Merge"),
        ("prvBrowseAvailability", "Browse availability"),
        ("prvCreateOwnCalendar", "Create own calendar"),
        ("prvDeleteOwnCalendar", "Delete own calendar"),
        ("prvReadOwnCalendar", "Read own calendar"),
        ("prvSearchAvailability", "Search Availability"),
        ("prvWriteOwnCalendar", "Write own calendar"),
        (
            "prvActivateBusinessProcessFlow",
            "Activate Business Process Flows",
        ),
        ("prvActivateBusinessRule", "Activate Business Rules"),
        (
            "prvActivateSynchronousWorkflow",
            "Activate Real-time Processes",
        ),
        ("prvConfigureYammer", "Configure Yammer"),
        ("prvWorkflowExecution", "Execute Workflow Job"),
        ("prvExportCustomization", "Export Customizations"),
        ("prvImportCustomization", "Import Customizations"),
        ("prvISVExtensions", "ISV Extensions"),
        ("prvPublishCustomization", "Publish Customizations"),
        (
            "prvRetrieveMultipleSocialInsights",
            "Retrieve Multiple Social Insights",
        ),
    ]
}
