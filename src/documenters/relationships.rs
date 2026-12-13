//! Port of SolutionRelationshipAnalyzer.cs: which solution components use
//! which other components. Later stages add the flow, app, agent, MDA, BPF
//! and desktop flow collectors.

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
    for (_, a) in &ctx.agents {
        add(node("Agent", a));
    }
    for f in &ctx.flows {
        add(node("Flow", &f.name));
    }
    for a in &ctx.apps {
        add(node("Canvas App", a));
    }
    for (_, d) in &ctx.app_modules {
        add(node("Model-Driven App", d));
    }
    for b in &ctx.business_process_flows {
        add(node("Business Process Flow", &b.0));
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

        // NormalizeTableNames
        let mut map: HashMap<String, String> = HashMap::new();
        for t in tables {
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
        return (rels, out);
    }
    (rels, all)
}
