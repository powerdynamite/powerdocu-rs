//! Parsers for solution.xml, customizations.xml, environment variables
//! and cloud flow definitions. Logic follows PowerDocu's SolutionParser,
//! CustomizationsEntity, TableEntity and FlowParser classes.

use crate::model::*;
use crate::source::{SolutionFiles, bytes_to_string};
use anyhow::{Context, Result};
use roxmltree::{Document, Node};
use serde_json::{Map, Value};
use std::collections::{BTreeSet, HashMap};

// ---------- small XML helpers ----------

fn child<'a, 'i>(n: Node<'a, 'i>, name: &str) -> Option<Node<'a, 'i>> {
    n.children()
        .find(|c| c.is_element() && c.tag_name().name().eq_ignore_ascii_case(name))
}

/// Follow a path such as "EntityInfo/entity/attributes".
fn path<'a, 'i>(n: Node<'a, 'i>, p: &str) -> Option<Node<'a, 'i>> {
    p.split('/').try_fold(n, |cur, part| child(cur, part))
}

fn children<'a, 'i, 'n>(
    n: Node<'a, 'i>,
    name: &'n str,
) -> impl Iterator<Item = Node<'a, 'i>> + use<'a, 'i, 'n> {
    n.children()
        .filter(move |c| c.is_element() && c.tag_name().name().eq_ignore_ascii_case(name))
}

fn text(n: Node, p: &str) -> String {
    path(n, p)
        .and_then(|c| c.text())
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

fn flag(n: Node, p: &str) -> bool {
    text(n, p) == "1"
}

fn attr(n: Node, name: &str) -> String {
    n.attributes()
        .find(|a| a.name().eq_ignore_ascii_case(name))
        .map(|a| a.value().to_string())
        .unwrap_or_default()
}

/// First localized label: prefers English (1033), else the first one.
fn label(n: Option<Node>, item: &str) -> String {
    let Some(n) = n else { return String::new() };
    let items: Vec<_> = children(n, item).collect();
    items
        .iter()
        .find(|i| attr(**i, "languagecode") == "1033")
        .or(items.first())
        .map(|i| attr(*i, "description"))
        .unwrap_or_default()
}

fn parse_xml(src: &str) -> Result<Document<'_>> {
    let opts = roxmltree::ParsingOptions {
        allow_dtd: false,
        ..Default::default()
    };
    Ok(Document::parse_with_options(src, opts)?)
}

// ---------- solution ----------

pub fn parse_solution(files: &SolutionFiles) -> Result<Solution> {
    let mut s = Solution::default();

    let solution_xml = files.get_text("solution.xml").unwrap_or_default();
    let doc = parse_xml(&solution_xml).context("cannot parse solution.xml")?;
    parse_manifest(&doc, &mut s);

    let mut workflow_names = HashMap::new();
    if let Some(cust) = files.get_text("customizations.xml") {
        let doc = parse_xml(&cust).context("cannot parse customizations.xml")?;
        workflow_names = parse_customizations(doc.root_element(), &mut s);
    }

    // Unpacked folders keep tables and option sets in separate files.
    for (_, data) in files.find("entities/", "/entity.xml") {
        let src = bytes_to_string(data);
        if let Ok(doc) = parse_xml(&src) {
            s.tables.push(parse_table(doc.root_element()));
        }
    }
    for (_, data) in files.find("optionsets/", ".xml") {
        let src = bytes_to_string(data);
        if let Ok(doc) = parse_xml(&src) {
            s.option_sets.push(parse_option_set(doc.root_element()));
        }
    }

    // Unpacked folders keep flow names in Workflows/<file>.json.data.xml.
    for (_, data) in files.find("workflows/", ".json.data.xml") {
        let src = bytes_to_string(data);
        if let Ok(doc) = parse_xml(&src) {
            let w = doc.root_element();
            let file = text(w, "JsonFileName");
            let file = file.rsplit('/').next().unwrap_or(&file).to_lowercase();
            if !file.is_empty() {
                workflow_names
                    .entry(file)
                    .or_insert_with(|| attr(w, "Name"));
            }
        }
    }

    for (_, data) in files.find(
        "environmentvariabledefinitions/",
        "environmentvariabledefinition.xml",
    ) {
        let src = bytes_to_string(data);
        if let Ok(doc) = parse_xml(&src) {
            s.environment_variables
                .push(parse_env_var(doc.root_element()));
        }
    }

    for (name, data) in files.find("workflows/", ".json") {
        let src = bytes_to_string(data);
        match parse_flow(&src) {
            Ok(mut flow) => {
                let file = name.rsplit('/').next().unwrap_or(name);
                if flow.name.is_empty() {
                    flow.name = workflow_names
                        .get(&file.to_lowercase())
                        .cloned()
                        .unwrap_or_else(|| strip_guid(file.trim_end_matches(".json")));
                }
                s.flows.push(flow);
            }
            Err(e) => eprintln!("warning: skipped flow {name}: {e}"),
        }
    }

    // Root components that are known only by id: show the flow name.
    for c in &mut s.components {
        if let Some(n) = workflow_names.get(&c.name.to_lowercase()) {
            c.name = n.clone();
        }
    }

    s.tables.sort_by(|a, b| {
        a.display_name
            .to_lowercase()
            .cmp(&b.display_name.to_lowercase())
    });
    s.flows
        .sort_by_key(|a| a.name.to_lowercase());
    s.option_sets
        .sort_by(|a, b| a.display_name.cmp(&b.display_name));
    s.environment_variables
        .sort_by(|a, b| a.display_name.cmp(&b.display_name));
    s.relationships.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(s)
}

fn strip_guid(name: &str) -> String {
    // "MyFlow-CD7AD75F-F442-EF11-8409-0022480BF39E" -> "MyFlow"
    if name.len() > 37 {
        let (head, tail) = name.split_at(name.len() - 36);
        if tail.chars().filter(|c| *c == '-').count() == 4 {
            return head.trim_end_matches(['-', '_', ' ']).to_string();
        }
    }
    name.to_string()
}

fn parse_manifest(doc: &Document, s: &mut Solution) {
    let Some(m) = path(doc.root_element(), "SolutionManifest") else {
        return;
    };
    s.unique_name = text(m, "UniqueName");
    s.display_name = label(child(m, "LocalizedNames"), "LocalizedName");
    if s.display_name.is_empty() {
        s.display_name = s.unique_name.clone();
    }
    s.description = label(child(m, "Descriptions"), "Description");
    s.version = text(m, "Version");
    s.managed = flag(m, "Managed");
    if let Some(p) = child(m, "Publisher") {
        // Note: we do not copy e-mail, phone or address details of the
        // publisher into the documentation on purpose.
        s.publisher = Publisher {
            unique_name: text(p, "UniqueName"),
            display_name: label(child(p, "LocalizedNames"), "LocalizedName"),
            prefix: text(p, "CustomizationPrefix"),
            option_value_prefix: text(p, "CustomizationOptionValuePrefix"),
        };
    }
    if let Some(rc) = child(m, "RootComponents") {
        for c in children(rc, "RootComponent") {
            let name = {
                let n = attr(c, "schemaName");
                if n.is_empty() {
                    attr(c, "id").trim_matches(['{', '}']).to_string()
                } else {
                    n
                }
            };
            s.components.push(Component {
                type_name: component_type(&attr(c, "type")).to_string(),
                name,
            });
        }
    }
    if let Some(md) = child(m, "MissingDependencies") {
        for d in children(md, "MissingDependency") {
            let (Some(r), Some(dep)) = (child(d, "Required"), child(d, "Dependent")) else {
                continue;
            };
            let nm = |n: Node| {
                let dn = attr(n, "displayName");
                if dn.is_empty() {
                    attr(n, "schemaName")
                } else {
                    dn
                }
            };
            s.missing_dependencies.push(Dependency {
                required_type: component_type(&attr(r, "type")).to_string(),
                required_name: nm(r),
                required_solution: attr(r, "solution"),
                dependent_type: component_type(&attr(dep, "type")).to_string(),
                dependent_name: nm(dep),
            });
        }
    }
}

/// Returns a map: lower-case flow JSON file name or workflow id -> display name.
fn parse_customizations(root: Node, s: &mut Solution) -> HashMap<String, String> {
    let mut workflow_names = HashMap::new();

    if let Some(ents) = child(root, "Entities") {
        for e in children(ents, "Entity") {
            s.tables.push(parse_table(e));
        }
    }
    if let Some(rels) = child(root, "EntityRelationships") {
        for r in children(rels, "EntityRelationship") {
            s.relationships.push(Relationship {
                name: attr(r, "Name"),
                kind: text(r, "EntityRelationshipType"),
                referenced: text(r, "ReferencedEntityName"),
                referencing: text(r, "ReferencingEntityName"),
                lookup: text(r, "ReferencingAttributeName"),
                cascade_delete: text(r, "CascadeDelete"),
            });
            if text(r, "EntityRelationshipType") == "ManyToMany" {
                let last = s.relationships.last_mut().unwrap();
                last.referenced = text(r, "FirstEntityName");
                last.referencing = text(r, "SecondEntityName");
                last.lookup = text(r, "IntersectEntityName");
            }
        }
    }
    if let Some(os) = child(root, "optionsets") {
        for o in children(os, "optionset") {
            s.option_sets.push(parse_option_set(o));
        }
    }
    if let Some(wfs) = child(root, "Workflows") {
        for w in children(wfs, "Workflow") {
            let id = attr(w, "WorkflowId")
                .trim_matches(['{', '}'])
                .to_lowercase();
            if !id.is_empty() {
                workflow_names.insert(id, attr(w, "Name"));
            }
            let file = text(w, "JsonFileName");
            if !file.is_empty() {
                let file = file.rsplit('/').next().unwrap_or(&file).to_lowercase();
                workflow_names.insert(file, attr(w, "Name"));
            }
        }
    }
    if let Some(apps) = child(root, "CanvasApps") {
        for a in children(apps, "CanvasApp") {
            s.canvas_apps.push(parse_canvas_app(a));
        }
    }
    if let Some(apps) = child(root, "AppModules") {
        for a in children(apps, "AppModule") {
            let mut tables = Vec::new();
            if let Some(comps) = child(a, "AppModuleComponents") {
                for c in children(comps, "AppModuleComponent") {
                    if attr(c, "type") == "1" {
                        tables.push(attr(c, "schemaName"));
                    }
                }
            }
            s.model_driven_apps.push(ModelDrivenApp {
                unique_name: text(a, "UniqueName"),
                display_name: label(child(a, "LocalizedNames"), "LocalizedName"),
                tables,
            });
        }
    }
    if let Some(crs) = child(root, "connectionreferences") {
        for c in children(crs, "connectionreference") {
            s.connection_references.push(ConnectionReference {
                logical_name: attr(c, "connectionreferencelogicalname"),
                display_name: text(c, "connectionreferencedisplayname"),
                connector: last_segment(&text(c, "connectorid")),
            });
        }
    }
    if let Some(roles) = child(root, "Roles") {
        for r in children(roles, "Role") {
            let mut privileges = Vec::new();
            if let Some(ps) = child(r, "RolePrivileges") {
                for p in children(ps, "RolePrivilege") {
                    privileges.push((attr(p, "name"), attr(p, "level")));
                }
            }
            s.security_roles.push(SecurityRole {
                name: attr(r, "name"),
                privileges,
            });
        }
    }
    if let Some(wrs) = child(root, "WebResources") {
        for w in children(wrs, "WebResource") {
            s.web_resources.push(WebResource {
                name: text(w, "Name"),
                display_name: text(w, "DisplayName"),
                kind: web_resource_type(&text(w, "WebResourceType")).to_string(),
            });
        }
    }
    workflow_names
}

fn parse_table(e: Node) -> Table {
    let name_node = child(e, "Name");
    let info = path(e, "EntityInfo/entity");
    let schema_name = name_node
        .and_then(|n| n.text())
        .map(|t| t.trim().to_string())
        .filter(|t| !t.is_empty())
        .or_else(|| info.map(|i| attr(i, "Name")))
        .unwrap_or_default();
    let mut t = Table {
        display_name: name_node
            .map(|n| attr(n, "LocalizedName"))
            .unwrap_or_default(),
        schema_name,
        ..Default::default()
    };
    if t.display_name.is_empty() {
        t.display_name = t.schema_name.clone();
    }
    if let Some(i) = info {
        t.description = label(child(i, "Descriptions"), "Description");
        t.entity_set_name = text(i, "EntitySetName");
        t.ownership = match text(i, "OwnershipTypeMask").as_str() {
            "UserOwned" => "User or team".into(),
            "OrgOwned" | "OrganizationOwned" => "Organization".into(),
            other => other.to_string(),
        };
        t.is_activity = flag(i, "IsActivity");
        t.audit_enabled = flag(i, "IsAuditEnabled");
        t.change_tracking = flag(i, "ChangeTrackingEnabled");
        if let Some(attrs) = child(i, "attributes") {
            for a in children(attrs, "attribute") {
                let logical = text(a, "LogicalName");
                let ml = text(a, "MaxLength");
                t.columns.push(Column {
                    display_name: label(child(a, "displaynames"), "displayname"),
                    data_type: data_type(&text(a, "Type")).to_string(),
                    required: matches!(
                        text(a, "RequiredLevel").as_str(),
                        "required" | "systemrequired"
                    ),
                    custom: flag(a, "IsCustomField"),
                    is_default: DEFAULT_COLUMNS.contains(&logical.as_str()),
                    max_length: (!ml.is_empty()).then_some(ml),
                    logical_name: logical,
                });
            }
            t.columns.sort_by(|a, b| {
                a.display_name
                    .to_lowercase()
                    .cmp(&b.display_name.to_lowercase())
            });
        }
    }
    if let Some(forms) = path(e, "FormXml/forms") {
        for f in children(forms, "systemform") {
            t.forms
                .push(label(child(f, "LocalizedNames"), "LocalizedName"));
        }
    }
    if let Some(views) = path(e, "SavedQueries/savedqueries") {
        for v in children(views, "savedquery") {
            t.views
                .push(label(child(v, "LocalizedNames"), "LocalizedName"));
        }
    }
    t
}

fn parse_option_set(o: Node) -> OptionSet {
    let mut set = OptionSet {
        name: attr(o, "Name"),
        display_name: label(child(o, "displaynames"), "displayname"),
        is_global: flag(o, "IsGlobal"),
        options: Vec::new(),
    };
    if set.display_name.is_empty() {
        set.display_name = attr(o, "localizedName");
    }
    if let Some(opts) = child(o, "options") {
        for op in children(opts, "option") {
            set.options
                .push((attr(op, "value"), label(child(op, "labels"), "label")));
        }
    }
    set
}

fn parse_canvas_app(a: Node) -> CanvasApp {
    let mut app = CanvasApp {
        name: text(a, "Name"),
        display_name: text(a, "DisplayName"),
        description: text(a, "Description"),
        ..Default::default()
    };
    if let Ok(Value::Object(refs)) = serde_json::from_str::<Value>(&text(a, "ConnectionReferences"))
    {
        let set: BTreeSet<String> = refs
            .values()
            .filter_map(|r| r.get("id").and_then(Value::as_str))
            .map(last_segment)
            .collect();
        app.connectors = set.into_iter().collect();
    }
    if let Ok(v) = serde_json::from_str::<Value>(&text(a, "CdsDependencies"))
        && let Some(deps) = v.get("cdsdependencies").and_then(Value::as_array) {
            let set: BTreeSet<String> = deps
                .iter()
                .filter(|d| d.get("componenttype").and_then(Value::as_str) == Some("entity"))
                .filter_map(|d| {
                    d.get("logicalname")
                        .and_then(Value::as_str)
                        .map(String::from)
                })
                .collect();
            app.tables = set.into_iter().collect();
        }
    app
}

fn parse_env_var(root: Node) -> EnvironmentVariable {
    let dn = child(root, "displayname");
    let desc = child(root, "description");
    let default_value = text(root, "defaultvalue");
    EnvironmentVariable {
        schema_name: attr(root, "schemaname"),
        display_name: dn
            .map(|d| attr(d, "default"))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| label(dn, "label")),
        description: desc
            .map(|d| attr(d, "default"))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| label(desc, "label")),
        var_type: env_var_type(&text(root, "type")).to_string(),
        default_value: (!default_value.is_empty()).then_some(default_value),
        required: flag(root, "isrequired"),
    }
}

// ---------- cloud flows ----------

pub fn parse_flow(json: &str) -> Result<Flow> {
    let v: Value = serde_json::from_str(json)?;
    let props = v.get("properties").unwrap_or(&v);
    let def = props.get("definition").context("flow has no definition")?;

    let mut conn_map: HashMap<String, String> = HashMap::new();
    if let Some(Value::Object(refs)) = props.get("connectionReferences") {
        for (key, r) in refs {
            let api = r
                .pointer("/api/name")
                .and_then(Value::as_str)
                .unwrap_or(key);
            conn_map.insert(key.clone(), last_segment(api));
        }
    }
    let mut connectors: Vec<String> = conn_map
        .values()
        .cloned()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    connectors.retain(|c| !c.is_empty());

    let trigger = def
        .get("triggers")
        .and_then(Value::as_object)
        .and_then(|t| t.iter().next())
        .map(|(name, t)| parse_action(name, t, &conn_map));

    let actions = def
        .get("actions")
        .and_then(Value::as_object)
        .map(|a| parse_actions(a, &conn_map))
        .unwrap_or_default();

    let mut parameters = Vec::new();
    if let Some(Value::Object(ps)) = def.get("parameters") {
        for (k, p) in ps {
            if k.starts_with('$') {
                continue;
            }
            let ty = p
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            parameters.push((k.clone(), ty));
        }
    }

    Ok(Flow {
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
        trigger,
        actions,
        connectors,
        parameters,
    })
}

/// Parse sibling actions and sort them in run order (runAfter graph),
/// keeping the JSON order when two actions can run at the same time.
fn parse_actions(map: &Map<String, Value>, conn: &HashMap<String, String>) -> Vec<Action> {
    let mut pending: Vec<Action> = map.iter().map(|(n, v)| parse_action(n, v, conn)).collect();
    let names: BTreeSet<String> = pending.iter().map(|a| a.name.clone()).collect();
    let mut placed: BTreeSet<String> = BTreeSet::new();
    let mut ordered = Vec::with_capacity(pending.len());
    while !pending.is_empty() {
        let pos = pending
            .iter()
            .position(|a| {
                a.run_after
                    .iter()
                    .all(|r| placed.contains(r) || !names.contains(r))
            })
            .unwrap_or(0); // a cycle should not happen; avoid an endless loop
        let a = pending.remove(pos);
        placed.insert(a.name.clone());
        ordered.push(a);
    }
    ordered
}

fn parse_action(name: &str, v: &Value, conn: &HashMap<String, String>) -> Action {
    let s = |p: &str| v.pointer(p).and_then(Value::as_str).map(String::from);
    let action_type = s("/type").unwrap_or_default();

    let connector = s("/inputs/host/apiId")
        .map(|a| last_segment(&a))
        .or_else(|| {
            s("/inputs/host/connectionName")
                .map(|c| conn.get(&c).cloned().unwrap_or_else(|| last_segment(&c)))
        })
        .or_else(|| s("/inputs/host/connection/name").map(|c| last_segment(&c)));

    let run_after = v
        .get("runAfter")
        .and_then(Value::as_object)
        .map(|m| m.keys().cloned().collect())
        .unwrap_or_default();

    let expression = match action_type.to_lowercase().as_str() {
        "foreach" => v.get("foreach").map(compact),
        "if" | "switch" | "until" => v.get("expression").map(compact),
        "recurrence" => v.get("recurrence").map(compact),
        _ => v.get("recurrence").map(compact),
    };

    let mut branches = Vec::new();
    let mut push = |label: &str, node: Option<&Value>| {
        if let Some(Value::Object(m)) = node {
            branches.push((label.to_string(), parse_actions(m, conn)));
        }
    };
    match action_type.to_lowercase().as_str() {
        "if" => {
            push("Yes", v.get("actions"));
            push("No", v.pointer("/else/actions"));
        }
        "switch" => {
            if let Some(Value::Object(cases)) = v.get("cases") {
                for (cname, c) in cases {
                    let lbl = c.get("case").map(compact).unwrap_or_else(|| cname.clone());
                    push(&format!("Case {lbl}"), c.get("actions"));
                }
            }
            push("Default", v.pointer("/default/actions"));
        }
        _ => push("", v.get("actions")),
    }

    Action {
        name: name.to_string(),
        action_type,
        connector,
        operation: s("/inputs/host/operationId"),
        description: s("/description"),
        run_after,
        expression,
        branches,
    }
}

fn compact(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// "/providers/Microsoft.PowerApps/apis/shared_office365" -> "office365"
fn last_segment(s: &str) -> String {
    let last = s.trim_end_matches('/').rsplit('/').next().unwrap_or(s);
    last.strip_prefix("shared_").unwrap_or(last).to_string()
}

// ---------- lookup tables (from PowerDocu) ----------

/// Columns that Dataverse adds to every table (TableEntity.defaultColumns).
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

/// Lookups that every table has (TableEntity.defaultLookupColumns).
pub const DEFAULT_LOOKUPS: &[&str] = &[
    "createdby",
    "createdonbehalfby",
    "modifiedby",
    "modifiedonbehalfby",
    "ownerid",
    "owningbusinessunit",
    "owningteam",
    "owninguser",
];

fn data_type(t: &str) -> &str {
    match t {
        "bit" => "Yes/No",
        "datetime" => "Date and time",
        "decimal" => "Decimal",
        "file" => "File",
        "float" => "Float",
        "int" => "Whole number",
        "bigint" => "Big integer",
        "lookup" => "Lookup",
        "customer" => "Customer",
        "nvarchar" => "Single line of text",
        "ntext" => "Multiple lines of text",
        "memo" => "Multiple lines of text",
        "owner" => "Owner",
        "money" => "Currency",
        "picklist" => "Choice",
        "multiselectpicklist" => "Choices",
        "primarykey" => "Primary key",
        "state" => "Status",
        "status" => "Status reason",
        "uniqueidentifier" => "Unique identifier",
        "image" => "Image",
        "partylist" => "Party list",
        "virtual" => "Virtual",
        "entityname" => "Table name",
        other => other,
    }
}

pub fn component_type(id: &str) -> &str {
    match id {
        "1" => "Table",
        "2" => "Column",
        "3" => "Relationship",
        "9" => "Choice (option set)",
        "10" => "Table relationship",
        "14" => "Table key",
        "20" => "Security role",
        "24" | "60" => "Form",
        "25" => "Organization",
        "26" => "View",
        "29" => "Process / flow",
        "31" => "Report",
        "36" => "Email template",
        "59" => "Chart",
        "61" => "Web resource",
        "62" => "Site map",
        "63" => "Connection role",
        "65" => "Hierarchy rule",
        "66" => "Custom control (PCF)",
        "70" => "Field security profile",
        "80" => "Model-driven app",
        "90" => "Plug-in type",
        "91" => "Plug-in assembly",
        "92" => "SDK message processing step",
        "95" => "Service endpoint",
        "152" => "SLA",
        "161" => "Mobile offline profile",
        "300" => "Canvas app",
        "371" | "372" => "Connector",
        "380" | "EnvironmentVariableDefinition" => "Environment variable",
        "381" => "Environment variable value",
        "400" | "401" | "402" => "AI model",
        "10029" | "10030" | "10031" => "Copilot Studio component",
        "connectionreference" => "Connection reference",
        "" => "Unknown",
        other => other,
    }
}

fn env_var_type(t: &str) -> &str {
    match t {
        "100000000" => "Text",
        "100000001" => "Number",
        "100000002" => "Yes/No",
        "100000003" => "JSON",
        "100000004" => "Data source",
        "100000005" => "Secret",
        other => other,
    }
}

fn web_resource_type(t: &str) -> &str {
    match t {
        "1" => "HTML",
        "2" => "CSS",
        "3" => "JavaScript",
        "4" => "XML",
        "5" => "PNG",
        "6" => "JPG",
        "7" => "GIF",
        "8" => "Silverlight",
        "9" => "XSL",
        "10" => "ICO",
        "11" => "SVG",
        "12" => "RESX",
        other => other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLOW: &str = r#"{
      "name": "abc",
      "properties": {
        "displayName": " Test flow ",
        "connectionReferences": {
          "shared_office365_1": { "api": { "name": "shared_office365" } }
        },
        "definition": {
          "triggers": { "Recurrence": { "type": "Recurrence", "recurrence": { "frequency": "Day", "interval": 1 } } },
          "actions": {
            "Send_mail": {
              "type": "OpenApiConnection",
              "runAfter": { "Check": ["Succeeded"] },
              "inputs": { "host": { "connectionName": "shared_office365_1", "operationId": "SendEmailV2" } }
            },
            "Check": {
              "type": "If",
              "runAfter": {},
              "expression": { "equals": [1, 1] },
              "actions": { "Yes_step": { "type": "Compose", "runAfter": {} } },
              "else": { "actions": { "No_step": { "type": "Compose", "runAfter": {} } } }
            }
          }
        }
      }
    }"#;

    #[test]
    fn parses_flow_and_orders_actions_by_run_after() {
        let f = parse_flow(FLOW).unwrap();
        assert_eq!(f.name, "Test flow");
        assert_eq!(f.connectors, vec!["office365"]);
        assert_eq!(f.trigger.as_ref().unwrap().action_type, "Recurrence");
        let names: Vec<_> = f.actions.iter().map(|a| a.name.as_str()).collect();
        assert_eq!(names, ["Check", "Send_mail"]);
        assert_eq!(f.actions[1].connector.as_deref(), Some("office365"));
        assert_eq!(f.actions[1].operation.as_deref(), Some("SendEmailV2"));
        let labels: Vec<_> = f.actions[0].branches.iter().map(|b| b.0.as_str()).collect();
        assert_eq!(labels, ["Yes", "No"]);
        assert_eq!(f.actions.iter().map(Action::count).sum::<usize>(), 4);
    }

    #[test]
    fn strips_guid_from_flow_file_name() {
        assert_eq!(
            strip_guid("CopyDueDate-9048F760-5A9B-EF11-8A6A-000D3A348B6B"),
            "CopyDueDate"
        );
        assert_eq!(strip_guid("Short"), "Short");
    }

    #[test]
    fn parses_manifest() {
        let xml = r#"<ImportExportXml><SolutionManifest>
            <UniqueName>Demo</UniqueName>
            <LocalizedNames><LocalizedName description="Demo solution" languagecode="1033"/></LocalizedNames>
            <Version>1.2.3.4</Version><Managed>1</Managed>
            <Publisher><UniqueName>kaizen</UniqueName><CustomizationPrefix>kz</CustomizationPrefix></Publisher>
            <RootComponents><RootComponent type="1" schemaName="kz_project"/><RootComponent type="300" schemaName="kz_app"/></RootComponents>
        </SolutionManifest></ImportExportXml>"#;
        let doc = parse_xml(xml).unwrap();
        let mut s = Solution::default();
        parse_manifest(&doc, &mut s);
        assert_eq!(s.display_name, "Demo solution");
        assert!(s.managed);
        assert_eq!(s.publisher.prefix, "kz");
        assert_eq!(s.components[0].type_name, "Table");
        assert_eq!(s.components[1].type_name, "Canvas app");
    }
}
