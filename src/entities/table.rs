//! Port of PowerDocu.Common/TableEntity.cs (TableEntity, ColumnEntity,
//! FormEntity, FormTab, FormSection, FormControl, ViewEntity, view filters).

use crate::common::xml::{NodeExt, XNode};
use std::collections::HashMap;

pub const DEFAULT_LOOKUP_COLUMNS: &[&str] = &[
    "createdby",
    "createdonbehalfby",
    "modifiedby",
    "modifiedonbehalfby",
    "ownerid",
    "owningbusinessunit",
    "owningteam",
    "owninguser",
];
pub const DEFAULT_COLUMNS: &[&str] = &[
    "createdby",
    "createdonbehalfby",
    "createdon",
    "importsequencenumber",
    "modifiedby",
    "modifiedonbehalfby",
    "modifiedon",
    "ownerid",
    "owningbusinessunit",
    "owningteam",
    "owninguser",
    "overriddencreatedon",
    "stageid",
    "statecode",
    "statuscode",
    "timezoneruleversionnumber",
    "traversedpath",
    "utcconversiontimezonecode",
];

/// C# string.CompareTo for sort keys: culture-aware ordering is approximated by
/// case-insensitive comparison first, then ordinal.
pub fn culture_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    a.to_lowercase()
        .cmp(&b.to_lowercase())
        .then_with(|| b.cmp(a))
}

#[derive(Clone)]
pub struct TableEntity {
    pub xml: XNode,
    columns: Vec<ColumnEntity>,
}

impl TableEntity {
    pub fn new(xml: XNode) -> Self {
        let mut columns: Vec<ColumnEntity> = xml
            .select_all("EntityInfo/entity/attributes/attribute")
            .into_iter()
            .map(ColumnEntity::new)
            .collect();
        columns.sort_by(|a, b| culture_cmp(&a.display_name(), &b.display_name()));
        TableEntity { xml, columns }
    }

    fn e(&self, p: &str) -> String {
        self.xml.text_or_empty(&format!("EntityInfo/entity/{p}"))
    }
    fn e1(&self, p: &str) -> bool {
        self.xml.is_one(&format!("EntityInfo/entity/{p}"))
    }

    pub fn localized_name(&self) -> String {
        self.xml
            .attr_at("Name", "LocalizedName")
            .unwrap_or_default()
    }
    pub fn name(&self) -> String {
        self.xml.text_or_empty("Name")
    }
    pub fn primary_column(&self) -> String {
        self.primary_column_entity()
            .map(|c| c.display_name())
            .unwrap_or_default()
    }
    pub fn primary_column_entity(&self) -> Option<&ColumnEntity> {
        self.columns
            .iter()
            .find(|c| c.display_mask().contains("PrimaryName"))
    }
    pub fn description(&self) -> String {
        self.xml
            .attr_at("EntityInfo/entity/Descriptions/Description", "description")
            .unwrap_or_default()
    }
    pub fn columns(&self) -> &[ColumnEntity] {
        &self.columns
    }
    pub fn contains_non_default_lookup_columns(&self) -> bool {
        self.columns
            .iter()
            .any(|c| c.is_non_default_lookup_column())
    }
    pub fn is_audit_enabled(&self) -> bool {
        self.e1("IsAuditEnabled")
    }
    pub fn ownership_type(&self) -> String {
        match self.e("OwnershipTypeMask").as_str() {
            "UserOwned" => "User or Team".into(),
            "OrgOwned" => "Organization".into(),
            o => o.to_string(),
        }
    }
    pub fn entity_set_name(&self) -> String {
        self.e("EntitySetName")
    }
    pub fn is_customizable(&self) -> bool {
        self.e1("IsCustomizable")
    }
    pub fn introduced_version(&self) -> String {
        self.e("IntroducedVersion")
    }
    pub fn is_change_tracking_enabled(&self) -> bool {
        self.e1("ChangeTrackingEnabled")
    }
    pub fn is_activity(&self) -> bool {
        self.e1("IsActivity")
    }
    pub fn is_quick_create_enabled(&self) -> bool {
        self.e1("IsQuickCreateEnabled")
    }
    pub fn is_connections_enabled(&self) -> bool {
        self.e1("IsConnectionsEnabled")
    }
    pub fn is_duplicate_check_supported(&self) -> bool {
        self.e1("IsDuplicateCheckSupported")
    }
    pub fn is_visible_in_mobile(&self) -> bool {
        self.e1("IsVisibleInMobile")
    }
    pub fn forms(&self) -> Vec<FormEntity> {
        self.xml
            .select_all("FormXml/forms/systemform")
            .into_iter()
            .map(|x| FormEntity { xml: x })
            .collect()
    }
    pub fn views(&self) -> Vec<ViewEntity> {
        self.xml
            .select_all("SavedQueries/savedqueries/savedquery")
            .into_iter()
            .map(|x| ViewEntity { xml: x })
            .collect()
    }
    /// logical name -> display name (case-insensitive keys are lower-cased)
    pub fn column_display_names(&self) -> HashMap<String, String> {
        self.columns
            .iter()
            .map(|c| (c.logical_name().to_lowercase(), c.display_name()))
            .collect()
    }
}

#[derive(Clone)]
pub struct ColumnEntity {
    pub xml: XNode,
}

impl ColumnEntity {
    pub fn new(xml: XNode) -> Self {
        ColumnEntity { xml }
    }
    pub fn display_name(&self) -> String {
        self.xml
            .attr_at("displaynames/displayname", "description")
            .unwrap_or_default()
    }
    pub fn name(&self) -> String {
        self.xml.attr("PhysicalName").unwrap_or_default()
    }
    pub fn logical_name(&self) -> String {
        self.xml.text_or_empty("LogicalName")
    }
    pub fn is_default_lookup_column(&self) -> bool {
        self.data_type() == "Lookup"
            && DEFAULT_LOOKUP_COLUMNS.contains(&self.logical_name().as_str())
    }
    pub fn is_non_default_lookup_column(&self) -> bool {
        self.data_type() == "Lookup"
            && !DEFAULT_LOOKUP_COLUMNS.contains(&self.logical_name().as_str())
    }
    pub fn is_default_column(&self) -> bool {
        DEFAULT_COLUMNS.contains(&self.logical_name().as_str())
    }
    pub fn raw_type(&self) -> String {
        self.xml.text_or_empty("Type")
    }
    pub fn data_type(&self) -> String {
        let t = self.raw_type();
        match t.as_str() {
            "bit" => "Yes/No",
            "datetime" => "Date and time",
            "decimal" => "Decimal",
            "file" => "File",
            "float" => "Float",
            "int" => "Whole number",
            "lookup" => "Lookup",
            "nvarchar" => "Single line of text",
            "ntext" => "Multiple lines of text",
            "owner" => "Owner",
            "money" => "Currency",
            "picklist" => "picklist",
            "primarykey" => "Primary Key",
            "state" => "Choice",
            "status" => "Choice",
            "uniqueidentifier" => "uniqueidentifier",
            _ => return t,
        }
        .to_string()
    }
    pub fn is_customizable(&self) -> bool {
        self.xml.is_one("IsCustomizable")
    }
    pub fn is_required(&self) -> bool {
        self.xml.text_at("RequiredLevel").as_deref() == Some("required")
    }
    pub fn is_searchable(&self) -> bool {
        self.xml.is_one("IsSearchable")
    }
    pub fn display_mask(&self) -> String {
        self.xml.text_or_empty("DisplayMask")
    }
    pub fn is_audit_enabled(&self) -> bool {
        self.xml.is_one("IsAuditEnabled")
    }
    pub fn is_secured(&self) -> bool {
        self.xml.is_one("IsSecured")
    }
    pub fn is_custom_field(&self) -> bool {
        self.xml.is_one("IsCustomField")
    }
    pub fn is_filterable(&self) -> bool {
        self.xml.is_one("IsFilterable")
    }
    pub fn option_set_label(&self, value: &str) -> Option<String> {
        if value.is_empty() {
            return None;
        }
        for option in self.xml.select_all("optionset/options/option") {
            if option.attr("value").as_deref() == Some(value) {
                let labels = option.child("labels")?;
                let all = labels.elements();
                if let Some(l) = all
                    .iter()
                    .find(|l| l.attr("languagecode").as_deref() == Some("1033"))
                {
                    return l.attr("description");
                }
                return all.first().and_then(|l| l.attr("description"));
            }
        }
        None
    }
}

#[derive(Clone)]
pub struct FormEntity {
    pub xml: XNode,
}

impl FormEntity {
    pub fn form_id(&self) -> String {
        self.xml.text_or_empty("formid")
    }
    pub fn form_name(&self) -> String {
        self.xml
            .attr_at("LocalizedNames/LocalizedName", "description")
            .unwrap_or_default()
    }
    pub fn form_xml(&self) -> Option<XNode> {
        self.xml.child("form")
    }
    pub fn form_type(&self) -> String {
        let t = self
            .form_xml()
            .and_then(|f| f.text_at("type"))
            .unwrap_or_default();
        if t.is_empty() {
            return self
                .xml
                .parent_element()
                .and_then(|p| p.attr("type"))
                .unwrap_or_default();
        }
        t
    }
    pub fn form_type_display_name(&self) -> String {
        let t = self.form_type();
        match t.to_lowercase().as_str() {
            "2" | "main" => "Main",
            "5" | "quick" => "Quick Create",
            "6" | "quickview" | "quickviewform" => "Quick View",
            "7" | "card" => "Card",
            "0" | "dashboard" => "Dashboard",
            "4" | "taskflow" => "Task Flow",
            "11" | "maininteractiveexperience" => "Main - Interactive Experience",
            "mobile" => "Mobile",
            _ => return t,
        }
        .to_string()
    }
    pub fn is_default(&self) -> bool {
        self.form_xml()
            .map(|f| f.is_one("isdefault"))
            .unwrap_or(false)
    }
    pub fn is_active(&self) -> bool {
        self.xml
            .text_at("FormActivationState")
            .map(|v| v == "1")
            .unwrap_or(true)
    }
    pub fn is_customizable(&self) -> bool {
        self.xml.is_one("IsCustomizable")
    }
    pub fn introduced_version(&self) -> String {
        self.xml.text_or_empty("IntroducedVersion")
    }
    pub fn description(&self) -> String {
        self.xml
            .attr_at("Descriptions/Description", "description")
            .unwrap_or_default()
    }
    pub fn tabs(&self) -> Vec<FormTab> {
        self.form_xml()
            .map(|f| {
                f.select_all("tabs/tab")
                    .into_iter()
                    .map(|x| FormTab { xml: x })
                    .collect()
            })
            .unwrap_or_default()
    }
}

#[derive(Clone)]
pub struct FormTab {
    pub xml: XNode,
}

impl FormTab {
    pub fn name(&self) -> String {
        self.xml
            .attr_at("labels/label", "description")
            .unwrap_or_else(|| "(unnamed)".into())
    }
    pub fn is_visible(&self) -> bool {
        self.xml.attr("visible").as_deref() != Some("false")
    }
    pub fn sections(&self) -> Vec<FormSection> {
        self.xml
            .select_all("columns/column/sections/section")
            .into_iter()
            .map(|x| FormSection { xml: x })
            .collect()
    }
    pub fn columns(&self) -> Vec<FormTabColumn> {
        self.xml
            .select_all("columns/column")
            .into_iter()
            .map(|x| FormTabColumn { xml: x })
            .collect()
    }
}

#[derive(Clone)]
pub struct FormTabColumn {
    pub xml: XNode,
}

impl FormTabColumn {
    pub fn sections(&self) -> Vec<FormSection> {
        self.xml
            .select_all("sections/section")
            .into_iter()
            .map(|x| FormSection { xml: x })
            .collect()
    }
    pub fn width(&self) -> Option<String> {
        self.xml.attr("width")
    }
}

#[derive(Clone)]
pub struct FormSection {
    pub xml: XNode,
}

impl FormSection {
    pub fn name(&self) -> String {
        self.xml
            .attr_at("labels/label", "description")
            .unwrap_or_else(|| "(unnamed)".into())
    }
    pub fn is_visible(&self) -> bool {
        self.xml.attr("visible").as_deref() != Some("false")
    }
    pub fn controls(&self) -> Vec<FormControl> {
        self.xml
            .select_all("rows/row/cell/control")
            .into_iter()
            .map(|x| FormControl { xml: x })
            .collect()
    }
}

#[derive(Clone)]
pub struct FormControl {
    pub xml: XNode,
}

impl FormControl {
    pub fn id(&self) -> String {
        self.xml.attr("id").unwrap_or_default()
    }
    pub fn data_field_name(&self) -> String {
        self.xml.attr("datafieldname").unwrap_or_default()
    }
    pub fn class_id(&self) -> String {
        self.xml.attr("classid").unwrap_or_default()
    }
    pub fn display_label(&self) -> String {
        let f = self.data_field_name();
        if f.is_empty() { self.id() } else { f }
    }
    pub fn is_label_hidden(&self) -> bool {
        self.xml
            .parent_element()
            .and_then(|p| p.attr("showlabel"))
            .as_deref()
            == Some("false")
    }
    pub fn is_disabled(&self) -> bool {
        self.xml.attr("disabled").as_deref() == Some("true")
    }
    pub fn is_visible(&self) -> bool {
        self.xml
            .parent_element()
            .and_then(|p| p.attr("visible"))
            .as_deref()
            != Some("false")
    }
}

#[derive(Clone)]
pub struct ViewEntity {
    pub xml: XNode,
}

impl ViewEntity {
    pub fn view_id(&self) -> String {
        self.xml.text_or_empty("savedqueryid")
    }
    pub fn view_name(&self) -> String {
        self.xml
            .attr_at("LocalizedNames/LocalizedName", "description")
            .unwrap_or_default()
    }
    pub fn query_type(&self) -> String {
        self.xml.text_or_empty("querytype")
    }
    pub fn query_type_display_name(&self) -> String {
        let q = self.query_type();
        match q.as_str() {
            "0" => "Public",
            "1" => "Advanced Find",
            "2" => "Associated",
            "4" => "Quick Find",
            "64" => "Lookup",
            "8192" => "My",
            _ => return q,
        }
        .to_string()
    }
    pub fn is_default(&self) -> bool {
        self.xml.is_one("isdefault")
    }
    pub fn is_customizable(&self) -> bool {
        self.xml.is_one("IsCustomizable")
    }
    pub fn introduced_version(&self) -> String {
        self.xml.text_or_empty("IntroducedVersion")
    }
    fn fetch(&self) -> Option<XNode> {
        self.xml
            .child("fetchxml")
            .and_then(|f| f.elements().into_iter().next())
    }
    pub fn sort_orders(&self) -> Vec<ViewSortOrder> {
        let Some(fetch) = self.fetch() else {
            return vec![];
        };
        fetch
            .descendants()
            .filter(|d| d.is_element() && d.tag_name().name() == "order")
            .filter_map(|o| {
                let attribute = o.attr("attribute").unwrap_or_default();
                (!attribute.is_empty()).then(|| ViewSortOrder {
                    attribute,
                    descending: o.attr("descending").as_deref() == Some("true"),
                })
            })
            .collect()
    }
    pub fn filter(&self) -> Option<ViewFilter> {
        let fetch = self.fetch()?;
        // "//entity/filter": first filter that is a direct child of an entity element
        let f = fetch.descendants().find(|d| {
            d.is_element()
                && d.tag_name().name() == "filter"
                && d.parent_element()
                    .map(|p| p.name() == "entity")
                    .unwrap_or(false)
        })?;
        Some(parse_filter(f))
    }
    pub fn columns(&self) -> Vec<ViewColumn> {
        let Some(layout) = self.xml.child("layoutxml") else {
            return vec![];
        };
        let Some(grid) = layout.child("grid") else {
            return vec![];
        };
        grid.select_all("row/cell")
            .into_iter()
            .enumerate()
            .map(|(i, c)| ViewColumn {
                name: c.attr("name").unwrap_or_default(),
                width: c.attr("width").unwrap_or_default(),
                order: i + 1,
            })
            .collect()
    }
}

fn parse_filter(n: XNode) -> ViewFilter {
    let mut f = ViewFilter {
        kind: n.attr("type").unwrap_or_else(|| "and".into()),
        is_quick_find: n.attr("isquickfindfields").as_deref() == Some("1"),
        conditions: vec![],
        sub_filters: vec![],
    };
    for c in n.elements() {
        match c.name() {
            "condition" => f.conditions.push(ViewFilterCondition {
                attribute: c.attr("attribute").unwrap_or_default(),
                operator: c.attr("operator").unwrap_or_default(),
                value: c.attr("value").unwrap_or_default(),
            }),
            "filter" => f.sub_filters.push(parse_filter(c)),
            _ => {}
        }
    }
    f
}

pub struct ViewColumn {
    pub name: String,
    pub width: String,
    pub order: usize,
}

pub struct ViewSortOrder {
    pub attribute: String,
    pub descending: bool,
}

fn display_attr(attr: &str, names: &HashMap<String, String>) -> String {
    match names.get(&attr.to_lowercase()) {
        Some(dn) if !dn.is_empty() => format!("{dn} ({attr})"),
        _ => attr.to_string(),
    }
}

impl ViewSortOrder {
    pub fn to_display_string(&self, names: &HashMap<String, String>) -> String {
        format!(
            "{}{}",
            display_attr(&self.attribute, names),
            if self.descending {
                " descending"
            } else {
                " ascending"
            }
        )
    }
}

pub struct ViewFilter {
    pub kind: String,
    pub is_quick_find: bool,
    pub conditions: Vec<ViewFilterCondition>,
    pub sub_filters: Vec<ViewFilter>,
}

impl ViewFilter {
    pub fn to_display_string(&self, names: &HashMap<String, String>) -> String {
        if self.conditions.is_empty() && self.sub_filters.is_empty() {
            return String::new();
        }
        let mut parts: Vec<String> = self
            .conditions
            .iter()
            .map(|c| c.to_display_string(names))
            .collect();
        for sf in &self.sub_filters {
            let s = sf.to_display_string(names);
            if !s.is_empty() {
                parts.push(format!(
                    "{}({s})",
                    if sf.is_quick_find {
                        "[Quick Find] "
                    } else {
                        ""
                    }
                ));
            }
        }
        let sep = if self.kind.eq_ignore_ascii_case("or") {
            " OR "
        } else {
            " AND "
        };
        parts.join(sep)
    }
}

pub struct ViewFilterCondition {
    pub attribute: String,
    pub operator: String,
    pub value: String,
}

impl ViewFilterCondition {
    pub fn to_display_string(&self, names: &HashMap<String, String>) -> String {
        let a = display_attr(&self.attribute, names);
        let v = &self.value;
        let op: String = match self.operator.as_str() {
            "eq" => "=".into(),
            "ne" => "≠".into(),
            "lt" => "<".into(),
            "le" => "≤".into(),
            "gt" => ">".into(),
            "ge" => "≥".into(),
            "like" => "like".into(),
            "not-like" => "not like".into(),
            "null" => "is null".into(),
            "not-null" => "is not null".into(),
            "in" => "in".into(),
            "not-in" => "not in".into(),
            "eq-userid" => "= [current user]".into(),
            "ne-userid" => "≠ [current user]".into(),
            "eq-businessid" => "= [current business unit]".into(),
            "contains" => "contains".into(),
            "not-contain" => "does not contain".into(),
            "begins-with" => "begins with".into(),
            "not-begin-with" => "does not begin with".into(),
            "ends-with" => "ends with".into(),
            "not-end-with" => "does not end with".into(),
            "on" => "on".into(),
            "on-or-before" => "on or before".into(),
            "on-or-after" => "on or after".into(),
            "today" => "= today".into(),
            "yesterday" => "= yesterday".into(),
            "tomorrow" => "= tomorrow".into(),
            "this-year" => "this year".into(),
            "last-year" => "last year".into(),
            "next-year" => "next year".into(),
            "this-month" => "this month".into(),
            "last-month" => "last month".into(),
            "last-x-days" => format!("last {v} days"),
            "next-x-days" => format!("next {v} days"),
            o => o.into(),
        };
        let no_value = [
            "null",
            "not-null",
            "eq-userid",
            "ne-userid",
            "eq-businessid",
            "today",
            "yesterday",
            "tomorrow",
            "this-year",
            "last-year",
            "next-year",
            "this-month",
            "last-month",
            "last-x-days",
            "next-x-days",
        ];
        if no_value.contains(&self.operator.as_str()) || v.is_empty() {
            format!("{a} {op}")
        } else {
            format!("{a} {op} {v}")
        }
    }
}
