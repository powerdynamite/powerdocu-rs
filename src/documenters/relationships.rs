//! Port of SolutionRelationshipAnalyzer.cs: which solution components use
//! which other components. Later stages add the flow, app, agent, MDA, BPF
//! and desktop flow collectors.

use crate::common::charset::get_safe_name;
use std::collections::{HashMap, HashSet};

use crate::context::Context;

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ComponentNode {
    pub kind: String,
    pub name: String,
}

#[derive(Clone, Debug)]
pub struct Relationship {
    pub source_type: String,
    pub source_name: String,
    pub target_type: String,
    pub target_name: String,
    pub label: String,
}

fn rel(st: &str, sn: &str, tt: &str, tn: &str, l: &str) -> Relationship {
    Relationship {
        source_type: st.into(),
        source_name: sn.into(),
        target_type: tt.into(),
        target_name: tn.into(),
        label: l.into(),
    }
}

fn node(k: &str, n: &str) -> ComponentNode {
    ComponentNode {
        kind: k.into(),
        name: n.into(),
    }
}

pub fn analyze(ctx: &Context) -> (Vec<Relationship>, Vec<ComponentNode>) {
    let mut rels = Vec::new();
    let mut all: Vec<ComponentNode> = Vec::new();
    let mut seen = HashSet::new();
    let mut add = |n: ComponentNode| {
        if seen.insert(n.clone()) {
            all.push(n);
        }
    };
    let s = ctx.solution.as_ref().unwrap();
    for a in ctx.agents.iter().map(|a| &a.name) {
        add(node("Agent", a));
    }
    for f in &ctx.flows {
        add(node("Flow", &f.name));
    }
    for a in &ctx.apps {
        add(node("Canvas App", &a.name));
    }
    for m in &ctx.app_modules {
        add(node("Model-Driven App", &m.display_name()));
    }
    for b in &ctx.business_process_flows {
        add(node("Business Process Flow", &b.display_name()));
    }
    for d in &ctx.desktop_flows {
        add(node("Desktop Flow", &d.display_name()));
    }
    if let Some(c) = s.customizations.as_ref() {
        for t in c.entities() {
            let mut n = t.localized_name();
            if n.is_empty() {
                n = t.name();
            }
            add(node("Table", &n));
        }
        for n in super::solution::ai_model_names(ctx) {
            add(node("AI Model", &n));
        }
    }
    for v in &s.environment_variables {
        add(node("Environment Variable", &v.display_name));
    }
    for c in &s.components {
        let d = ctx.display_name_for_component(c);
        match c.kind.as_str() {
            "Workflow" | "Entity" | "Canvas App" | "AI Project" => {}
            "Connector" | "Connection Reference" => add(node(
                "Connector",
                &crate::common::connectors::resolve_display_name(&d),
            )),
            "Role" => add(node("Security Role", &d)),
            "Option Set" => add(node("Option Set", &d)),
            k => add(node(k, &d)),
        }
    }

    // CollectAgentRelationships
    for a in &ctx.agents {
        for t in a.all_tool_infos() {
            if let Some(id) = t.flow_id.as_deref().filter(|i| !i.is_empty())
                && let Some(flow_name) = ctx.flow_name_by_id(id).filter(|n| !n.is_empty())
            {
                rels.push(rel("Agent", &a.name, "Flow", &flow_name, "uses as tool"));
            }
            if let Some(cr) = t.connection_reference.as_deref().filter(|c| !c.is_empty()) {
                let cn = crate::common::connectors::resolve_display_name(cr);
                rels.push(rel("Agent", &a.name, "Connector", &cn, "uses connector"));
            }
        }
        for c in a.all_connected_agent_infos() {
            let mut target = c.name.clone();
            if !c.bot_schema_name.is_empty() {
                let r = ctx.agent_name_by_schema_name(&c.bot_schema_name);
                if !r.is_empty() {
                    target = r;
                }
            }
            rels.push(rel("Agent", &a.name, "Agent", &target, "invokes agent"));
        }
        for e in &a.dv_table_search_entities {
            if let Some(ln) = e.entity_logical_name.as_deref().filter(|l| !l.is_empty()) {
                let mut tn = ctx.table_display_name(ln);
                if tn.is_empty() {
                    tn = ln.to_string();
                }
                rels.push(rel("Agent", &a.name, "Table", &tn, "knowledge source"));
            }
        }
        let mut added: HashSet<String> = HashSet::new();
        for op in &a.ai_plugin_operations {
            let Some(id) = op.ai_model_id.as_deref().filter(|i| !i.is_empty()) else {
                continue;
            };
            let id = id.trim_matches(['{', '}']);
            let Some(m) = a
                .ai_models
                .iter()
                .find(|m| m.id().trim_matches(['{', '}']).eq_ignore_ascii_case(id))
            else {
                continue;
            };
            let n = m.name();
            if !n.is_empty() && added.insert(n.to_lowercase()) {
                rels.push(rel("Agent", &a.name, "AI Model", &n, "uses AI model"));
            }
        }
    }

    // CollectFlowRelationships
    let dataverse = |c: &str| {
        c.eq_ignore_ascii_case("commondataserviceforapps")
            || c.eq_ignore_ascii_case("commondataservice")
    };
    let table_display = |schema: &str| -> String {
        match ctx
            .tables()
            .iter()
            .find(|t| t.name().eq_ignore_ascii_case(schema))
        {
            Some(t) if !t.localized_name().is_empty() => t.localized_name(),
            Some(t) => t.name(),
            None => schema.to_string(),
        }
    };
    for f in &ctx.flows {
        for c in &f.connection_references {
            if !c.name.is_empty() {
                let cn = crate::common::connectors::resolve_display_name(&c.name);
                rels.push(rel("Flow", &f.name, "Connector", &cn, "uses connector"));
            }
        }
        let mut tables_added: HashSet<String> = HashSet::new();
        for a in &f.actions.nodes {
            if a.connection.is_empty() || !dataverse(&a.connection) {
                continue;
            }
            if let Some(e) = super::flow::entity_name_from_inputs(&a.action_inputs)
                && tables_added.insert(e.to_lowercase())
            {
                rels.push(rel(
                    "Flow",
                    &f.name,
                    "Table",
                    &table_display(&e),
                    "uses table",
                ));
            }
        }
        if let Some(t) = &f.trigger
            && dataverse(&t.connector)
            && let Some(e) = super::flow::entity_name_from_inputs(&t.inputs)
            && tables_added.insert(e.to_lowercase())
        {
            rels.push(rel(
                "Flow",
                &f.name,
                "Table",
                &table_display(&e),
                "uses table",
            ));
        }
        let mut child_added: HashSet<String> = HashSet::new();
        for a in &f.actions.nodes {
            if !a.kind.eq_ignore_ascii_case("Workflow") {
                continue;
            }
            for inp in &a.action_inputs {
                if !inp.operator.eq_ignore_ascii_case("host") {
                    continue;
                }
                let Some(r) = inp
                    .child_str("workflowReferenceName")
                    .filter(|r| !r.is_empty())
                else {
                    continue;
                };
                if let Some(child) = ctx.flow_name_by_id(r).filter(|c| !c.is_empty())
                    && child_added.insert(child.to_lowercase())
                {
                    rels.push(rel("Flow", &f.name, "Flow", &child, "calls flow"));
                }
            }
        }
    }

    // CollectAppRelationships
    {
        let mut flows_by_safe: HashMap<String, String> = HashMap::new();
        for f in &ctx.flows {
            flows_by_safe
                .entry(get_safe_name(&f.name).to_lowercase())
                .or_insert_with(|| f.name.clone());
        }
        let mut by_schema: HashMap<String, String> = HashMap::new();
        let mut by_display: HashMap<String, String> = HashMap::new();
        if let Some(c) = s.customizations.as_ref() {
            for t in c.entities() {
                let mut d = t.localized_name();
                if d.is_empty() {
                    d = t.name();
                }
                by_schema.insert(t.name().to_lowercase(), d.clone());
                if !t.localized_name().is_empty() {
                    by_display.insert(t.localized_name().to_lowercase(), d);
                }
            }
        }
        for app in &ctx.apps {
            for ds in &app.data_sources {
                if ds.is_sample()
                    || ds.is_auxiliary()
                    || ds.name.is_empty()
                    || ds.kind == "CollectionDataSourceInfo"
                {
                    continue;
                }
                if ds.is_flow() {
                    let name = flows_by_safe
                        .get(&get_safe_name(&ds.name).to_lowercase())
                        .cloned()
                        .unwrap_or_else(|| ds.name.clone());
                    rels.push(rel("Canvas App", &app.name, "Flow", &name, "calls flow"));
                    continue;
                }
                let matched = ds
                    .table_definition()
                    .and_then(|info| {
                        let logical = info.logical_name.clone().filter(|l| !l.is_empty())?;
                        Some(
                            by_schema
                                .get(&logical.to_lowercase())
                                .cloned()
                                .unwrap_or_else(|| info.display_name.clone().unwrap_or(logical)),
                        )
                    })
                    .or_else(|| by_schema.get(&ds.name.to_lowercase()).cloned())
                    .or_else(|| by_display.get(&ds.name.to_lowercase()).cloned());
                match matched {
                    Some(t) => rels.push(rel("Canvas App", &app.name, "Table", &t, "data source")),
                    None => rels.push(rel(
                        "Canvas App",
                        &app.name,
                        "Data Source",
                        &ds.name,
                        "data source",
                    )),
                }
            }
        }
    }

    // CollectModelDrivenAppRelationships
    for m in &ctx.app_modules {
        let app = m.display_name();
        for t in m.tables() {
            let mut n = ctx.table_display_name(&t.schema_name);
            if n.is_empty() {
                n = t.schema_name.clone();
            }
            rels.push(rel("Model-Driven App", &app, "Table", &n, "uses table"));
        }
        if let Some(sm) = &m.site_map {
            for a in &sm.areas {
                for g in &a.groups {
                    for sa in &g.sub_areas {
                        if !sa.entity.is_empty() {
                            let mut n = ctx.table_display_name(&sa.entity);
                            if n.is_empty() {
                                n = sa.entity.clone();
                            }
                            rels.push(rel("Model-Driven App", &app, "Table", &n, "navigates to"));
                        }
                    }
                }
            }
        }
    }

    // CollectBPFRelationships
    {
        let by_schema = |schema: &str| -> String {
            match ctx
                .tables()
                .iter()
                .find(|t| t.name().eq_ignore_ascii_case(schema))
            {
                Some(t) if !t.localized_name().is_empty() => t.localized_name(),
                Some(t) => t.name(),
                None => schema.to_string(),
            }
        };
        for b in &ctx.business_process_flows {
            let name = b.display_name();
            let mut added: HashSet<String> = HashSet::new();
            if let Some(pe) = b.primary_entity.as_ref().filter(|p| !p.is_empty()) {
                rels.push(rel(
                    "Business Process Flow",
                    &name,
                    "Table",
                    &by_schema(pe),
                    "primary entity",
                ));
                added.insert(pe.to_lowercase());
            }
            for st in &b.stages {
                if let Some(e) = st.entity_name.as_ref().filter(|e| !e.is_empty())
                    && added.insert(e.to_lowercase())
                {
                    rels.push(rel(
                        "Business Process Flow",
                        &name,
                        "Table",
                        &by_schema(e),
                        "stage entity",
                    ));
                }
            }
        }
    }

    // Table relationships
    if let Some(c) = s.customizations.as_ref() {
        let tables = c.entities();
        let resolve = |schema: &str| -> String {
            match tables
                .iter()
                .find(|t| t.name().eq_ignore_ascii_case(schema))
            {
                Some(t) if !t.localized_name().is_empty() => t.localized_name(),
                _ => schema.to_string(),
            }
        };
        let ers = c.entity_relationships();
        for er in ers.iter().filter(|r| r.relationship_type() == "ManyToMany") {
            rels.push(rel(
                "Table",
                &resolve(&er.first_entity_name()),
                "Table",
                &resolve(&er.second_entity_name()),
                "many-to-many",
            ));
        }
        for t in tables {
            let mut tn = t.localized_name();
            if tn.is_empty() {
                tn = t.name();
            }
            for col in t
                .columns()
                .iter()
                .filter(|c| c.is_non_default_lookup_column())
            {
                if let Some(er) = ers.iter().find(|r| {
                    r.referencing_attribute_name()
                        .eq_ignore_ascii_case(&col.logical_name())
                }) {
                    rels.push(rel(
                        "Table",
                        &tn,
                        "Table",
                        &resolve(&er.referenced_entity_name()),
                        "lookup",
                    ));
                }
            }
        }
    }

    // NormalizeTableNames
    let mut map: HashMap<String, String> = HashMap::new();
    if let Some(c) = s.customizations.as_ref() {
        for t in c.entities() {
            let schema = t.name();
            let mut d = t.localized_name();
            if d.is_empty() {
                d = schema.clone();
            }
            if !schema.is_empty() {
                map.insert(schema.to_lowercase(), d.clone());
            }
            let set = t.entity_set_name();
            if !set.is_empty() {
                map.entry(set.to_lowercase()).or_insert(d);
            }
        }
    }
    // Source B: canvas app TableDefinition metadata, for tables not in the solution.
    for app in &ctx.apps {
        for ds in &app.data_sources {
            let Some(info) = ds.table_definition() else {
                continue;
            };
            let Some(display) = info.display_name.clone().filter(|d| !d.is_empty()) else {
                continue;
            };
            if let Some(l) = info.logical_name.as_ref().filter(|l| !l.is_empty()) {
                map.entry(l.to_lowercase())
                    .or_insert_with(|| display.clone());
            }
            if let Some(e) = info.entity_set_name.as_ref().filter(|e| !e.is_empty()) {
                map.entry(e.to_lowercase()).or_insert(display);
            }
        }
    }
    if map.is_empty() {
        return (rels, all);
    }
    for r in rels.iter_mut() {
        if r.source_type == "Table"
            && let Some(v) = map.get(&r.source_name.to_lowercase())
        {
            r.source_name = v.clone();
        }
        if r.target_type == "Table"
            && let Some(v) = map.get(&r.target_name.to_lowercase())
        {
            r.target_name = v.clone();
        }
    }
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    for mut n in all {
        if n.kind == "Table"
            && let Some(v) = map.get(&n.name.to_lowercase())
        {
            n.name = v.clone();
        }
        if seen.insert(n.clone()) {
            out.push(n);
        }
    }
    (rels, out)
}
