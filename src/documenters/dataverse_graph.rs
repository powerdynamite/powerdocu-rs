//! Port of DataverseGraphBuilder.cs: `dataverse.svg` / `dataverse.png`
//! with the lookup and many-to-many relationships between the tables.

use std::collections::HashMap;
use std::path::Path;

use anyhow::Result;

use crate::common::charset::get_safe_name;
use crate::context::Context;
use crate::entities::table::{ColumnEntity, TableEntity};
use crate::graph::Graph;

const COLORS: [&str; 14] = [
    "#d35400", "#008000", "#3455DB", "#9400d3", "#939393", "#b8806b", "#D35400", "#008b8b",
    "#B50000", "#1460aa", "#8b008b", "#696969", "#634806", "#870c25",
];

struct B<'a> {
    g: Graph,
    colors: HashMap<String, &'static str>,
    _p: std::marker::PhantomData<&'a ()>,
}

impl B<'_> {
    fn color(&mut self, col: &str) -> &'static str {
        if let Some(c) = self.colors.get(col) {
            return c;
        }
        let c = COLORS[self.colors.len() % COLORS.len()];
        self.colors.insert(col.to_string(), c);
        c
    }

    fn subgraph(&mut self, name: &str, label: &str, color: Option<&str>) -> usize {
        let c = self.g.subgraph(&get_safe_name(name));
        self.g.cluster_attr(c, "label", label);
        if let Some(col) = color {
            self.g.cluster_attr(c, "color", col);
        }
        c
    }

    fn node(&mut self, cluster: usize, name: &str, label: &str, fill: &str) -> usize {
        let n = self.g.node(Some(cluster), &get_safe_name(name));
        self.g.node_attr(n, "label", &get_safe_name(label));
        self.g.node_attr(n, "fillcolor", fill);
        n
    }

    #[allow(clippy::too_many_arguments)]
    fn relationship(
        &mut self,
        lookup_graph: usize,
        current_graph: usize,
        lookup_table: &TableEntity,
        table: &TableEntity,
        column: Option<&ColumnEntity>,
        edge_label: &str,
    ) {
        let (logical, display) = column
            .map(|c| (c.logical_name(), c.display_name()))
            .unwrap_or_default();
        let color = self.color(&logical);
        let pk = self.node(
            lookup_graph,
            &format!("{}-{}", lookup_table.name(), lookup_table.primary_column()),
            &format!("{} (Key)", lookup_table.primary_column()),
            color,
        );
        let lk = self.node(
            current_graph,
            &format!("{}-{}", table.name(), display),
            &display,
            color,
        );
        let e = self.g.edge(
            lk,
            pk,
            &format!(
                "Lookup {} - {} - {}",
                table.localized_name(),
                display,
                logical
            ),
        );
        self.g.edge_attr(e, "color", color);
        self.g.edge_attr(e, "penwidth", "3");
        self.g.edge_attr(e, "label", edge_label);
    }
}

pub fn build(ctx: &Context, folder: &Path) -> Result<()> {
    let s = ctx.solution.as_ref().unwrap();
    let Some(cust) = s.customizations.as_ref() else {
        return Ok(());
    };
    let mut g = Graph::new(false, &get_safe_name(&s.unique_name));
    for (k, v) in [
        ("compound", "true"),
        ("color", "#000090"),
        ("style", "filled"),
        ("fillcolor", "white"),
        ("label", " "),
        ("rankdir", "LR"),
        ("fontname", "helvetica"),
        ("penwidth", "1"),
    ] {
        g.graph_attr(k, v);
    }
    for (k, v) in [
        ("shape", "rectangle"),
        ("color", "#000090"),
        ("style", "filled"),
        ("fillcolor", "white"),
        ("label", ""),
        ("fontname", "helvetica"),
        ("fontcolor", "#ffffff"),
        ("penwidth", "1"),
    ] {
        g.node_default(k, v);
    }
    g.edge_default("color", "#000090");
    g.edge_default("penwidth", "1");
    let mut b = B {
        g,
        colors: HashMap::new(),
        _p: Default::default(),
    };

    let tables = cust.entities();
    let rels = cust.entity_relationships();
    let m2m: Vec<_> = rels
        .iter()
        .filter(|r| r.relationship_type() == "ManyToMany")
        .collect();
    let m2m_names: std::collections::HashSet<String> = m2m
        .iter()
        .flat_map(|r| [r.first_entity_name(), r.second_entity_name()])
        .collect();

    for te in tables
        .iter()
        .filter(|t| t.contains_non_default_lookup_columns() || m2m_names.contains(&t.name()))
    {
        let label = format!("{} ({})", te.localized_name(), te.name());
        let current = b.subgraph(&format!("cluster_{}", te.name()), &label, Some("#7070E0"));
        for col in te
            .columns()
            .iter()
            .filter(|c| c.is_non_default_lookup_column())
        {
            let logical = col.logical_name();
            match tables.iter().find(|t| t.name().to_lowercase() == logical) {
                Some(lt) => {
                    let lg = b.subgraph(
                        &format!("cluster_{logical}"),
                        &format!("{} ({})", lt.localized_name(), lt.name()),
                        None,
                    );
                    b.relationship(lg, current, lt, te, Some(col), "*|1");
                }
                None => {
                    let Some(rel) = rels
                        .iter()
                        .find(|r| r.referencing_attribute_name().to_lowercase() == logical)
                    else {
                        continue;
                    };
                    let Some(lt) = tables
                        .iter()
                        .find(|t| t.name() == rel.referenced_entity_name())
                    else {
                        continue;
                    };
                    let lg =
                        b.g.subgraph(&get_safe_name(&format!("cluster_{}", lt.name())));
                    b.g.cluster_attr(
                        lg,
                        "label",
                        &format!("{} ({})", lt.localized_name(), lt.name()),
                    );
                    b.relationship(lg, current, lt, te, Some(col), "*|1");
                }
            }
        }
        for r in m2m.iter().filter(|r| r.first_entity_name() == te.name()) {
            let second = r.second_entity_name();
            if let Some(st) = tables.iter().find(|t| t.name() == second) {
                let id_col = te.primary_column_entity();
                let lg =
                    b.g.subgraph(&get_safe_name(&format!("cluster_{}", st.name())));
                b.g.cluster_attr(
                    lg,
                    "label",
                    &format!("{} ({})", st.localized_name(), st.name()),
                );
                b.relationship(lg, current, st, te, id_col, "*|*");
            }
        }
    }
    std::fs::create_dir_all(folder)?;
    b.g.write_files(&folder.join("dataverse"))
}
