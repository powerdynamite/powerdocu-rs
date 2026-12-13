//! Port of PowerDocu.AgentDocumenter: AgentDocumentationGenerator,
//! AgentDocumentationContent, AgentMarkdownBuilder and AgentHtmlBuilder.
//! The topic diagrams are in `agent_graph.rs`.

use std::path::{Path, PathBuf};

use anyhow::Result;
use base64::Engine;

use super::agent_graph;
use super::flow::{TABLE_END, heading, hlink, table_row, table_row_raw, table_start};
use crate::common::charset::{get_safe_name, sanitize_anchor_id};
use crate::common::crossdoc::{self, Fmt};
use crate::common::release::timestamp_with_version;
use crate::context::Context;
use crate::doc::html::{DEFAULT_CSS, encode, wrap_page};
use crate::doc::{self, Doc, Inline, c, img, link, t};
use crate::entities::agent::{
    Access, Agent, AgentToolInfo, BotComponent, ConnectedAgentInfo, TopicActionNode, TopicCallInfo,
    VariableUsageEntry, order_by, step_lookup,
};
use crate::entities::expression::json_prettify;
use crate::entities::table::culture_cmp;

pub(crate) const NOT_IN_EXPORT: &str = "This setting is not available in the solution export.";
pub(crate) const ORCHESTRATION_TEXT: &str =
    "Use generative AI to determine how best to respond to users and events.";
pub(crate) const SUGGESTED_PROMPTS_TEXT: &str =
    "Suggest ways of starting conversations for Teams and Microsoft 365 channels.";
pub(crate) const DATA_FLOW_TEXT: &str = "Visualization of how topics call each other via BeginDialog/ReplaceDialog, with data passed between them.";

pub fn agent_folder(base: &Path, name: &str) -> PathBuf {
    let safe = get_safe_name(&format!("\\AgentDoc {name}\\"));
    base.join(safe.trim_matches('\\'))
}

/// AgentDocumentationGenerator.GenerateOutput for one agent.
pub fn write(ctx: &Context, agent: &Agent, base: &Path, full: bool) -> Result<()> {
    let folder = agent_folder(base, &agent.name);
    let topics_folder = folder.join("Topics");
    std::fs::create_dir_all(&topics_folder)?;
    for topic in agent.topics() {
        agent_graph::build_detailed_graph(ctx, agent, topic, &topics_folder)?;
    }
    if !full {
        return Ok(());
    }
    let content = Content::new(ctx, agent, folder);
    agent_graph::build_topic_data_flow_graph(
        agent,
        &content.topic_data_flow_info(),
        &content.folder,
    )?;
    if ctx.config.word() {
        crate::word::agent::write(&content)?;
    }
    if ctx.config.markdown() {
        write_markdown(&content)?;
    }
    if ctx.config.html() {
        write_html(&content)?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------
// AgentDocumentationContent
// ---------------------------------------------------------------------------

pub struct Content<'a> {
    pub ctx: &'a Context,
    pub agent: &'a Agent,
    pub folder: PathBuf,
    pub filename: String,
}

pub(crate) fn ne(s: &Option<String>) -> bool {
    s.as_deref().is_some_and(|s| !s.is_empty())
}
pub(crate) fn s(o: &Option<String>) -> String {
    o.clone().unwrap_or_default()
}

impl<'a> Content<'a> {
    pub fn new(ctx: &'a Context, agent: &'a Agent, folder: PathBuf) -> Self {
        Content {
            ctx,
            agent,
            folder,
            filename: get_safe_name(&agent.name),
        }
    }

    /// GetResolvedToolInfos
    pub fn resolved_tool_infos(&self) -> Vec<AgentToolInfo> {
        let mut tools = self.agent.all_tool_infos();
        for tool in &mut tools {
            if ne(&tool.flow_id) && !ne(&tool.agent_flow_name) {
                tool.agent_flow_name = self
                    .ctx
                    .flow_name_by_id(tool.flow_id.as_deref().unwrap_or(""));
            }
        }
        tools
    }

    /// GetResolvedConnectedAgentInfos
    pub fn resolved_connected_agent_infos(&self) -> Vec<ConnectedAgentInfo> {
        let mut result = self.agent.all_connected_agent_infos();
        for info in &mut result {
            if !info.bot_schema_name.is_empty() {
                let resolved = self.ctx.agent_name_by_schema_name(&info.bot_schema_name);
                if resolved != info.bot_schema_name {
                    info.name = resolved;
                }
            }
        }
        let me = &self.agent.schema_name;
        if !result.is_empty() {
            let connected: Vec<String> = result
                .iter()
                .filter(|r| !r.bot_schema_name.is_empty())
                .map(|r| r.bot_schema_name.to_lowercase())
                .collect();
            for other in &self.ctx.agents {
                if other.schema_name.eq_ignore_ascii_case(me)
                    || connected.contains(&other.schema_name.to_lowercase())
                {
                    continue;
                }
                result.push(ConnectedAgentInfo {
                    name: other.name.clone(),
                    bot_schema_name: other.schema_name.clone(),
                    description: other.description().unwrap_or_default(),
                    history_type: String::new(),
                    connection_type: "Connected Agent".into(),
                });
            }
        } else {
            for other in &self.ctx.agents {
                if other.schema_name.eq_ignore_ascii_case(me) {
                    continue;
                }
                let is_parent = other.all_connected_agent_infos().iter().any(|c| {
                    !c.bot_schema_name.is_empty() && c.bot_schema_name.eq_ignore_ascii_case(me)
                });
                if is_parent {
                    result.push(ConnectedAgentInfo {
                        name: other.name.clone(),
                        bot_schema_name: other.schema_name.clone(),
                        description: other.description().unwrap_or_default(),
                        history_type: String::new(),
                        connection_type: "Parent Agent".into(),
                    });
                }
            }
        }
        result
    }

    /// GetTopicDataFlowInfo
    pub fn topic_data_flow_info(&self) -> Vec<TopicCallInfo> {
        let topics = self.agent.topics();
        let mut all = Vec::new();
        for topic in &topics {
            for mut call in topic.topic_calls() {
                call.source_topic_name = topic.name.clone();
                // Dictionary: a repeated schema name keeps the last name.
                if let Some(t) = topics.iter().rev().find(|t| {
                    t.schema_name
                        .eq_ignore_ascii_case(&call.target_topic_schema_name)
                }) {
                    call.target_topic_name = t.name.clone();
                }
                all.push(call);
            }
        }
        all
    }

    /// GetGlobalVariableUsageMap (keys compared case-insensitively, in
    /// order of first use).
    pub fn global_variable_usage_map(&self) -> Vec<(String, Vec<VariableUsageEntry>)> {
        let mut map: Vec<(String, Vec<VariableUsageEntry>)> = Vec::new();
        for topic in self.agent.topics() {
            for r in topic.variable_references() {
                if !r.variable_name.to_lowercase().starts_with("global.") {
                    continue;
                }
                let e = VariableUsageEntry {
                    topic_name: topic.name.clone(),
                    access: r.access,
                    context: r.context.clone(),
                };
                match map
                    .iter_mut()
                    .find(|(k, _)| k.eq_ignore_ascii_case(&r.variable_name))
                {
                    Some((_, v)) => v.push(e),
                    None => map.push((r.variable_name.clone(), vec![e])),
                }
            }
        }
        map
    }

    pub(crate) fn sorted_topics(&self) -> Vec<&'a BotComponent> {
        let mut v = self.agent.topics();
        order_by(&mut v, |t| t.name.clone());
        v
    }

    pub(crate) fn logo_file(&self) -> Option<String> {
        let b64 = self
            .agent
            .icon_base64
            .as_deref()
            .filter(|s| !s.is_empty())?;
        let name = format!("agentlogo-{}.png", self.filename.replace(' ', "-"));
        let path = self.folder.join(&name);
        if !path.exists() {
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(b64.trim())
                .ok()?;
            let image = image::load_from_memory(&bytes).ok()?;
            image
                .save_with_format(&path, image::ImageFormat::Png)
                .ok()?;
        }
        Some(name)
    }

    /// Global variables sorted with orchestrator-visible ones first.
    pub(crate) fn sorted_usage(&self) -> Vec<(String, bool, Vec<VariableUsageEntry>)> {
        let vars = self.agent.variables();
        let visible = |k: &str| -> bool {
            vars.iter()
                .rev()
                .find(|v| format!("Global.{}", v.name).eq_ignore_ascii_case(k))
                .map(|v| {
                    let ai = v.variable_details().1.to_lowercase();
                    ai.contains("useinaicontext") || ai.contains("public")
                })
                .unwrap_or(false)
        };
        let mut out: Vec<(String, bool, Vec<VariableUsageEntry>)> = self
            .global_variable_usage_map()
            .into_iter()
            .map(|(k, mut v)| {
                v.sort_by(|a, b| {
                    access_rank(a.access)
                        .cmp(&access_rank(b.access))
                        .then_with(|| culture_cmp(&a.topic_name, &b.topic_name))
                });
                (k.clone(), visible(&k), v)
            })
            .collect();
        out.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| culture_cmp(&a.0, &b.0)));
        out
    }
}

pub(crate) fn access_rank(a: Access) -> u8 {
    match a {
        Access::Read => 0,
        Access::Write => 1,
    }
}

pub(crate) fn description_preview(d: &Option<String>) -> String {
    match d {
        Some(d) if d.encode_utf16().count() > 100 => {
            let u: Vec<u16> = d.encode_utf16().take(100).collect();
            format!("{}...", String::from_utf16_lossy(&u))
        }
        Some(d) => d.clone(),
        None => String::new(),
    }
}

pub(crate) fn mime_suffix(k: &BotComponent) -> String {
    match &k.file_data_mime_type {
        Some(m) if !m.is_empty() => format!(" ({m})"),
        _ => String::new(),
    }
}

pub(crate) fn tool_filter_label(kind: &str) -> &str {
    match kind {
        "UseSpecificTools" => "Specific Tools",
        "UseAllTools" => "All Tools",
        other => other,
    }
}

pub(crate) fn connector_type(n: i32) -> String {
    if n == 1 {
        "Custom".into()
    } else {
        n.to_string()
    }
}

pub(crate) fn variable_scope(name: &str) -> &'static str {
    if name.starts_with("Global.") {
        "Global"
    } else if name.starts_with("System.") {
        "System"
    } else {
        "Topic"
    }
}

/// The text between the last '(' and the last ')' of a usage context.
pub(crate) fn context_key(context: &str) -> Option<&str> {
    let open = context.rfind('(')?;
    let close = context.rfind(')')?;
    (close > open).then(|| &context[open + 1..close])
}

/// GroupBy(v => v.Variable), in order of first occurrence.
pub(crate) fn group_variables(vars: Vec<(String, String)>) -> Vec<(String, Vec<String>)> {
    let mut out: Vec<(String, Vec<String>)> = Vec::new();
    for (v, ctx) in vars {
        match out.iter_mut().find(|(k, _)| *k == v) {
            Some((_, l)) => l.push(ctx),
            None => out.push((v, vec![ctx])),
        }
    }
    out
}

pub(crate) fn topic_kind_label(t: &BotComponent) -> String {
    let k = t.topic_kind();
    if k == "KnowledgeSourceConfiguration" {
        "Knowledge".into()
    } else {
        k
    }
}

pub(crate) fn trigger_label(trigger: &BotComponent) -> String {
    let (_, _, connection) = trigger.trigger_details();
    if connection.is_empty() {
        trigger.name.clone()
    } else {
        format!("{} ({connection})", trigger.name)
    }
}

pub(crate) fn sorted_triggers(agent: &Agent) -> Vec<&BotComponent> {
    let mut v = agent.triggers();
    order_by(&mut v, |t| t.name.clone());
    v
}

pub(crate) fn sorted_agents(mut v: Vec<ConnectedAgentInfo>) -> Vec<ConnectedAgentInfo> {
    order_by(&mut v, |a| a.name.clone());
    v
}

pub(crate) fn sorted_prompts(agent: &Agent) -> Vec<(String, String)> {
    let mut v = agent.suggested_prompts();
    order_by(&mut v, |p| p.0.clone());
    v
}

pub(crate) fn by_name(mut v: Vec<&BotComponent>) -> Vec<&BotComponent> {
    order_by(&mut v, |k| k.name.clone());
    v
}

pub(crate) fn response_model_text(agent: &Agent) -> String {
    let mut text = agent.response_model_display_name();
    let hint = agent.model_name_hint();
    if !hint.is_empty() {
        text.push_str(&format!(" (Model: {hint})"));
    }
    text
}

pub(crate) fn settings_rows(agent: &Agent) -> Vec<(&'static str, String)> {
    let yn = |b: bool| if b { "Yes" } else { "No" }.to_string();
    let en = |b: bool| if b { "Enabled" } else { "Disabled" }.to_string();
    let mut rows = vec![
        ("Generative Actions", en(agent.generative_actions_enabled())),
        (
            "Use Model Knowledge",
            yn(agent.ai_setting_bool("useModelKnowledge")),
        ),
        (
            "File Analysis",
            en(agent.ai_setting_bool("isFileAnalysisEnabled")),
        ),
        (
            "Semantic Search",
            en(agent.ai_setting_bool("isSemanticSearchEnabled")),
        ),
        (
            "Content Moderation",
            agent
                .content_moderation()
                .unwrap_or_else(|| "Unknown".into()),
        ),
        (
            "Opt-in to Latest Models",
            yn(agent.ai_setting_bool("optInUseLatestModels")),
        ),
        ("Response Model", agent.response_model_display_name()),
    ];
    let hint = agent.model_name_hint();
    if !hint.is_empty() {
        rows.push(("Model Name Hint", hint));
    }
    rows
}

/// JToken.Parse(json).ToString(Indented), or the text as it is.
pub(crate) fn pretty_json(json: &str) -> String {
    json_prettify(json)
}

pub(crate) fn connector_icon_file(name: &Option<String>) -> String {
    format!(
        "connector-{}.png",
        name.as_deref().unwrap_or("icon").replace(' ', "-")
    )
}

// ---------------------------------------------------------------------------
// Markdown
// ---------------------------------------------------------------------------

struct MdNames {
    main: String,
    knowledge: String,
    tools: String,
    agents: String,
    topics: String,
    channels: String,
    settings: String,
    entities: String,
    variables: String,
}

impl MdNames {
    fn new(filename: &str) -> Self {
        let f = |p: &str| format!("{p} {filename}.md").replace(' ', "-");
        MdNames {
            main: f("index"),
            knowledge: f("knowledge"),
            tools: f("tools"),
            agents: f("agents"),
            topics: f("topics"),
            channels: f("channels"),
            settings: f("settings"),
            entities: f("entities"),
            variables: f("variables"),
        }
    }
}

fn md_topic_link(topic: &BotComponent, filename: &str) -> String {
    format!(
        "Topics/{}",
        format!("topic {} {filename}.md", topic.topic_file_name()).replace(' ', "-")
    )
}

fn md_knowledge_link(name: &str, filename: &str) -> String {
    format!(
        "Knowledge/{}",
        format!("knowledge {} {filename}.md", get_safe_name(name)).replace(' ', "-")
    )
}

fn md_paragraphs(doc: &mut Doc, text: &str) {
    if text.is_empty() {
        doc.p("");
        return;
    }
    for line in text.replace("\r\n", "\n").split('\n') {
        doc.p(line);
    }
}

fn md_agent_link(name: &str) -> String {
    let safe = get_safe_name(name);
    format!(
        "../{}/{}",
        format!("AgentDoc {safe}").replace(' ', "%20"),
        format!("index {safe}.md").replace(' ', "-")
    )
}

pub fn write_markdown(c: &Content) -> Result<()> {
    let n = MdNames::new(&c.filename);
    let f = &c.filename;
    let agent = c.agent;

    // metadata table shared by all documents
    let mut meta_rows: Vec<Vec<doc::Cell>> = vec![vec![c_("Agent Name"), c_(&agent.name)]];
    if let Some(logo) = c.logo_file() {
        meta_rows.push(vec![c_("Agent Logo"), vec![img("Agent Logo", logo)]]);
    }
    meta_rows.push(vec![
        c_("Documentation generated at"),
        c_(&timestamp_with_version()),
    ]);

    let header = |doc: &mut Doc, top: bool| {
        doc.h(1, format!("Agent - {f}"));
        doc.table_cells(&["Property", "Value"], meta_rows.clone());
        let mut items: Vec<Vec<Inline>> = Vec::new();
        if let Some(sol) = &c.ctx.solution {
            let sp = if top { "../" } else { "../../" };
            if c.ctx.config.documentSolution {
                items.push(vec![link(
                    "Solution",
                    format!("{sp}{}", crossdoc::solution_doc(&sol.unique_name, Fmt::Md)),
                )]);
            } else {
                items.push(vec![t(sol.unique_name.clone())]);
            }
        }
        let p = if top { "" } else { "../" };
        for (label, file) in [
            ("Overview", &n.main),
            ("Knowledge", &n.knowledge),
            ("Tools", &n.tools),
            ("Entities", &n.entities),
            ("Variables", &n.variables),
            ("Agents", &n.agents),
            ("Topics", &n.topics),
            ("Channels", &n.channels),
            ("Settings", &n.settings),
        ] {
            items.push(vec![link(label, format!("{p}{file}"))]);
        }
        doc.bullets(items);
    };
    let new_doc = |top: bool| {
        let mut d = Doc::new("");
        header(&mut d, top);
        d
    };

    let knowledge = agent.knowledge();
    let file_knowledge = agent.file_knowledge();
    let tools = c.resolved_tool_infos();
    let connected = sorted_agents(c.resolved_connected_agent_infos());

    // ----- overview
    let mut main = new_doc(true);
    main.h(2, "Details");
    main.h(3, "Description");
    md_paragraphs(&mut main, &agent.description().unwrap_or_default());
    main.h(3, "Orchestration");
    main.p(format!("{ORCHESTRATION_TEXT} - {}", agent.orchestration()));
    main.h(3, "Response model");
    main.p(response_model_text(agent));
    main.h(3, "Instructions");
    md_paragraphs(&mut main, &agent.instructions());
    main.h(3, "Knowledge");
    if !knowledge.is_empty() || !file_knowledge.is_empty() {
        let mut rows = Vec::new();
        for ks in &knowledge {
            let details = agent.knowledge_details_summary(ks);
            let site = ks.knowledge_source_site().filter(|s| !s.is_empty());
            rows.push(vec![
                vec![link(ks.name.clone(), md_knowledge_link(&ks.name, f))],
                c_(&ks.source_kind_display_name()),
                match site {
                    Some(site) => vec![link(details, site)],
                    None => c_(&details),
                },
            ]);
        }
        for fk in &file_knowledge {
            rows.push(vec![
                vec![link(fk.name.clone(), md_knowledge_link(&fk.name, f))],
                c_(&format!("File{}", mime_suffix(fk))),
                c_(&s(&fk.file_data_name)),
            ]);
        }
        main.table_cells(&["Name", "Source Type", "Details"], rows);
    } else {
        main.p("No knowledge sources configured.");
    }
    main.h(3, "Tools");
    if tools.is_empty() {
        main.p("No tools configured.");
    } else {
        main.bullets(
            tools
                .iter()
                .map(|tool| {
                    let anchor = tool.name.to_lowercase().replace(' ', "-");
                    vec![link(
                        format!("{} ({})", tool.name, tool.tool_type),
                        format!("{}#{anchor}", n.tools),
                    )]
                })
                .collect(),
        );
    }
    main.h(3, "Triggers");
    let triggers = sorted_triggers(agent);
    if triggers.is_empty() {
        main.p("No triggers configured.");
    } else {
        main.bullets(
            triggers
                .iter()
                .map(|tr| vec![t(trigger_label(tr))])
                .collect(),
        );
    }
    main.h(3, "Agents");
    if connected.is_empty() {
        main.p("No connected agents configured.");
    } else {
        main.bullets(
            connected
                .iter()
                .map(|a| {
                    vec![
                        link(a.name.clone(), md_agent_link(&a.name)),
                        t(format!(" ({})", a.connection_type)),
                    ]
                })
                .collect(),
        );
    }
    main.h(3, "Topics");
    let topics = c.sorted_topics();
    main.bullets(
        topics
            .iter()
            .map(|tp| vec![link(tp.name.clone(), md_topic_link(tp, f))])
            .collect(),
    );
    main.h(3, "Suggested prompts");
    main.p(SUGGESTED_PROMPTS_TEXT);
    let prompts = sorted_prompts(agent);
    if prompts.is_empty() {
        main.p("No suggested prompts configured.");
    } else {
        main.table(
            &["Prompt Title", "Prompt"],
            prompts.into_iter().map(|(k, v)| vec![k, v]).collect(),
        );
    }

    // ----- knowledge
    let mut kdoc = new_doc(true);
    kdoc.h(2, "Knowledge");
    kdoc.p("Knowledge sources for this agent.");
    if !knowledge.is_empty() || !file_knowledge.is_empty() {
        let mut rows = Vec::new();
        for ks in &knowledge {
            let details = agent.knowledge_details_summary(ks);
            let site = ks.knowledge_source_site().filter(|s| !s.is_empty());
            rows.push(vec![
                vec![link(ks.name.clone(), md_knowledge_link(&ks.name, f))],
                c_(&ks.source_kind_display_name()),
                c_(&ks.official_source_display_name()),
                match site {
                    Some(site) => vec![link(details, site)],
                    None => c_(&details),
                },
                c_(&description_preview(&ks.description)),
            ]);
        }
        for fk in &file_knowledge {
            rows.push(vec![
                vec![link(fk.name.clone(), md_knowledge_link(&fk.name, f))],
                c_(&format!("File{}", mime_suffix(fk))),
                c_(""),
                c_(&s(&fk.file_data_name)),
                c_(&description_preview(&fk.description)),
            ]);
        }
        kdoc.table_cells(
            &[
                "Name",
                "Source Type",
                "Official Source",
                "Details",
                "Description",
            ],
            rows,
        );
    } else {
        kdoc.p("No knowledge sources configured.");
    }

    // knowledge detail documents (keyed by safe name; the last one wins)
    let mut kdetails: Vec<(String, Doc)> = Vec::new();
    for k in by_name(
        knowledge
            .iter()
            .chain(file_knowledge.iter())
            .copied()
            .collect(),
    ) {
        let key = get_safe_name(&k.name);
        if !kdetails.iter().any(|(x, _)| *x == key) {
            kdetails.push((key, new_doc(false)));
        }
    }
    for k in by_name(knowledge.clone())
        .into_iter()
        .chain(by_name(file_knowledge.clone()))
    {
        let key = get_safe_name(&k.name);
        if let Some((_, d)) = kdetails.iter_mut().find(|(x, _)| *x == key) {
            md_knowledge_detail(c, d, k);
        }
    }

    // ----- tools
    let mut tdoc = new_doc(true);
    md_tools(c, &mut tdoc, &tools)?;

    // ----- agents
    let mut adoc = new_doc(true);
    adoc.h(2, "Agents");
    if connected.is_empty() {
        adoc.p("No connected agents configured.");
    } else {
        adoc.table_cells(
            &["Name", "Connection Type", "Description", "History Type"],
            connected
                .iter()
                .map(|a| {
                    vec![
                        vec![link(a.name.clone(), md_agent_link(&a.name))],
                        c_(&a.connection_type),
                        c_(&a.description),
                        c_(&a.history_type),
                    ]
                })
                .collect(),
        );
    }

    // ----- topics
    let mut topic_docs: Vec<(String, Doc)> = Vec::new();
    for tp in &topics {
        let key = tp.topic_file_name();
        if !topic_docs.iter().any(|(k, _)| *k == key) {
            topic_docs.push((key, new_doc(false)));
        }
    }
    let mut tpdoc = new_doc(true);
    tpdoc.h(2, "Topics");
    let data_flow = "topic-dataflow.svg";
    let topic_link_cell = |name: &str| -> doc::Cell {
        match agent
            .topics()
            .into_iter()
            .rev()
            .find(|t| t.name.eq_ignore_ascii_case(name))
        {
            Some(tp) => vec![link(tp.name.clone(), md_topic_link(tp, f))],
            None => c_(name),
        }
    };
    if c.folder.join(data_flow).exists() {
        tpdoc.h(3, "Topic Data Flow");
        tpdoc.p(DATA_FLOW_TEXT);
        tpdoc.p_spans(vec![Inline::Html(format!(
            "[![Topic Data Flow Diagram]({data_flow})]({data_flow})"
        ))]);
        tpdoc.p(" ");
        let calls = c.topic_data_flow_info();
        if !calls.is_empty() {
            tpdoc.table_cells(
                &["Source Topic", "Target Topic", "Call Type", "Data Passed"],
                calls
                    .iter()
                    .map(|call| {
                        vec![
                            topic_link_cell(&call.source_topic_name),
                            topic_link_cell(&call.target_topic_name),
                            c_(&call.call_kind),
                            c_(&bindings_keys(call, ", ")),
                        ]
                    })
                    .collect(),
            );
        }
    }
    tpdoc.h(3, "Topic List");
    let mut rows = Vec::new();
    for tp in &topics {
        rows.push(vec![
            vec![link(tp.name.clone(), md_topic_link(tp, f))],
            c_(&tp.component_type_display_name()),
            c_(&tp.trigger_type_for_topic()),
            c_(&topic_kind_label(tp)),
        ]);
        if let Some((_, d)) = topic_docs
            .iter_mut()
            .find(|(k, _)| *k == tp.topic_file_name())
        {
            md_topic_details(c, d, tp);
        }
    }
    if rows.is_empty() {
        tpdoc.p("No topics defined.");
    } else {
        tpdoc.table_cells(&["Name", "Type", "Trigger", "Kind"], rows);
    }

    // ----- entities
    let mut edoc = new_doc(true);
    edoc.h(2, "Entities");
    let entities = agent.entities();
    if entities.is_empty() {
        edoc.p("No custom entities defined.");
    } else {
        for e in by_name(entities) {
            let kind = e.topic_kind();
            edoc.h(3, e.name.clone());
            let mut rows = vec![
                vec!["Name".to_string(), e.name.clone()],
                vec!["Kind".into(), kind.clone()],
            ];
            if ne(&e.description) {
                rows.push(vec!["Description".into(), s(&e.description)]);
            }
            if kind == "RegexEntity"
                && let Some(p) = e.entity_pattern().filter(|p| !p.is_empty())
            {
                rows.push(vec!["Pattern".into(), format!("`{p}`")]);
            }
            edoc.table(&["Property", "Value"], rows);
            if kind == "ClosedListEntity" {
                let items = e.entity_items();
                if !items.is_empty() {
                    edoc.h(4, "Items");
                    edoc.table(
                        &["Display Name", "ID"],
                        items.into_iter().map(|(id, dn)| vec![dn, id]).collect(),
                    );
                }
            }
        }
    }

    // ----- variables
    let mut vdoc = new_doc(true);
    vdoc.h(2, "Variables");
    let variables = agent.variables();
    if variables.is_empty() {
        vdoc.p("No global variables defined.");
    } else {
        vdoc.table(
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
        );
        let usage = c.sorted_usage();
        if !usage.is_empty() {
            vdoc.h(3, "Global Variable Usage");
            vdoc.p("Cross-reference showing which topics read or write each global variable.");
            for (name, visible, entries) in usage {
                let header = if visible {
                    format!("{name} (Orchestrator-visible)")
                } else {
                    name
                };
                vdoc.h(4, header);
                vdoc.table_cells(
                    &["Topic", "Access", "Context"],
                    entries
                        .iter()
                        .map(|e| {
                            vec![
                                topic_link_cell(&e.topic_name),
                                c_(e.access.as_str()),
                                c_(&e.context),
                            ]
                        })
                        .collect(),
                );
            }
        }
    }

    // ----- channels
    let mut chdoc = new_doc(true);
    chdoc.h(2, "Channels");
    chdoc.p("Channels are not exported with the solution and are not documented automatically.");

    // ----- settings
    let mut sdoc = new_doc(true);
    md_settings(&mut sdoc, agent);

    // save
    let save = |rel: String, d: &Doc| -> Result<()> {
        let p = c.folder.join(rel);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(p, doc::markdown::render(d))?;
        Ok(())
    };
    save(n.main.clone(), &main)?;
    save(n.knowledge.clone(), &kdoc)?;
    save(n.tools.clone(), &tdoc)?;
    save(n.agents.clone(), &adoc)?;
    save(n.topics.clone(), &tpdoc)?;
    for (key, d) in &topic_docs {
        save(
            format!("Topics/{}", format!("topic {key} {f}.md").replace(' ', "-")),
            d,
        )?;
    }
    for (key, d) in &kdetails {
        save(
            format!(
                "Knowledge/{}",
                format!("knowledge {key} {f}.md").replace(' ', "-")
            ),
            d,
        )?;
    }
    save(n.channels.clone(), &chdoc)?;
    save(n.settings.clone(), &sdoc)?;
    save(n.entities.clone(), &edoc)?;
    save(n.variables.clone(), &vdoc)?;
    Ok(())
}

fn c_(s: &str) -> doc::Cell {
    c(s)
}

pub(crate) fn bindings_keys(call: &TopicCallInfo, sep: &str) -> String {
    call.input_bindings
        .iter()
        .map(|(k, _)| k.as_str())
        .collect::<Vec<_>>()
        .join(sep)
}

fn md_knowledge_detail(c: &Content, d: &mut Doc, k: &BotComponent) {
    d.h(2, k.name.clone());
    let mut rows: Vec<Vec<doc::Cell>> = vec![vec![c_("Name"), c_(&k.name)]];
    if k.component_type == 16 {
        rows.push(vec![c_("Source Type"), c_(&k.source_kind_display_name())]);
        let official = k.official_source_display_name();
        if !official.is_empty() {
            rows.push(vec![c_("Official Source"), c_(&official)]);
        }
        if let Some(site) = k.knowledge_source_site().filter(|s| !s.is_empty()) {
            rows.push(vec![c_("URL"), vec![link(site.clone(), site)]]);
        }
    } else if k.component_type == 14 {
        rows.push(vec![
            c_("Source Type"),
            c_(&format!("File{}", mime_suffix(k))),
        ]);
        if ne(&k.file_data_name) {
            rows.push(vec![c_("File Name"), c_(&s(&k.file_data_name))]);
        }
    }
    d.table_cells(&["Property", "Value"], rows);
    if ne(&k.description) {
        d.h(3, "Description");
        md_paragraphs(d, &s(&k.description));
    }
    if k.component_type == 16 && k.source_kind_display_name() == "Dataverse" {
        let mut tables = c.agent.dataverse_tables_for_knowledge(k);
        if tables.is_empty() {
            return;
        }
        order_by(&mut tables, |t| s(&t.name));
        d.h(3, "Selected Tables");
        let sol = c
            .ctx
            .solution
            .as_ref()
            .filter(|_| c.ctx.config.documentSolution)
            .map(|s| crossdoc::solution_doc(&s.unique_name, Fmt::Md));
        d.table_cells(
            &["Table Name", "Logical Name"],
            tables
                .iter()
                .map(|t| {
                    let name = s(&t.name);
                    let logical = s(&t.entity_logical_name);
                    let first = match &sol {
                        Some(sol) => vec![link(
                            name.clone(),
                            format!(
                                "../../{sol}{}",
                                crossdoc::solution_table_md_anchor(&name, &logical)
                            ),
                        )],
                        None => c_(&name),
                    };
                    vec![first, c_(&logical)]
                })
                .collect(),
        );
        for t in &tables {
            let mut syn = c.agent.synonyms_for_entity(t);
            if syn.is_empty() {
                continue;
            }
            order_by(&mut syn, |s_| s(&s_.column_logical_name));
            d.h(3, format!("Glossary: {}", s(&t.name)));
            d.table(
                &["Column", "Description"],
                syn.iter()
                    .map(|x| vec![s(&x.column_logical_name), s(&x.description)])
                    .collect(),
            );
        }
    }
}

fn md_topic_details(c: &Content, d: &mut Doc, topic: &BotComponent) {
    d.h(2, format!("Topic: {}", topic.name));
    let mut meta = vec![
        vec!["Name".to_string(), topic.name.clone()],
        vec!["Type".into(), topic.component_type_display_name()],
        vec!["Topic Kind".into(), topic.topic_kind()],
    ];
    if ne(&topic.description) {
        meta.push(vec!["Description".into(), s(&topic.description)]);
    }
    if let Some(m) = topic.model_description().filter(|m| !m.is_empty()) {
        meta.push(vec!["Model Description".into(), m]);
    }
    if let Some(sb) = topic.start_behavior().filter(|m| !m.is_empty()) {
        meta.push(vec!["Start Behavior".into(), sb]);
    }
    d.table(&["Property", "Value"], meta);
    d.h(3, "Trigger");
    let mut trig = vec![vec![
        "Trigger Type".to_string(),
        topic.trigger_type_for_topic(),
    ]];
    if let Some(k) = topic.topic_trigger_kind_raw().filter(|k| !k.is_empty()) {
        trig.push(vec!["Trigger Kind".into(), k]);
    }
    d.table(&["Property", "Value"], trig);
    let queries = topic.trigger_queries();
    if !queries.is_empty() {
        d.h(4, "Trigger Phrases");
        d.bullets(queries.into_iter().map(|q| vec![t(q)]).collect());
    }
    for (title, props) in [
        ("Input Parameters", topic.input_type_properties()),
        ("Output Parameters", topic.output_type_properties()),
    ] {
        if !props.is_empty() {
            d.h(4, title);
            d.table(
                &["Name", "Type"],
                props.into_iter().map(|p| vec![p.name, p.kind]).collect(),
            );
        }
    }
    if topic.topic_kind() == "KnowledgeSourceConfiguration" {
        let (kind, skill) = topic.knowledge_source_details();
        d.h(3, "Knowledge Source");
        let mut rows = Vec::new();
        if ne(&kind) {
            rows.push(vec!["Source Kind".to_string(), s(&kind)]);
        }
        if ne(&skill) {
            rows.push(vec!["Skill Configuration".to_string(), s(&skill)]);
        }
        if !rows.is_empty() {
            d.table(&["Property", "Value"], rows);
        }
    }
    let variables = topic.topic_variables();
    let step_map = topic.topic_action_step_map();
    if !variables.is_empty() {
        d.h(3, "Variables");
        d.table(
            &["Variable", "Scope", "Usage"],
            group_variables(variables)
                .into_iter()
                .map(|(name, contexts)| {
                    let usage = contexts
                        .iter()
                        .map(
                            |ctx| match context_key(ctx).and_then(|k| step_lookup(&step_map, k)) {
                                Some(step) => format!("{ctx} [Step {step}]"),
                                None => ctx.clone(),
                            },
                        )
                        .collect::<Vec<_>>()
                        .join(", ");
                    let scope = variable_scope(&name).to_string();
                    vec![name, scope, usage]
                })
                .collect(),
        );
    }
    let nodes = topic.topic_action_nodes();
    if !nodes.is_empty() {
        d.h(3, "Actions");
        let mut rows = Vec::new();
        md_action_rows(&mut rows, &nodes, 0, "", 0);
        d.table_cells(&["Step", "Action", "Details"], rows);
    }
    let graph = format!("{}-detailed.svg", topic.topic_file_name());
    if c.folder.join("Topics").join(&graph).exists() {
        d.h(3, "Topic Flow");
        d.p_spans(vec![Inline::Html(format!(
            "[![Topic Flow Diagram]({graph})]({graph})"
        ))]);
    }
}

pub(crate) fn node_details(node: &TopicActionNode, sep: &str) -> String {
    node.properties
        .iter()
        .map(|(k, v)| format!("{k}: {v}"))
        .collect::<Vec<_>>()
        .join(sep)
}

fn md_action_rows(
    rows: &mut Vec<Vec<doc::Cell>>,
    nodes: &[TopicActionNode],
    depth: usize,
    prefix: &str,
    start: usize,
) -> usize {
    let mut index = start;
    let indent = " ".repeat(depth * 2);
    for node in nodes {
        if node.kind == "Branch" {
            rows.push(vec![
                c_(""),
                vec![Inline::Html(format!(
                    "{indent}*\u{2192} {}*",
                    node.branch_label.clone().unwrap_or_default()
                ))],
                vec![Inline::Html(String::new())],
            ]);
            index = md_action_rows(rows, &node.children, depth + 1, prefix, index);
        } else {
            index += 1;
            let step = if prefix.is_empty() {
                index.to_string()
            } else {
                format!("{prefix}.{index}")
            };
            let text = if node.display_name.is_empty() || node.display_name == node.kind {
                node.kind.clone()
            } else {
                format!("{}: {}", node.kind, node.display_name)
            };
            rows.push(vec![
                c_(&step),
                vec![Inline::Html(format!("{indent}{text}"))],
                vec![Inline::Html(node_details(node, ", "))],
            ]);
            if !node.children.is_empty() {
                md_action_rows(rows, &node.children, depth + 1, &step, 0);
            }
        }
    }
    index
}

fn flow_link_target(c: &Content, tool: &AgentToolInfo, fmt: Fmt) -> Option<String> {
    if !c.ctx.config.documentFlows {
        return None;
    }
    let flow = c.ctx.flow_by_id(tool.flow_id.as_deref().unwrap_or(""))?;
    Some(format!("../{}", crossdoc::flow_doc(&flow.name, fmt)))
}

fn md_tools(c: &Content, d: &mut Doc, tools: &[AgentToolInfo]) -> Result<()> {
    d.h(2, "Tools");
    if tools.is_empty() {
        d.p("No tools configured.");
        return Ok(());
    }
    d.table(
        &["Name", "Type", "Available to", "Trigger", "Enabled"],
        tools
            .iter()
            .map(|tl| {
                vec![
                    tl.name.clone(),
                    tl.tool_type.clone(),
                    tl.available_to.clone(),
                    tl.trigger.clone(),
                    on_off(tl.enabled).into(),
                ]
            })
            .collect(),
    );
    for tool in tools {
        d.h(3, tool.name.clone());
        d.h(4, "Details");
        let mut rows: Vec<Vec<doc::Cell>> = vec![vec![c_("Name"), c_(&tool.name)]];
        if !tool.description.is_empty() {
            rows.push(vec![c_("Description"), c_(&tool.description)]);
        }
        rows.push(vec![c_("Type"), c_(&tool.tool_type)]);
        rows.push(vec![c_("Available to"), c_(&tool.available_to)]);
        rows.push(vec![c_("Trigger"), c_(&tool.trigger)]);
        rows.push(vec![c_("Enabled"), c_(on_off(tool.enabled))]);
        if ne(&tool.connection_reference) {
            rows.push(vec![
                c_("Connection Reference"),
                c_(&s(&tool.connection_reference)),
            ]);
        }
        if ne(&tool.operation_id) {
            rows.push(vec![c_("Operation"), c_(&s(&tool.operation_id))]);
        }
        let flow_link = flow_link_target(c, tool, Fmt::Md);
        if ne(&tool.flow_id) {
            let id = s(&tool.flow_id);
            rows.push(vec![
                c_("Flow ID"),
                match &flow_link {
                    Some(h) => vec![link(id, h.clone())],
                    None => c_(&id),
                },
            ]);
        }
        if ne(&tool.agent_flow_name) {
            let name = s(&tool.agent_flow_name);
            rows.push(vec![
                c_("Agent Flow"),
                match &flow_link {
                    Some(h) => vec![link(name, h.clone())],
                    None => c_(&name),
                },
            ]);
        }
        for (label, v) in [
            ("Model Parameters", &tool.model_parameters),
            ("Protocol", &tool.operation_details_kind),
            ("Connection Mode", &tool.connection_mode),
        ] {
            if ne(v) {
                rows.push(vec![c_(label), c_(&s(v))]);
            }
        }
        if ne(&tool.tool_filter_kind) {
            rows.push(vec![
                c_("Tool Filter"),
                c_(tool_filter_label(&s(&tool.tool_filter_kind))),
            ]);
        }
        d.table_cells(&["Property", "Value"], rows);
        if !tool.allowed_tools.is_empty() {
            d.h(4, "Allowed Tools");
            let mut allowed = tool.allowed_tools.clone();
            allowed.sort_by(|a, b| culture_cmp(a, b));
            d.table(
                &["#", "Tool Name"],
                allowed
                    .into_iter()
                    .enumerate()
                    .map(|(i, x)| vec![(i + 1).to_string(), x])
                    .collect(),
            );
        }
        if let Some(con) = &tool.connector {
            d.h(4, "Connector");
            if let Some(b64) = con.icon_blob_base64.as_deref().filter(|b| !b.is_empty()) {
                let file = connector_icon_file(&con.name);
                if let Ok(bytes) = base64::engine::general_purpose::STANDARD.decode(b64.trim())
                    && std::fs::write(c.folder.join(&file), bytes).is_ok()
                {
                    d.image("Connector Icon", file);
                }
            }
            let mut rows = vec![vec!["Display Name".to_string(), s(&con.display_name)]];
            if ne(&con.description) {
                rows.push(vec!["Description".into(), s(&con.description)]);
            }
            rows.push(vec![
                "Connector Type".into(),
                connector_type(con.connector_type),
            ]);
            if ne(&con.icon_brand_color) {
                rows.push(vec!["Brand Color".into(), s(&con.icon_brand_color)]);
            }
            d.table(&["Property", "Value"], rows);
            for (title, json) in [
                ("OpenAPI Definition", &con.open_api_definition_json),
                ("Connection Parameters", &con.connection_parameters_json),
                (
                    "Policy Template Instances",
                    &con.policy_template_instances_json,
                ),
            ] {
                if ne(json) {
                    d.h(5, title);
                    d.code(pretty_json(&s(json)), "json");
                }
            }
        }
        md_tool_io(d, tool);
        if ne(&tool.response_activity) || ne(&tool.output_mode) {
            d.h(4, "Completion");
            d.table(&["Property", "Value"], completion_rows(tool));
            if ne(&tool.response_activity) {
                d.h(5, "Message to display");
                md_paragraphs(d, &s(&tool.response_activity));
            }
        }
        if ne(&tool.prompt_text) {
            d.h(4, "Prompt");
            md_paragraphs(d, &s(&tool.prompt_text));
        }
    }
    Ok(())
}

pub(crate) fn on_off(b: bool) -> &'static str {
    if b { "On" } else { "Off" }
}

pub(crate) fn input_rows(tool: &AgentToolInfo) -> Vec<Vec<String>> {
    tool.inputs
        .iter()
        .map(|i| {
            vec![
                format!("{}{}", s(&i.name), if i.is_required { " *" } else { "" }),
                s(&i.fill_using),
                s(&i.data_type),
                s(&i.description),
            ]
        })
        .collect()
}

pub(crate) fn output_rows(tool: &AgentToolInfo) -> Vec<Vec<String>> {
    tool.outputs
        .iter()
        .map(|o| vec![s(&o.name), s(&o.data_type), s(&o.description)])
        .collect()
}

pub(crate) fn completion_rows(tool: &AgentToolInfo) -> Vec<Vec<String>> {
    let mut rows = Vec::new();
    if ne(&tool.response_activity) {
        rows.push(vec![
            "After running".to_string(),
            "Send specific response".into(),
        ]);
    }
    if ne(&tool.response_mode) {
        rows.push(vec!["Response Mode".into(), s(&tool.response_mode)]);
    }
    if ne(&tool.output_mode) {
        rows.push(vec!["Output Mode".into(), s(&tool.output_mode)]);
    }
    rows
}

fn md_tool_io(d: &mut Doc, tool: &AgentToolInfo) {
    if !tool.inputs.is_empty() {
        d.h(4, "Inputs");
        d.table(
            &["Input name", "Fill using", "Type", "Description"],
            input_rows(tool),
        );
    }
    if !tool.outputs.is_empty() {
        d.h(4, "Outputs");
        d.table(&["Output name", "Type", "Description"], output_rows(tool));
    }
}

fn md_settings(d: &mut Doc, agent: &Agent) {
    let kv = |rows: Vec<(&str, String)>| -> Vec<Vec<String>> {
        rows.into_iter()
            .map(|(k, v)| vec![k.to_string(), v])
            .collect()
    };
    d.h(2, "Generative AI");
    d.table(&["Setting", "Value"], kv(settings_rows(agent)));
    d.h(2, "Security");
    d.table(
        &["Setting", "Value"],
        kv(vec![
            (
                "Authentication Mode",
                agent.authentication_mode_display_name(),
            ),
            (
                "Authentication Trigger",
                agent.authentication_trigger_display_name(),
            ),
        ]),
    );
    for h in [
        "Connection settings",
        "Authoring canvas",
        "Entities",
        "Skills",
        "Voice",
    ] {
        d.h(2, h);
        d.p(NOT_IN_EXPORT);
    }
    d.h(2, "Languages");
    d.table(
        &["Setting", "Value"],
        kv(vec![("Primary Language", agent.language_display_name())]),
    );
    d.h(2, "Language understanding");
    d.table(
        &["Setting", "Value"],
        kv(vec![("Recognizer", agent.recognizer_display_name())]),
    );
    d.h(2, "Component collections");
    d.p(NOT_IN_EXPORT);
    d.h(2, "Advanced");
    d.table(
        &["Setting", "Value"],
        kv(vec![
            ("Template", agent.template.clone().unwrap_or_default()),
            ("Runtime Provider", agent.runtime_provider.to_string()),
        ]),
    );
}

// ---------------------------------------------------------------------------
// HTML
// ---------------------------------------------------------------------------

/// StringBuilder with Append / AppendLine.
#[derive(Default)]
struct Sb(String);
impl Sb {
    fn a(&mut self, s: &str) {
        self.0.push_str(s);
    }
    fn l(&mut self, s: &str) {
        self.0.push_str(s);
        self.0.push('\n');
    }
    /// AppendLine(Heading(level, text))
    fn h(&mut self, level: u8, text: &str) {
        self.0.push_str(&heading(level, text));
    }
    fn p(&mut self, text: &str) {
        self.l(&format!("<p>{}</p>", encode(text)));
    }
}

fn paragraph_with_linebreaks(text: &str) -> String {
    format!(
        "<p>{}</p>",
        encode(text).replace("\r\n", "<br/>").replace('\n', "<br/>")
    )
}

fn himage(alt: &str, src: &str) -> String {
    format!("<img src=\"{}\" alt=\"{}\" />", encode(src), encode(alt))
}

fn pre_code(code: &str) -> String {
    if code.is_empty() {
        String::new()
    } else {
        format!("<pre><code>{}</code></pre>", encode(code))
    }
}

pub fn write_html(c: &Content) -> Result<()> {
    std::fs::create_dir_all(&c.folder)?;
    std::fs::write(c.folder.join("style.css"), DEFAULT_CSS)?;
    let f = &c.filename;
    let agent = c.agent;
    let name = |p: &str| format!("{p}-{f}.html").replace(' ', "-");
    let (
        main_f,
        knowledge_f,
        tools_f,
        agents_f,
        topics_f,
        channels_f,
        settings_f,
        entities_f,
        variables_f,
    ) = (
        name("index"),
        name("knowledge"),
        name("tools"),
        name("agents"),
        name("topics"),
        name("channels"),
        name("settings"),
        name("entities"),
        name("variables"),
    );
    let topics = c.sorted_topics();
    // topic name → file (Dictionary assignment: the last one wins)
    let mut topic_files: Vec<(String, String)> = Vec::new();
    for tp in &topics {
        let file = format!("topic-{}-{f}.html", get_safe_name(&tp.name)).replace(' ', "-");
        match topic_files.iter_mut().find(|(k, _)| *k == tp.name) {
            Some(e) => e.1 = file,
            None => topic_files.push((tp.name.clone(), file)),
        }
    }
    let topic_file = |n: &str| {
        topic_files
            .iter()
            .find(|(k, _)| k == n)
            .map(|(_, v)| v.clone())
    };
    let knowledge = agent.knowledge();
    let file_knowledge = agent.file_knowledge();
    let mut knowledge_files: Vec<(String, String)> = Vec::new();
    for k in by_name(
        knowledge
            .iter()
            .chain(file_knowledge.iter())
            .copied()
            .collect(),
    ) {
        let file = format!("knowledge-{}-{f}.html", get_safe_name(&k.name)).replace(' ', "-");
        match knowledge_files.iter_mut().find(|(x, _)| *x == k.name) {
            Some(e) => e.1 = file,
            None => knowledge_files.push((k.name.clone(), file)),
        }
    }
    let knowledge_file = |n: &str| {
        knowledge_files
            .iter()
            .find(|(k, _)| k == n)
            .map(|(_, v)| v.clone())
    };

    let nav = |sub: bool| -> String {
        let prefix = if sub { "../" } else { "" };
        let mut items: Vec<(String, String)> = Vec::new();
        if let Some(sol) = &c.ctx.solution {
            if c.ctx.config.documentSolution {
                let sp = if sub { "../../" } else { "../" };
                items.push((
                    "Solution".into(),
                    format!(
                        "{sp}{}",
                        crossdoc::solution_doc(&sol.unique_name, Fmt::Html)
                    ),
                ));
            } else {
                items.push((sol.unique_name.clone(), String::new()));
            }
        }
        for (l, file) in [
            ("Overview", &main_f),
            ("Knowledge", &knowledge_f),
            ("Tools", &tools_f),
            ("Entities", &entities_f),
            ("Variables", &variables_f),
            ("Agents", &agents_f),
            ("Topics", &topics_f),
            ("Channels", &channels_f),
            ("Settings", &settings_f),
        ] {
            items.push((l.into(), format!("{prefix}{file}")));
        }
        let mut sb = format!("<div class=\"nav-title\">{}</div>\n", encode(f));
        sb.push_str("<ul class=\"nav-list\">\n");
        for (l, h) in items {
            sb.push_str(&format!(
                "  <li><a href=\"{}\">{}</a></li>\n",
                encode(&h),
                encode(&l)
            ));
        }
        sb.push_str("</ul>\n");
        sb
    };
    let logo = c.logo_file();
    let metadata = |sub: bool| -> String {
        let prefix = if sub { "../" } else { "" };
        let mut sb = table_start(&["Property", "Value"]);
        sb.push_str(&table_row(&["Agent Name", &agent.name]));
        if let Some(logo) = &logo {
            sb.push_str(&table_row_raw(&[
                "Agent Logo",
                &himage("Agent Logo", &format!("{prefix}{logo}")),
            ]));
        }
        sb.push_str(&table_row(&[
            "Documentation generated at",
            &timestamp_with_version(),
        ]));
        sb.push_str(TABLE_END);
        sb.push('\n');
        sb
    };
    let start = |sub: bool| -> Sb {
        let mut b = Sb::default();
        b.h(1, &format!("Agent - {f}"));
        b.l(&metadata(sub));
        b
    };
    let save = |rel: &str, title: &str, b: Sb, sub: bool| -> Result<()> {
        let p = c.folder.join(rel);
        if let Some(parent) = p.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let css = if sub { "../style.css" } else { "style.css" };
        std::fs::write(p, wrap_page(title, &b.0, &nav(sub), css))?;
        Ok(())
    };
    let tools = c.resolved_tool_infos();
    let connected = sorted_agents(c.resolved_connected_agent_infos());
    let html_agent_link = |n: &str| {
        let safe = get_safe_name(n);
        format!(
            "../AgentDoc {safe}/{}",
            format!("index-{safe}.html").replace(' ', "-")
        )
    };
    let topic_cell = |n: &str| match topic_file(n) {
        Some(file) => hlink(n, &format!("Topics/{file}")),
        None => encode(n),
    };

    // ----- overview
    let mut b = start(false);
    b.h(2, "Details");
    b.h(3, "Description");
    b.l(&paragraph_with_linebreaks(
        &agent.description().unwrap_or_default(),
    ));
    b.h(3, "Orchestration");
    b.p(&format!("{ORCHESTRATION_TEXT} - {}", agent.orchestration()));
    b.h(3, "Response model");
    b.p(&response_model_text(agent));
    b.h(3, "Instructions");
    b.l(&paragraph_with_linebreaks(&agent.instructions()));
    b.h(3, "Knowledge");
    if !knowledge.is_empty() || !file_knowledge.is_empty() {
        b.a(&table_start(&["Name", "Source Type", "Details"]));
        for ks in &knowledge {
            let file = knowledge_file(&ks.name).unwrap_or_else(|| "#".into());
            let details = agent.knowledge_details_summary(ks);
            let cell = match ks.knowledge_source_site().filter(|s| !s.is_empty()) {
                Some(site) => hlink(&details, &site),
                None => encode(&details),
            };
            b.a(&table_row_raw(&[
                &hlink(&ks.name, &format!("Knowledge/{file}")),
                &encode(&ks.source_kind_display_name()),
                &cell,
            ]));
        }
        for fk in &file_knowledge {
            let file = knowledge_file(&fk.name).unwrap_or_else(|| "#".into());
            b.a(&table_row_raw(&[
                &hlink(&fk.name, &format!("Knowledge/{file}")),
                &encode(&format!("File{}", mime_suffix(fk))),
                &encode(&s(&fk.file_data_name)),
            ]));
        }
        b.l(TABLE_END);
    } else {
        b.p("No knowledge sources configured.");
    }
    b.h(3, "Tools");
    if tools.is_empty() {
        b.p("No tools configured.");
    } else {
        b.l("<ul>");
        for tool in &tools {
            b.l(&format!(
                "<li>{}</li>",
                hlink(
                    &format!("{} ({})", tool.name, tool.tool_type),
                    &format!("{tools_f}#{}", sanitize_anchor_id(&tool.name))
                )
            ));
        }
        b.l("</ul>");
    }
    b.h(3, "Triggers");
    let triggers = sorted_triggers(agent);
    if triggers.is_empty() {
        b.p("No triggers configured.");
    } else {
        b.l("<ul>");
        for tr in triggers {
            b.l(&format!("<li>{}</li>", encode(&trigger_label(tr))));
        }
        b.l("</ul>");
    }
    b.h(3, "Agents");
    if connected.is_empty() {
        b.p("No connected agents configured.");
    } else {
        b.l("<ul>");
        for a in &connected {
            b.l(&format!(
                "<li>{}{}</li>",
                hlink(&a.name, &html_agent_link(&a.name)),
                encode(&format!(" ({})", a.connection_type))
            ));
        }
        b.l("</ul>");
    }
    b.h(3, "Topics");
    b.l("<ul>");
    for tp in &topics {
        let file = topic_file(&tp.name).unwrap_or_else(|| "#".into());
        b.l(&format!(
            "<li>{}</li>",
            hlink(&tp.name, &format!("Topics/{file}"))
        ));
    }
    b.l("</ul>");
    b.h(3, "Suggested prompts");
    b.p(SUGGESTED_PROMPTS_TEXT);
    b.a(&table_start(&["Prompt Title", "Prompt"]));
    for (k, v) in sorted_prompts(agent) {
        b.a(&table_row(&[&k, &v]));
    }
    b.l(TABLE_END);
    save(&main_f, &format!("Agent - {f}"), b, false)?;

    // ----- knowledge
    let mut b = start(false);
    b.h(2, "Knowledge");
    b.p("Knowledge sources for this agent.");
    if !knowledge.is_empty() || !file_knowledge.is_empty() {
        b.a(&table_start(&[
            "Name",
            "Source Type",
            "Official Source",
            "Details",
            "Description",
        ]));
        for ks in &knowledge {
            let file = knowledge_file(&ks.name).unwrap_or_else(|| "#".into());
            let details = agent.knowledge_details_summary(ks);
            let cell = match ks.knowledge_source_site().filter(|s| !s.is_empty()) {
                Some(site) => hlink(&details, &site),
                None => encode(&details),
            };
            b.a(&table_row_raw(&[
                &hlink(&ks.name, &format!("Knowledge/{file}")),
                &encode(&ks.source_kind_display_name()),
                &encode(&ks.official_source_display_name()),
                &cell,
                &encode(&description_preview(&ks.description)),
            ]));
        }
        for fk in &file_knowledge {
            let file = knowledge_file(&fk.name).unwrap_or_else(|| "#".into());
            b.a(&table_row_raw(&[
                &hlink(&fk.name, &format!("Knowledge/{file}")),
                &encode(&format!("File{}", mime_suffix(fk))),
                "",
                &encode(&s(&fk.file_data_name)),
                &encode(&description_preview(&fk.description)),
            ]));
        }
        b.l(TABLE_END);
    } else {
        b.p("No knowledge sources configured.");
    }
    save(&knowledge_f, &format!("Knowledge - {f}"), b, false)?;
    std::fs::create_dir_all(c.folder.join("Knowledge"))?;
    for k in by_name(knowledge.clone())
        .into_iter()
        .chain(by_name(file_knowledge.clone()))
    {
        let mut b = start(true);
        html_knowledge_detail(c, &mut b, k);
        let file = knowledge_file(&k.name).unwrap_or_else(|| format!("{}.html", k.name));
        save(
            &format!("Knowledge/{file}"),
            &format!("Knowledge: {}", k.name),
            b,
            true,
        )?;
    }

    // ----- tools
    let mut b = start(false);
    html_tools(c, &mut b, &tools);
    save(&tools_f, &format!("Tools - {f}"), b, false)?;

    // ----- agents
    let mut b = start(false);
    b.h(2, "Agents");
    if connected.is_empty() {
        b.p("No connected agents configured.");
    } else {
        b.a(&table_start(&[
            "Name",
            "Connection Type",
            "Description",
            "History Type",
        ]));
        for a in &connected {
            b.a(&table_row_raw(&[
                &hlink(&a.name, &html_agent_link(&a.name)),
                &encode(&a.connection_type),
                &encode(&a.description),
                &encode(&a.history_type),
            ]));
        }
        b.l(TABLE_END);
    }
    save(&agents_f, &format!("Agents - {f}"), b, false)?;

    // ----- topics
    let mut b = start(false);
    b.h(2, "Topics");
    let data_flow = "topic-dataflow.svg";
    if c.folder.join(data_flow).exists() {
        b.h(3, "Topic Data Flow");
        b.p(DATA_FLOW_TEXT);
        b.l(&format!(
            "<p><a href=\"{}\" target=\"_blank\">{}</a></p>",
            encode(data_flow),
            himage("Topic Data Flow Diagram", data_flow)
        ));
        b.l("<br/>");
        let calls = c.topic_data_flow_info();
        if !calls.is_empty() {
            b.a(&table_start(&[
                "Source Topic",
                "Target Topic",
                "Call Type",
                "Data Passed",
            ]));
            for call in &calls {
                b.a(&table_row_raw(&[
                    &topic_cell(&call.source_topic_name),
                    &topic_cell(&call.target_topic_name),
                    &encode(&call.call_kind),
                    &encode(&bindings_keys(call, ", ")),
                ]));
            }
            b.l(TABLE_END);
        }
    }
    b.h(3, "Topic List");
    b.a(&table_start(&["Name", "Type", "Trigger", "Kind"]));
    for tp in &topics {
        let file = topic_file(&tp.name).unwrap_or_else(|| "#".into());
        b.a(&table_row_raw(&[
            &hlink(&tp.name, &format!("Topics/{file}")),
            &encode(&tp.component_type_display_name()),
            &encode(&tp.trigger_type_for_topic()),
            &encode(&topic_kind_label(tp)),
        ]));
    }
    b.l(TABLE_END);
    save(&topics_f, &format!("Topics - {f}"), b, false)?;
    for tp in &topics {
        let file = topic_file(&tp.name).unwrap_or_else(|| format!("{}.html", tp.name));
        let mut b = start(true);
        html_topic_page(c, &mut b, tp);
        save(
            &format!("Topics/{file}"),
            &format!("Topic: {}", tp.name),
            b,
            true,
        )?;
    }

    // ----- entities
    let mut b = start(false);
    b.h(2, "Entities");
    let entities = agent.entities();
    if entities.is_empty() {
        b.p("No custom entities defined.");
    } else {
        for e in by_name(entities) {
            let kind = e.topic_kind();
            b.h(3, &e.name);
            b.a(&table_start(&["Property", "Value"]));
            b.a(&table_row(&["Name", &e.name]));
            b.a(&table_row(&["Kind", &kind]));
            if ne(&e.description) {
                b.a(&table_row(&["Description", &s(&e.description)]));
            }
            if kind == "RegexEntity"
                && let Some(p) = e.entity_pattern().filter(|p| !p.is_empty())
            {
                b.a(&table_row(&["Pattern", &p]));
            }
            b.l(TABLE_END);
            if kind == "ClosedListEntity" {
                let items = e.entity_items();
                if !items.is_empty() {
                    b.h(4, "Items");
                    b.a(&table_start(&["Display Name", "ID"]));
                    for (id, dn) in items {
                        b.a(&table_row(&[&dn, &id]));
                    }
                    b.l(TABLE_END);
                }
            }
        }
    }
    save(&entities_f, &format!("Entities - {f}"), b, false)?;

    // ----- variables
    let mut b = start(false);
    b.h(2, "Variables");
    let variables = agent.variables();
    if variables.is_empty() {
        b.p("No global variables defined.");
    } else {
        b.a(&table_start(&[
            "Name",
            "Scope",
            "Data Type",
            "AI Visibility",
            "External Init",
            "Description",
        ]));
        for v in by_name(variables.clone()) {
            let (scope, ai, dt, ext) = v.variable_details();
            b.a(&table_row(&[
                &v.name,
                &scope,
                &dt,
                &ai,
                if ext { "Yes" } else { "No" },
                &s(&v.description),
            ]));
        }
        b.l(TABLE_END);
        let usage = c.sorted_usage();
        if !usage.is_empty() {
            b.h(3, "Global Variable Usage");
            b.p("Cross-reference showing which topics read or write each global variable.");
            for (name, visible, entries) in usage {
                let header = if visible {
                    format!("{name} (Orchestrator-visible)")
                } else {
                    name
                };
                b.h(4, &header);
                b.a(&table_start(&["Topic", "Access", "Context"]));
                for e in &entries {
                    b.a(&table_row_raw(&[
                        &topic_cell(&e.topic_name),
                        &encode(e.access.as_str()),
                        &encode(&e.context),
                    ]));
                }
                b.l(TABLE_END);
            }
        }
    }
    save(&variables_f, &format!("Variables - {f}"), b, false)?;

    // ----- channels
    let mut b = start(false);
    b.h(2, "Channels");
    b.p("Channels are not exported with the solution and are not documented automatically.");
    save(&channels_f, &format!("Channels - {f}"), b, false)?;

    // ----- settings
    let mut b = start(false);
    html_settings(&mut b, agent);
    save(&settings_f, &format!("Settings - {f}"), b, false)?;
    Ok(())
}

fn html_knowledge_detail(c: &Content, b: &mut Sb, k: &BotComponent) {
    b.h(2, &k.name);
    b.a(&table_start(&["Property", "Value"]));
    b.a(&table_row(&["Name", &k.name]));
    if k.component_type == 16 {
        b.a(&table_row(&["Source Type", &k.source_kind_display_name()]));
        let official = k.official_source_display_name();
        if !official.is_empty() {
            b.a(&table_row(&["Official Source", &official]));
        }
        if let Some(site) = k.knowledge_source_site().filter(|s| !s.is_empty()) {
            b.a(&table_row_raw(&["URL", &hlink(&site, &site)]));
        }
    } else if k.component_type == 14 {
        b.a(&table_row(&[
            "Source Type",
            &format!("File{}", mime_suffix(k)),
        ]));
        if ne(&k.file_data_name) {
            b.a(&table_row(&["File Name", &s(&k.file_data_name)]));
        }
    }
    b.l(TABLE_END);
    if ne(&k.description) {
        b.h(3, "Description");
        b.l(&paragraph_with_linebreaks(&s(&k.description)));
    }
    if k.component_type == 16 && k.source_kind_display_name() == "Dataverse" {
        let mut tables = c.agent.dataverse_tables_for_knowledge(k);
        if tables.is_empty() {
            return;
        }
        order_by(&mut tables, |t| s(&t.name));
        b.h(3, "Selected Tables");
        let sol = c
            .ctx
            .solution
            .as_ref()
            .filter(|_| c.ctx.config.documentSolution)
            .map(|s| crossdoc::solution_doc(&s.unique_name, Fmt::Html));
        b.a(&table_start(&["Table Name", "Logical Name"]));
        for t in &tables {
            let name = s(&t.name);
            let logical = s(&t.entity_logical_name);
            match &sol {
                Some(sol) => b.a(&table_row_raw(&[
                    &hlink(
                        &name,
                        &format!(
                            "../../{sol}{}",
                            crossdoc::solution_table_html_anchor(&logical)
                        ),
                    ),
                    &encode(&logical),
                ])),
                None => b.a(&table_row(&[&name, &logical])),
            }
        }
        b.l(TABLE_END);
        for t in &tables {
            let mut syn = c.agent.synonyms_for_entity(t);
            if syn.is_empty() {
                continue;
            }
            order_by(&mut syn, |x| s(&x.column_logical_name));
            b.h(3, &format!("Glossary: {}", s(&t.name)));
            b.a(&table_start(&["Column", "Description"]));
            for x in syn {
                b.a(&table_row(&[
                    &s(&x.column_logical_name),
                    &s(&x.description),
                ]));
            }
            b.l(TABLE_END);
        }
    }
}

fn html_tools(c: &Content, b: &mut Sb, tools: &[AgentToolInfo]) {
    b.h(2, "Tools");
    if tools.is_empty() {
        b.p("No tools configured.");
        return;
    }
    b.a(&table_start(&[
        "Name",
        "Type",
        "Available to",
        "Trigger",
        "Enabled",
    ]));
    for tl in tools {
        b.a(&table_row(&[
            &tl.name,
            &tl.tool_type,
            &tl.available_to,
            &tl.trigger,
            on_off(tl.enabled),
        ]));
    }
    b.l(TABLE_END);
    for tool in tools {
        b.l(&format!(
            "<h3 id=\"{}\">{}</h3>",
            encode(&sanitize_anchor_id(&tool.name)),
            encode(&tool.name)
        ));
        b.h(4, "Details");
        b.a(&table_start(&["Property", "Value"]));
        b.a(&table_row(&["Name", &tool.name]));
        if !tool.description.is_empty() {
            b.a(&table_row(&["Description", &tool.description]));
        }
        b.a(&table_row(&["Type", &tool.tool_type]));
        b.a(&table_row(&["Available to", &tool.available_to]));
        b.a(&table_row(&["Trigger", &tool.trigger]));
        b.a(&table_row(&["Enabled", on_off(tool.enabled)]));
        if ne(&tool.connection_reference) {
            b.a(&table_row(&[
                "Connection Reference",
                &s(&tool.connection_reference),
            ]));
        }
        if ne(&tool.operation_id) {
            b.a(&table_row(&["Operation", &s(&tool.operation_id)]));
        }
        let flow_link = flow_link_target(c, tool, Fmt::Html);
        for (label, v) in [
            ("Flow ID", &tool.flow_id),
            ("Agent Flow", &tool.agent_flow_name),
        ] {
            if ne(v) {
                match &flow_link {
                    Some(h) => b.a(&table_row_raw(&[label, &hlink(&s(v), h)])),
                    None => b.a(&table_row(&[label, &s(v)])),
                }
            }
        }
        for (label, v) in [
            ("Model Parameters", &tool.model_parameters),
            ("Protocol", &tool.operation_details_kind),
            ("Connection Mode", &tool.connection_mode),
        ] {
            if ne(v) {
                b.a(&table_row(&[label, &s(v)]));
            }
        }
        if ne(&tool.tool_filter_kind) {
            b.a(&table_row(&[
                "Tool Filter",
                tool_filter_label(&s(&tool.tool_filter_kind)),
            ]));
        }
        b.l(TABLE_END);
        if !tool.allowed_tools.is_empty() {
            b.h(4, "Allowed Tools");
            b.a(&table_start(&["#", "Tool Name"]));
            let mut allowed = tool.allowed_tools.clone();
            allowed.sort_by(|a, b| culture_cmp(a, b));
            for (i, x) in allowed.iter().enumerate() {
                b.a(&table_row(&[&(i + 1).to_string(), x]));
            }
            b.l(TABLE_END);
        }
        if let Some(con) = &tool.connector {
            b.h(4, "Connector");
            b.a(&table_start(&["Property", "Value"]));
            if ne(&con.icon_blob_base64) {
                b.a(&table_row_raw(&[
                    "Icon",
                    &format!(
                        "<img src=\"data:image/png;base64,{}\" alt=\"Connector Icon\" style=\"height:32px;\" />",
                        s(&con.icon_blob_base64)
                    ),
                ]));
            }
            b.a(&table_row(&["Display Name", &s(&con.display_name)]));
            if ne(&con.description) {
                b.a(&table_row(&["Description", &s(&con.description)]));
            }
            b.a(&table_row(&[
                "Connector Type",
                &connector_type(con.connector_type),
            ]));
            if ne(&con.icon_brand_color) {
                let colour = s(&con.icon_brand_color);
                b.a(&table_row_raw(&[
                    "Brand Color",
                    &format!(
                        "<span style=\"display:inline-block;width:16px;height:16px;background:{colour};border:1px solid #ccc;vertical-align:middle;\"></span> {}",
                        encode(&colour)
                    ),
                ]));
            }
            b.l(TABLE_END);
            for (title, json) in [
                ("OpenAPI Definition", &con.open_api_definition_json),
                ("Connection Parameters", &con.connection_parameters_json),
                (
                    "Policy Template Instances",
                    &con.policy_template_instances_json,
                ),
            ] {
                if ne(json) {
                    b.h(5, title);
                    b.l(&pre_code(&pretty_json(&s(json))));
                }
            }
        }
        if !tool.inputs.is_empty() {
            b.h(4, "Inputs");
            b.a(&table_start(&[
                "Input name",
                "Fill using",
                "Type",
                "Description",
            ]));
            for r in input_rows(tool) {
                b.a(&table_row(
                    &r.iter().map(String::as_str).collect::<Vec<_>>(),
                ));
            }
            b.l(TABLE_END);
        }
        if !tool.outputs.is_empty() {
            b.h(4, "Outputs");
            b.a(&table_start(&["Output name", "Type", "Description"]));
            for r in output_rows(tool) {
                b.a(&table_row(
                    &r.iter().map(String::as_str).collect::<Vec<_>>(),
                ));
            }
            b.l(TABLE_END);
        }
        if ne(&tool.response_activity) || ne(&tool.output_mode) {
            b.h(4, "Completion");
            b.a(&table_start(&["Property", "Value"]));
            for r in completion_rows(tool) {
                b.a(&table_row(&[&r[0], &r[1]]));
            }
            b.l(TABLE_END);
            if ne(&tool.response_activity) {
                b.h(5, "Message to display");
                b.p(&s(&tool.response_activity));
            }
        }
        if ne(&tool.prompt_text) {
            b.h(4, "Prompt");
            b.p(&s(&tool.prompt_text));
        }
    }
}

fn html_topic_page(c: &Content, b: &mut Sb, topic: &BotComponent) {
    b.h(2, &format!("Topic: {}", topic.name));
    b.a(&table_start(&["Property", "Value"]));
    b.a(&table_row(&["Name", &topic.name]));
    b.a(&table_row(&["Type", &topic.component_type_display_name()]));
    b.a(&table_row(&["Topic Kind", &topic.topic_kind()]));
    if ne(&topic.description) {
        b.a(&table_row(&["Description", &s(&topic.description)]));
    }
    if let Some(m) = topic.model_description().filter(|m| !m.is_empty()) {
        b.a(&table_row(&["Model Description", &m]));
    }
    if let Some(sb) = topic.start_behavior().filter(|m| !m.is_empty()) {
        b.a(&table_row(&["Start Behavior", &sb]));
    }
    b.l(TABLE_END);
    b.h(3, "Trigger");
    b.a(&table_start(&["Property", "Value"]));
    b.a(&table_row(&[
        "Trigger Type",
        &topic.trigger_type_for_topic(),
    ]));
    if let Some(k) = topic.topic_trigger_kind_raw().filter(|k| !k.is_empty()) {
        b.a(&table_row(&["Trigger Kind", &k]));
    }
    b.l(TABLE_END);
    let queries = topic.trigger_queries();
    if !queries.is_empty() {
        b.h(4, "Trigger Phrases");
        b.l("<ul>");
        for q in queries {
            b.l(&format!("<li>{}</li>", encode(&q)));
        }
        b.l("</ul>");
    }
    for (title, props) in [
        ("Input Parameters", topic.input_type_properties()),
        ("Output Parameters", topic.output_type_properties()),
    ] {
        if !props.is_empty() {
            b.h(4, title);
            b.a(&table_start(&["Name", "Type"]));
            for p in props {
                b.a(&table_row(&[&p.name, &p.kind]));
            }
            b.l(TABLE_END);
        }
    }
    if topic.topic_kind() == "KnowledgeSourceConfiguration" {
        let (kind, skill) = topic.knowledge_source_details();
        b.h(3, "Knowledge Source");
        b.a(&table_start(&["Property", "Value"]));
        if ne(&kind) {
            b.a(&table_row(&["Source Kind", &s(&kind)]));
        }
        if ne(&skill) {
            b.a(&table_row(&["Skill Configuration", &s(&skill)]));
        }
        b.l(TABLE_END);
    }
    let variables = topic.topic_variables();
    let step_map = topic.topic_action_step_map();
    if !variables.is_empty() {
        b.h(3, "Variables");
        b.a(&table_start(&["Variable", "Scope", "Usage"]));
        for (name, contexts) in group_variables(variables) {
            let usage = contexts
                .iter()
                .map(
                    |ctx| match context_key(ctx).and_then(|k| step_lookup(&step_map, k)) {
                        Some(step) => format!(
                            "<a href=\"#action-step-{}\">{}</a>",
                            step.replace('.', "-"),
                            encode(ctx)
                        ),
                        None => encode(ctx),
                    },
                )
                .collect::<Vec<_>>()
                .join("<br/>");
            b.a(&table_row_raw(&[
                &encode(&name),
                &encode(variable_scope(&name)),
                &usage,
            ]));
        }
        b.l(TABLE_END);
    }
    let nodes = topic.topic_action_nodes();
    if !nodes.is_empty() {
        b.h(3, "Actions");
        b.l("<table>");
        b.l("<thead><tr><th>Step</th><th>Action</th><th>Details</th></tr></thead>");
        b.l("<tbody>");
        html_action_rows(b, &nodes, 0, "", 0);
        b.l("</tbody></table>");
    }
    let graph = format!("{}-detailed.svg", topic.topic_file_name());
    if c.folder.join("Topics").join(&graph).exists() {
        b.h(3, "Topic Flow");
        b.l(&format!(
            "<p><a href=\"{}\" target=\"_blank\">{}</a></p>",
            encode(&graph),
            himage("Topic Flow Diagram", &graph)
        ));
    }
}

fn html_action_rows(
    b: &mut Sb,
    nodes: &[TopicActionNode],
    depth: usize,
    prefix: &str,
    start: usize,
) -> usize {
    let indent = if depth > 0 {
        format!(" style=\"padding-left:{}px\"", depth * 20)
    } else {
        String::new()
    };
    let mut index = start;
    for node in nodes {
        if node.kind == "Branch" {
            b.a(&format!(
                "<tr class=\"action-branch\"><td></td><td{indent} colspan=\"2\"><em>&#8594; {}</em></td></tr>",
                encode(node.branch_label.as_deref().unwrap_or(""))
            ));
            index = html_action_rows(b, &node.children, depth + 1, prefix, index);
        } else {
            index += 1;
            let step = if prefix.is_empty() {
                index.to_string()
            } else {
                format!("{prefix}.{index}")
            };
            let kind = if node.display_name.is_empty() || node.display_name == node.kind {
                encode(&node.kind)
            } else {
                format!(
                    "<strong>{}</strong>: {}",
                    encode(&node.kind),
                    encode(&node.display_name)
                )
            };
            let details = node
                .properties
                .iter()
                .map(|(k, v)| format!("<strong>{}</strong>: {}", encode(k), encode(v)))
                .collect::<Vec<_>>()
                .join("<br/>");
            b.a(&format!(
                "<tr id=\"action-step-{}\"><td>{}</td><td{indent}>{kind}</td><td>{details}</td></tr>",
                step.replace('.', "-"),
                encode(&step)
            ));
            if !node.children.is_empty() {
                html_action_rows(b, &node.children, depth + 1, &step, 0);
            }
        }
    }
    index
}

fn html_settings(b: &mut Sb, agent: &Agent) {
    let table = |b: &mut Sb, rows: Vec<(&str, String)>| {
        b.a(&table_start(&["Setting", "Value"]));
        for (k, v) in rows {
            b.a(&table_row(&[k, &v]));
        }
        b.l(TABLE_END);
    };
    b.h(2, "Generative AI");
    table(b, settings_rows(agent));
    b.h(2, "Security");
    table(
        b,
        vec![
            (
                "Authentication Mode",
                agent.authentication_mode_display_name(),
            ),
            (
                "Authentication Trigger",
                agent.authentication_trigger_display_name(),
            ),
        ],
    );
    for h in [
        "Connection settings",
        "Authoring canvas",
        "Entities",
        "Skills",
        "Voice",
    ] {
        b.h(2, h);
        b.p(NOT_IN_EXPORT);
    }
    b.h(2, "Languages");
    table(b, vec![("Primary Language", agent.language_display_name())]);
    b.h(2, "Language understanding");
    table(b, vec![("Recognizer", agent.recognizer_display_name())]);
    b.h(2, "Component collections");
    b.p(NOT_IN_EXPORT);
    b.h(2, "Advanced");
    table(
        b,
        vec![
            ("Template", agent.template.clone().unwrap_or_default()),
            ("Runtime Provider", agent.runtime_provider.to_string()),
        ],
    );
}
