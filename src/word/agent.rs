//! Port of AgentWordDocBuilder.

use anyhow::Result;
use base64::Engine;

use crate::common::release::timestamp_with_version;
use crate::documenters::agent::{
    Content, DATA_FLOW_TEXT, NOT_IN_EXPORT, ORCHESTRATION_TEXT, SUGGESTED_PROMPTS_TEXT,
    bindings_keys, by_name, completion_rows, connector_icon_file, connector_type, context_key,
    description_preview, group_variables, input_rows, mime_suffix, ne, node_details, on_off,
    output_rows, pretty_json, response_model_text, s, settings_rows, sorted_agents, sorted_prompts,
    sorted_triggers, tool_filter_label, topic_kind_label, trigger_label, variable_scope,
};
use crate::docx::{
    Docx, E, Table, header_row, para, png_size, row, run, run_with_linebreaks, text, wt,
};
use crate::entities::agent::{AgentToolInfo, BotComponent, TopicActionNode, order_by, step_lookup};

/// A hyperlink in the 0563C1 colour, or text when the address is not absolute.
fn site_link(d: &mut Docx, label: &str, site: &str) -> E {
    if !site.contains("://") {
        return text(label);
    }
    let r = format!(
        "<w:r><w:rPr><w:color w:val=\"0563C1\" w:themeColor=\"hyperlink\"/></w:rPr>{}</w:r>",
        wt(label)
    );
    E::Link(d.hyperlink_run(&r, site))
}

/// A PNG picture at most 600 pixels wide.
fn png_600(d: &mut Docx, path: &std::path::Path) -> bool {
    let Ok(data) = std::fs::read(path) else {
        return false;
    };
    if let Some((w, h)) = png_size(&data) {
        let (w, h) = (w as i64, h as i64);
        let used = w.min(600);
        let id = d.add_image(data, "png");
        let img = d.image(&id, used, if w > 0 { used * h / w } else { h });
        d.push(&para(&run(&img)));
    }
    true
}

fn rows_table(header: &[&str], rows: Vec<Vec<String>>) -> Table {
    let mut t = Table::new();
    t.push(header_row(
        &header.iter().map(|h| text(*h)).collect::<Vec<_>>(),
    ));
    for r in rows {
        t.push(row(&r.into_iter().map(text).collect::<Vec<_>>()));
    }
    t
}

pub fn write(c: &Content) -> Result<()> {
    let mut d = super::new_doc(c.ctx);
    overview(c, &mut d);
    knowledge(c, &mut d);
    tools(c, &mut d);
    entities(c, &mut d);
    variables(c, &mut d);
    d.heading("Channels", "Heading1");
    d.text_para(
        "Channels are not exported with the solution and are not documented automatically.",
    );
    settings(c, &mut d);
    topics_overview(c, &mut d);
    topic_details(c, &mut d);
    d.save(&c.folder.join(&c.filename))?;
    Ok(())
}

fn overview(c: &Content, d: &mut Docx) {
    let agent = c.agent;
    d.heading(&format!("Agent - {}", c.filename), "Heading1");
    let mut t = Table::new();
    t.push(row(&[text("Agent Name"), text(&agent.name)]));
    if let Some(sol) = &c.ctx.solution {
        t.push(row(&[text("Solution"), text(&sol.unique_name)]));
    }
    if let Some(logo) = c.logo_file()
        && let Ok(data) = std::fs::read(c.folder.join(logo))
    {
        let id = d.add_image(data, "png");
        let img = d.image(&id, 64, 64);
        t.push(row(&[text("Agent Logo"), img]));
    }
    t.push(row(&[
        text("Documentation generated at"),
        text(timestamp_with_version()),
    ]));
    d.table(&t);
    d.break_para();

    d.heading("Details", "Heading2");
    d.heading("Description", "Heading3");
    d.push(&para(&run(&run_with_linebreaks(
        &agent.description().unwrap_or_default(),
    ))));
    d.heading("Orchestration", "Heading3");
    d.text_para(&format!("{ORCHESTRATION_TEXT} - {}", agent.orchestration()));
    d.heading("Response model", "Heading3");
    d.text_para(&response_model_text(agent));
    d.heading("Instructions", "Heading3");
    d.push(&para(&run(&run_with_linebreaks(&agent.instructions()))));

    d.heading("Knowledge", "Heading3");
    let knowledge = agent.knowledge();
    let file_knowledge = agent.file_knowledge();
    if !knowledge.is_empty() || !file_knowledge.is_empty() {
        let mut t = Table::new();
        t.push(header_row(&[
            text("Name"),
            text("Source Type"),
            text("Details"),
        ]));
        for ks in &knowledge {
            let details = agent.knowledge_details_summary(ks);
            let cell = match ks.knowledge_source_site().filter(|s| !s.is_empty()) {
                Some(site) => site_link(d, &details, &site),
                None => text(&details),
            };
            t.push(row(&[
                text(&ks.name),
                text(ks.source_kind_display_name()),
                cell,
            ]));
        }
        for fk in &file_knowledge {
            t.push(row(&[
                text(&fk.name),
                text(format!("File{}", mime_suffix(fk))),
                text(s(&fk.file_data_name)),
            ]));
        }
        d.table(&t);
    } else {
        d.text_para("No knowledge sources configured.");
    }

    d.heading("Tools", "Heading3");
    let tools = c.resolved_tool_infos();
    if tools.is_empty() {
        d.text_para("No tools configured.");
    } else {
        for tool in &tools {
            d.text_para(&format!("{} ({})", tool.name, tool.tool_type));
        }
    }

    d.heading("Triggers", "Heading3");
    let triggers = sorted_triggers(agent);
    if triggers.is_empty() {
        d.text_para("No triggers configured.");
    } else {
        for tr in triggers {
            d.text_para(&trigger_label(tr));
        }
    }

    d.heading("Agents", "Heading3");
    let connected = sorted_agents(c.resolved_connected_agent_infos());
    if connected.is_empty() {
        d.text_para("No connected agents configured.");
    } else {
        d.table(&rows_table(
            &["Name", "Connection Type", "Description", "History Type"],
            connected
                .iter()
                .map(|a| {
                    vec![
                        a.name.clone(),
                        a.connection_type.clone(),
                        a.description.clone(),
                        a.history_type.clone(),
                    ]
                })
                .collect(),
        ));
    }

    d.heading("Topics", "Heading3");
    for tp in c.sorted_topics() {
        d.text_para(&tp.name);
    }

    d.heading("Suggested prompts", "Heading3");
    d.text_para(SUGGESTED_PROMPTS_TEXT);
    let prompts = sorted_prompts(agent);
    if !prompts.is_empty() {
        d.table(&rows_table(
            &["Prompt Title", "Prompt"],
            prompts.into_iter().map(|(k, v)| vec![k, v]).collect(),
        ));
    }
    d.break_para();
}

fn knowledge(c: &Content, d: &mut Docx) {
    let agent = c.agent;
    let knowledge = by_name(agent.knowledge());
    let file_knowledge = by_name(agent.file_knowledge());
    if knowledge.is_empty() && file_knowledge.is_empty() {
        return;
    }
    d.heading("Knowledge", "Heading1");
    let mut t = Table::new();
    t.push(header_row(&[
        text("Name"),
        text("Source Type"),
        text("Official Source"),
        text("Details"),
        text("Description"),
    ]));
    for ks in &knowledge {
        let details = agent.knowledge_details_summary(ks);
        let cell = match ks.knowledge_source_site().filter(|s| !s.is_empty()) {
            Some(site) => site_link(d, &details, &site),
            None => text(&details),
        };
        t.push(row(&[
            text(&ks.name),
            text(ks.source_kind_display_name()),
            text(ks.official_source_display_name()),
            cell,
            text(description_preview(&ks.description)),
        ]));
    }
    for fk in &file_knowledge {
        t.push(row(&[
            text(&fk.name),
            text(format!("File{}", mime_suffix(fk))),
            text(""),
            text(s(&fk.file_data_name)),
            text(description_preview(&fk.description)),
        ]));
    }
    d.table(&t);
    d.break_para();
    for k in knowledge.iter().chain(file_knowledge.iter()) {
        knowledge_detail(c, d, k);
    }
}

fn knowledge_detail(c: &Content, d: &mut Docx, k: &BotComponent) {
    d.heading(&k.name, "Heading2");
    let mut t = Table::new();
    t.push(row(&[text("Name"), text(&k.name)]));
    if k.component_type == 16 {
        t.push(row(&[
            text("Source Type"),
            text(k.source_kind_display_name()),
        ]));
        let official = k.official_source_display_name();
        if !official.is_empty() {
            t.push(row(&[text("Official Source"), text(official)]));
        }
        if let Some(site) = k.knowledge_source_site().filter(|s| !s.is_empty()) {
            let cell = site_link(d, &site, &site);
            t.push(row(&[text("URL"), cell]));
        }
    } else if k.component_type == 14 {
        t.push(row(&[
            text("Source Type"),
            text(format!("File{}", mime_suffix(k))),
        ]));
        if ne(&k.file_data_name) {
            t.push(row(&[text("File Name"), text(s(&k.file_data_name))]));
        }
    }
    d.table(&t);
    d.break_para();
    if ne(&k.description) {
        d.heading("Description", "Heading3");
        d.push(&para(&run(&run_with_linebreaks(&s(&k.description)))));
    }
    if k.component_type == 16 && k.source_kind_display_name() == "Dataverse" {
        let mut tables = c.agent.dataverse_tables_for_knowledge(k);
        if tables.is_empty() {
            return;
        }
        order_by(&mut tables, |t| s(&t.name));
        d.heading("Selected Tables", "Heading3");
        d.table(&rows_table(
            &["Table Name", "Logical Name"],
            tables
                .iter()
                .map(|t| vec![s(&t.name), s(&t.entity_logical_name)])
                .collect(),
        ));
        d.break_para();
        for t in &tables {
            let mut syn = c.agent.synonyms_for_entity(t);
            if syn.is_empty() {
                continue;
            }
            order_by(&mut syn, |x| s(&x.column_logical_name));
            d.heading(&format!("Glossary: {}", s(&t.name)), "Heading3");
            d.table(&rows_table(
                &["Column", "Description"],
                syn.iter()
                    .map(|x| vec![s(&x.column_logical_name), s(&x.description)])
                    .collect(),
            ));
            d.break_para();
        }
    }
}

fn tools(c: &Content, d: &mut Docx) {
    d.heading("Tools", "Heading1");
    let tools = c.resolved_tool_infos();
    if tools.is_empty() {
        d.text_para("No tools configured.");
        return;
    }
    d.table(&rows_table(
        &["Name", "Type", "Available to", "Trigger", "Enabled"],
        tools
            .iter()
            .map(|t| {
                vec![
                    t.name.clone(),
                    t.tool_type.clone(),
                    t.available_to.clone(),
                    t.trigger.clone(),
                    on_off(t.enabled).into(),
                ]
            })
            .collect(),
    ));
    d.break_para();
    for tool in &tools {
        tool_detail(c, d, tool);
    }
}

fn json_paragraph(d: &mut Docx, title: &str, json: &Option<String>) {
    if ne(json) {
        d.heading(title, "Heading4");
        d.text_para(&pretty_json(&s(json)));
        d.break_para();
    }
}

fn tool_detail(c: &Content, d: &mut Docx, tool: &AgentToolInfo) {
    d.heading(&format!("Tool: {}", tool.name), "Heading2");
    let mut t = Table::new();
    t.push(row(&[text("Name"), text(&tool.name)]));
    if !tool.description.is_empty() {
        t.push(row(&[text("Description"), text(&tool.description)]));
    }
    t.push(row(&[text("Type"), text(&tool.tool_type)]));
    t.push(row(&[text("Available to"), text(&tool.available_to)]));
    t.push(row(&[text("Trigger"), text(&tool.trigger)]));
    t.push(row(&[text("Enabled"), text(on_off(tool.enabled))]));
    for (label, v) in [
        ("Connection Reference", &tool.connection_reference),
        ("Operation", &tool.operation_id),
        ("Flow ID", &tool.flow_id),
        ("Agent Flow", &tool.agent_flow_name),
        ("Model Parameters", &tool.model_parameters),
        ("Protocol", &tool.operation_details_kind),
        ("Connection Mode", &tool.connection_mode),
    ] {
        if ne(v) {
            t.push(row(&[text(label), text(s(v))]));
        }
    }
    if ne(&tool.tool_filter_kind) {
        t.push(row(&[
            text("Tool Filter"),
            text(tool_filter_label(&s(&tool.tool_filter_kind))),
        ]));
    }
    d.table(&t);
    d.break_para();

    if !tool.allowed_tools.is_empty() {
        d.heading("Allowed Tools", "Heading3");
        let mut allowed = tool.allowed_tools.clone();
        allowed.sort_by(|a, b| crate::entities::table::culture_cmp(a, b));
        d.table(&rows_table(
            &["#", "Tool Name"],
            allowed
                .into_iter()
                .enumerate()
                .map(|(i, x)| vec![(i + 1).to_string(), x])
                .collect(),
        ));
        d.break_para();
    }

    if let Some(con) = &tool.connector {
        d.heading("Connector", "Heading3");
        if let Some(b64) = con.icon_blob_base64.as_deref().filter(|b| !b.is_empty())
            && let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(b64.trim())
        {
            let _ = std::fs::write(c.folder.join(connector_icon_file(&con.name)), &bytes);
            if png_size(&bytes).is_some() {
                let id = d.add_image(bytes, "png");
                let img = d.image(&id, 32, 32);
                d.push(&para(&run(&img)));
            }
        }
        let mut t = Table::new();
        t.push(row(&[text("Display Name"), text(s(&con.display_name))]));
        if ne(&con.description) {
            t.push(row(&[text("Description"), text(s(&con.description))]));
        }
        t.push(row(&[
            text("Connector Type"),
            text(connector_type(con.connector_type)),
        ]));
        if ne(&con.icon_brand_color) {
            t.push(row(&[text("Brand Color"), text(s(&con.icon_brand_color))]));
        }
        d.table(&t);
        d.break_para();
        json_paragraph(d, "OpenAPI Definition", &con.open_api_definition_json);
        json_paragraph(d, "Connection Parameters", &con.connection_parameters_json);
        json_paragraph(
            d,
            "Policy Template Instances",
            &con.policy_template_instances_json,
        );
    }

    if !tool.inputs.is_empty() {
        d.heading("Inputs", "Heading3");
        d.table(&rows_table(
            &["Input name", "Fill using", "Type", "Description"],
            input_rows(tool),
        ));
        d.break_para();
    }
    if !tool.outputs.is_empty() {
        d.heading("Outputs", "Heading3");
        d.table(&rows_table(
            &["Output name", "Type", "Description"],
            output_rows(tool),
        ));
        d.break_para();
    }
    if ne(&tool.response_activity) || ne(&tool.output_mode) {
        d.heading("Completion", "Heading3");
        let mut t = Table::new();
        for r in completion_rows(tool) {
            t.push(row(&r.into_iter().map(text).collect::<Vec<_>>()));
        }
        d.table(&t);
        if ne(&tool.response_activity) {
            d.heading("Message to display:", "Heading4");
            d.text_para(&s(&tool.response_activity));
        }
        d.break_para();
    }
    if ne(&tool.prompt_text) {
        d.heading("Prompt", "Heading3");
        d.text_para(&s(&tool.prompt_text));
        d.break_para();
    }
}

fn entities(c: &Content, d: &mut Docx) {
    let entities = c.agent.entities();
    if entities.is_empty() {
        return;
    }
    d.heading("Entities", "Heading1");
    for e in by_name(entities) {
        d.heading(&format!("Entity: {}", e.name), "Heading2");
        let kind = e.topic_kind();
        let mut t = Table::new();
        t.push(row(&[text("Name"), text(&e.name)]));
        t.push(row(&[text("Kind"), text(&kind)]));
        if ne(&e.description) {
            t.push(row(&[text("Description"), text(s(&e.description))]));
        }
        if kind == "RegexEntity"
            && let Some(p) = e.entity_pattern().filter(|p| !p.is_empty())
        {
            t.push(row(&[text("Pattern"), text(p)]));
        }
        d.table(&t);
        d.break_para();
        if kind == "ClosedListEntity" {
            let items = e.entity_items();
            if !items.is_empty() {
                d.heading("Items", "Heading3");
                d.table(&rows_table(
                    &["Display Name", "ID"],
                    items.into_iter().map(|(id, dn)| vec![dn, id]).collect(),
                ));
                d.break_para();
            }
        }
    }
}

fn variables(c: &Content, d: &mut Docx) {
    let variables = c.agent.variables();
    if variables.is_empty() {
        return;
    }
    d.heading("Variables", "Heading1");
    d.table(&rows_table(
        &[
            "Name",
            "Scope",
            "Data Type",
            "AI Visibility",
            "External Init",
            "Description",
        ],
        by_name(variables.clone())
            .into_iter()
            .map(|v| {
                let (scope, ai, dt, ext) = v.variable_details();
                vec![
                    v.name.clone(),
                    scope,
                    dt,
                    ai,
                    if ext { "Yes" } else { "No" }.into(),
                    s(&v.description),
                ]
            })
            .collect(),
    ));
    d.break_para();
    let usage = c.sorted_usage();
    if !usage.is_empty() {
        d.heading("Global Variable Usage", "Heading2");
        d.text_para("Cross-reference showing which topics read or write each global variable.");
        for (name, visible, entries) in usage {
            let header = if visible {
                format!("{name} (Orchestrator-visible)")
            } else {
                name
            };
            d.heading(&header, "Heading3");
            d.table(&rows_table(
                &["Topic", "Access", "Context"],
                entries
                    .iter()
                    .map(|e| {
                        vec![
                            e.topic_name.clone(),
                            e.access.as_str().to_string(),
                            e.context.clone(),
                        ]
                    })
                    .collect(),
            ));
            d.break_para();
        }
    }
}

fn settings(c: &Content, d: &mut Docx) {
    let agent = c.agent;
    let kv = |rows: Vec<(&str, String)>| -> Table {
        rows_table(
            &["Setting", "Value"],
            rows.into_iter()
                .map(|(k, v)| vec![k.to_string(), v])
                .collect(),
        )
    };
    d.heading("Settings", "Heading1");
    d.heading("Generative AI", "Heading2");
    d.table(&kv(settings_rows(agent)));
    d.break_para();
    d.heading("Security", "Heading2");
    d.table(&kv(vec![
        (
            "Authentication Mode",
            agent.authentication_mode_display_name(),
        ),
        (
            "Authentication Trigger",
            agent.authentication_trigger_display_name(),
        ),
    ]));
    d.break_para();
    for h in [
        "Connection settings",
        "Authoring canvas",
        "Entities",
        "Skills",
        "Voice",
    ] {
        d.heading(h, "Heading2");
        d.text_para(NOT_IN_EXPORT);
    }
    d.heading("Languages", "Heading2");
    d.table(&kv(vec![(
        "Primary Language",
        agent.language_display_name(),
    )]));
    d.break_para();
    d.heading("Language understanding", "Heading2");
    d.table(&kv(vec![("Recognizer", agent.recognizer_display_name())]));
    d.break_para();
    d.heading("Component collections", "Heading2");
    d.text_para(NOT_IN_EXPORT);
    d.heading("Advanced", "Heading2");
    d.table(&kv(vec![
        ("Template", agent.template.clone().unwrap_or_default()),
        ("Runtime Provider", agent.runtime_provider.to_string()),
    ]));
    d.break_para();
}

fn topics_overview(c: &Content, d: &mut Docx) {
    d.heading("Topics", "Heading1");
    let png = c.folder.join("topic-dataflow.png");
    if png.exists() {
        d.heading("Topic Data Flow", "Heading2");
        d.text_para(DATA_FLOW_TEXT);
        png_600(d, &png);
        d.break_para();
        d.break_para();
        let calls = c.topic_data_flow_info();
        if !calls.is_empty() {
            d.table(&rows_table(
                &["Source Topic", "Target Topic", "Call Type", "Data Passed"],
                calls
                    .iter()
                    .map(|call| {
                        vec![
                            call.source_topic_name.clone(),
                            call.target_topic_name.clone(),
                            call.call_kind.clone(),
                            bindings_keys(call, ", "),
                        ]
                    })
                    .collect(),
            ));
            d.break_para();
        }
    }
    d.heading("Topic List", "Heading2");
    d.table(&rows_table(
        &["Name", "Type", "Trigger", "Kind"],
        c.sorted_topics()
            .iter()
            .map(|tp| {
                vec![
                    tp.name.clone(),
                    tp.component_type_display_name(),
                    tp.trigger_type_for_topic(),
                    topic_kind_label(tp),
                ]
            })
            .collect(),
    ));
    d.break_para();
}

fn topic_details(c: &Content, d: &mut Docx) {
    for topic in c.sorted_topics() {
        d.heading(&format!("Topic: {}", topic.name), "Heading2");
        let mut t = Table::new();
        t.push(row(&[text("Name"), text(&topic.name)]));
        t.push(row(&[
            text("Type"),
            text(topic.component_type_display_name()),
        ]));
        t.push(row(&[text("Topic Kind"), text(topic.topic_kind())]));
        if ne(&topic.description) {
            t.push(row(&[text("Description"), text(s(&topic.description))]));
        }
        if let Some(m) = topic.model_description().filter(|m| !m.is_empty()) {
            t.push(row(&[text("Model Description"), text(m)]));
        }
        if let Some(sb) = topic.start_behavior().filter(|m| !m.is_empty()) {
            t.push(row(&[text("Start Behavior"), text(sb)]));
        }
        d.table(&t);
        d.break_para();

        d.heading("Trigger", "Heading3");
        let mut t = Table::new();
        t.push(row(&[
            text("Trigger Type"),
            text(topic.trigger_type_for_topic()),
        ]));
        if let Some(k) = topic.topic_trigger_kind_raw().filter(|k| !k.is_empty()) {
            t.push(row(&[text("Trigger Kind"), text(k)]));
        }
        d.table(&t);
        d.break_para();

        let queries = topic.trigger_queries();
        if !queries.is_empty() {
            d.heading("Trigger Phrases", "Heading4");
            d.table(&rows_table(
                &["Query"],
                queries.into_iter().map(|q| vec![q]).collect(),
            ));
            d.break_para();
        }
        for (title, props) in [
            ("Input Parameters", topic.input_type_properties()),
            ("Output Parameters", topic.output_type_properties()),
        ] {
            if !props.is_empty() {
                d.heading(title, "Heading4");
                d.table(&rows_table(
                    &["Name", "Type"],
                    props.into_iter().map(|p| vec![p.name, p.kind]).collect(),
                ));
                d.break_para();
            }
        }
        if topic.topic_kind() == "KnowledgeSourceConfiguration" {
            let (kind, skill) = topic.knowledge_source_details();
            d.heading("Knowledge Source", "Heading3");
            let mut t = Table::new();
            if ne(&kind) {
                t.push(row(&[text("Source Kind"), text(s(&kind))]));
            }
            if ne(&skill) {
                t.push(row(&[text("Skill Configuration"), text(s(&skill))]));
            }
            d.table(&t);
            d.break_para();
        }
        let vars = topic.topic_variables();
        let step_map = topic.topic_action_step_map();
        if !vars.is_empty() {
            d.heading("Variables", "Heading3");
            d.table(&rows_table(
                &["Variable", "Scope", "Usage"],
                group_variables(vars)
                    .into_iter()
                    .map(|(name, contexts)| {
                        let usage = contexts
                            .iter()
                            .map(|ctx| {
                                match context_key(ctx).and_then(|k| step_lookup(&step_map, k)) {
                                    Some(step) => format!("{ctx} (Step {step})"),
                                    None => ctx.clone(),
                                }
                            })
                            .collect::<Vec<_>>()
                            .join(", ");
                        let scope = variable_scope(&name).to_string();
                        vec![name, scope, usage]
                    })
                    .collect(),
            ));
            d.break_para();
        }
        let nodes = topic.topic_action_nodes();
        if !nodes.is_empty() {
            d.heading("Actions", "Heading3");
            let mut t = Table::new();
            t.push(header_row(&[text("Step"), text("Action"), text("Details")]));
            action_rows(&mut t, &nodes, 0, "", 0);
            d.table(&t);
            d.break_para();
        }
        let png = c
            .folder
            .join("Topics")
            .join(format!("{}-detailed.png", topic.topic_file_name()));
        if png.exists() {
            d.heading("Topic Flow", "Heading3");
            png_600(d, &png);
            d.break_para();
        }
    }
}

/// BuildWordActionRows
fn action_rows(
    t: &mut Table,
    nodes: &[TopicActionNode],
    depth: usize,
    prefix: &str,
    start: usize,
) -> usize {
    let mut index = start;
    let indent = " ".repeat(depth * 2);
    for node in nodes {
        if node.kind == "Branch" {
            t.push(row(&[
                text(""),
                text(format!(
                    "{indent}\u{2192} {}",
                    node.branch_label.clone().unwrap_or_default()
                )),
                text(""),
            ]));
            index = action_rows(t, &node.children, depth + 1, prefix, index);
        } else {
            index += 1;
            let step = if prefix.is_empty() {
                index.to_string()
            } else {
                format!("{prefix}.{index}")
            };
            let label = if node.display_name.is_empty() || node.display_name == node.kind {
                node.kind.clone()
            } else {
                format!("{}: {}", node.kind, node.display_name)
            };
            t.push(row(&[
                text(&step),
                text(format!("{indent}{label}")),
                text(node_details(node, "; ")),
            ]));
            if !node.children.is_empty() {
                action_rows(t, &node.children, depth + 1, &step, 0);
            }
        }
    }
    index
}
