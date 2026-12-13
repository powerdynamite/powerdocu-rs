//! Port of PowerDocu.AgentDocumenter GraphBuilder: the topic flow diagram
//! (cards for each action) and the topic data flow diagram.

use std::path::Path;
use std::sync::LazyLock;

use anyhow::Result;
use regex::Regex;
use serde_json::{Map, Value};

use super::agent_icons;
use super::flow_graph::base64;
use crate::common::charset::get_safe_name;
use crate::context::Context;
use crate::doc::html::encode;
use crate::entities::agent::{Agent, BotComponent, TopicCallInfo};
use crate::entities::yaml::{self, Y};
use crate::graph::{Graph, png};

// ---------------------------------------------------------------------------
// GraphColours
// ---------------------------------------------------------------------------

fn colour(action: &str) -> &'static str {
    match action {
        "Trigger" | "RedirectToTopic" | "ReplaceDialog" => "#0077ff",
        "Message" | "Question" | "AdaptiveCard" | "AIModel" | "CSATQuestion" => "#672367",
        "CancelAllDialogs" | "EndConversation" | "EndDialog" => "#6bb700",
        "SetVariable" | "ConditionGroup" | "ClearAllVariables" | "SetTextVariable"
        | "EditTable" | "ParseValue" => "#118dff",
        "LogCustomTelemetry" => "#242424",
        "InvokeFlow" | "InvokeConnector" | "OAuthInput" | "SearchAndSummarize" | "HttpRequest" => {
            "#0078d4"
        }
        _ => "black",
    }
}

fn fill_colour(action: &str) -> &'static str {
    match action {
        "Trigger" | "SetVariable" | "ConditionGroup" | "RedirectToTopic" | "ClearAllVariables"
        | "SetTextVariable" | "EditTable" | "ReplaceDialog" | "ParseValue" => "#e7f4ff",
        "Message" | "Question" | "AdaptiveCard" | "AIModel" | "CSATQuestion" => "#f0e9f0",
        "CancelAllDialogs" | "EndConversation" | "EndDialog" => "#f0f8e6",
        "LogCustomTelemetry" => "#edebe9",
        "InvokeFlow" | "InvokeConnector" | "OAuthInput" | "SearchAndSummarize" | "HttpRequest" => {
            "#e5f1fb"
        }
        _ => "red",
    }
}

fn action_type(kind: &str) -> String {
    match kind {
        "AdaptiveCardPrompt" => "AdaptiveCard",
        "InvokeAIBuilderModelAction" => "AIModel",
        "SendActivity" => "Message",
        "LogCustomTelemetryEvent" => "LogCustomTelemetry",
        "InvokeFlowAction" => "InvokeFlow",
        "InvokeConnectorAction" => "InvokeConnector",
        "SearchAndSummarizeContent" => "SearchAndSummarize",
        "GotoAction" | "BeginDialog" => "RedirectToTopic",
        "HttpRequestAction" => "HttpRequest",
        other => other,
    }
    .to_string()
}

// ---------------------------------------------------------------------------
// Topic graph
// ---------------------------------------------------------------------------

struct Builder<'a> {
    ctx: &'a Context,
    agent: &'a Agent,
    topic: &'a BotComponent,
    folder: &'a Path,
    g: Graph,
}

/// buildDetailedGraph: writes Topics/<topic>-detailed.svg and .png.
pub fn build_detailed_graph(
    ctx: &Context,
    agent: &Agent,
    topic: &BotComponent,
    folder: &Path,
) -> Result<()> {
    std::fs::create_dir_all(folder.join("Resources"))?;
    let mut g = Graph::new(
        true,
        &get_safe_name(&format!("{}({})", topic.name, topic.topic_file_name())),
    );
    g.graph_attr("rankdir", "TB");
    g.graph_attr("compound", "true");
    g.graph_attr("fontname", "helvetica");
    g.graph_attr("clusterrank", "local");
    g.node_default("shape", "rectangle");
    g.node_default("label", "");
    g.node_default("fontname", "helvetica");
    let mut b = Builder {
        ctx,
        agent,
        topic,
        folder,
        g,
    };
    let empty = Y::Map(Vec::new());
    let mapping = topic.yaml.as_ref().unwrap_or(&empty);
    match mapping.map("beginDialog") {
        None => {
            let kind = mapping.s("kind").unwrap_or_else(|| "Unknown".into());
            let n = b.g.node(None, &format!("info_{}", topic.name));
            b.icon("KnowledgeSource");
            b.g.node_attr(n, "shape", "plain");
            let html = b.card_start(
                "Trigger",
                &format!("{kind}: {}", topic.name),
                Some("KnowledgeSource"),
            ) + CARD_END;
            b.g.node_html_label(n, &html);
        }
        Some(trigger_yaml) => {
            let trigger = b.add_trigger(trigger_yaml);
            b.add_actions(trigger_yaml, trigger, "actions", None);
        }
    }
    write_graph(
        &b.g,
        &folder.join(format!("{}-detailed", topic.topic_file_name())),
    )
}

fn write_graph(g: &Graph, base: &Path) -> Result<()> {
    let svg = embed_images(&g.render_svg());
    std::fs::write(base.with_extension("svg"), &svg)?;
    if let Some(p) = png::svg_to_png(&svg) {
        std::fs::write(base.with_extension("png"), p)?;
    }
    Ok(())
}

/// EmbedImagesInSvg: (xlink:)href="<file>.png" → data URI.
fn embed_images(svg: &str) -> String {
    static RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r#"(xlink:href|href)="([^"]+\.png)""#).unwrap());
    RE.replace_all(svg, |c: &regex::Captures| match std::fs::read(&c[2]) {
        Ok(bytes) => format!("{}=\"data:image/png;base64,{}\"", &c[1], base64(&bytes)),
        Err(_) => c[0].to_string(),
    })
    .into_owned()
}

const CARD_END: &str = "</table>";
const WHITE_TABLE: &str =
    "<tr><td cellpadding=\"8\" bgcolor=\"white\"><table border=\"1\" cellpadding=\"4\">";

fn body_row(content: &str) -> String {
    format!("<tr><td cellpadding=\"8\" align=\"left\" bgcolor=\"white\">{content}</td></tr>")
}

fn format_variable(name: &str) -> String {
    format!("<font color=\"#0078d4\"><b>(x)</b></font> {}", encode(name))
}

fn strip_eq(s: String) -> String {
    match s.strip_prefix('=') {
        Some(r) => r.to_string(),
        None => s,
    }
}

impl Builder<'_> {
    fn icon_path(&self, name: &str) -> String {
        self.folder
            .join("Resources")
            .join(format!("{name}.png"))
            .to_string_lossy()
            .into_owned()
    }

    /// SvgDocument.Draw(20, 0) of the icon, saved to Resources/<name>.png.
    fn icon(&self, name: &str) {
        let path = self.folder.join("Resources").join(format!("{name}.png"));
        if path.exists() {
            return;
        }
        if let Some(p) = png::svg_to_png_width(&agent_icons::icon(name), 20) {
            let _ = std::fs::write(path, p);
        }
    }

    fn card_start(&self, action: &str, header: &str, icon: Option<&str>) -> String {
        let border = colour(action);
        let icon = icon.unwrap_or(action);
        format!(
            "<table border=\"0\" cellborder=\"0\" cellspacing=\"5\" cellpadding=\"0\" bgcolor=\"{border}\" style=\"rounded\">\
<tr><td bgcolor=\"{border}\" cellpadding=\"8\" align=\"left\">\
<table border=\"0\" cellspacing=\"0\" cellpadding=\"2\"><tr>\
<td width=\"20\"><img src=\"{}\" /></td>\
<td><font color=\"white\"><b>  {header}</b></font></td>\
<td>   </td>\
</tr></table></td></tr>",
            self.icon_path(icon)
        )
    }

    fn add_trigger(&mut self, t: &Y) -> usize {
        let kind = t.se("kind");
        let topic = self.topic;
        let n = self.g.node(
            None,
            &format!("Trigger {} ({})", topic.name, topic.topic_file_name()),
        );
        self.g.node_attr(n, "shape", "plain");
        self.icon("Trigger");
        let mut html = self.card_start("Trigger", &format!("Trigger - {}", topic.name), None);
        let simple = |text: &str| {
            body_row(&format!(
                "<table border=\"0\" cellpadding=\"4\"><tr><td>{text}</td></tr></table>"
            ))
        };
        match kind.as_str() {
            "OnRecognizedIntent" => {
                html += &simple("The agent chooses");
                html += &body_row("Describe what the topic does:");
                html += "<tr><td cellpadding=\"8\" bgcolor=\"white\"><table border=\"1\" cellpadding=\"4\"><tr><td>This tool can handle queries like these:<br/>";
                if let Some(q) = t.get("intent").and_then(|i| i.seq("triggerQueries")) {
                    html += &q
                        .iter()
                        .map(|x| x.to_string())
                        .collect::<Vec<_>>()
                        .join("<br/>");
                }
                html += "</td></tr></table></td></tr>";
            }
            "OnConversationStart" => html += &simple("When a conversation starts"),
            "OnEscalate" => {
                html += &simple("Talk to a representative");
                if let Some(q) = t.map("intent").and_then(|i| i.seq("triggerQueries")) {
                    html += "<tr><td cellpadding=\"8\" bgcolor=\"white\"><table border=\"1\" cellpadding=\"4\"><tr><td>";
                    html += &q
                        .iter()
                        .take(10)
                        .map(|x| x.to_string())
                        .collect::<Vec<_>>()
                        .join("<br/>");
                    if q.len() > 10 {
                        html += "<br/>... and more";
                    }
                    html += "</td></tr></table></td></tr>";
                }
            }
            "OnUnknownIntent" => html += &simple("Unknown / unmatched intent (Fallback)"),
            "OnRedirect" => html += &simple("Redirected from another topic"),
            "OnSystemRedirect" => html += &simple("System redirect"),
            "OnError" => html += &simple("When an error occurs"),
            "OnSignIn" => html += &simple("When sign-in is required"),
            "OnSelectIntent" => html += &simple("When multiple topics matched"),
            "OnActivity" => {
                html += &simple("When an activity is received");
                if let Some(ty) = t.s("type") {
                    html += &body_row(&format!("<b>Activity Type:</b> {}", encode(&ty)));
                }
                if let Some(c) = t.s("condition") {
                    html += &body_row("<b>Condition:</b>");
                    html += &format!(
                        "<tr><td cellpadding=\"8\" align=\"left\" bgcolor=\"white\">{}</td></tr>",
                        format_condition(&c)
                    );
                }
            }
            other => html += &simple(&encode(other)),
        }
        html += CARD_END;
        self.g.node_html_label(n, &html);
        n
    }

    fn bindings(title: &str, map: Option<&Y>) -> String {
        let Some(m) = map.and_then(|m| m.map("binding")).and_then(Y::as_map) else {
            return String::new();
        };
        let mut h = format!("{WHITE_TABLE}<tr><td><b>{title}:</b></td></tr>");
        for (k, v) in m {
            h += &format!(
                "<tr><td><b>{}:</b> {}</td></tr>",
                encode(&k.to_string()),
                format_variable(&v.to_string())
            );
        }
        h += "</table></td></tr>";
        h
    }

    /// addActionNodes: returns the last node of the sequence.
    fn add_actions(
        &mut self,
        yaml: &Y,
        mut prev: usize,
        key: &str,
        parent: Option<usize>,
    ) -> Option<usize> {
        let mut ret = None;
        let actions = yaml.seq(key)?;
        for action in actions {
            let kind = action.se("kind");
            let action_name = get_safe_name(&format!("{kind}{}", action.se("id")));
            let at = action_type(&kind);
            let mut node = None;
            let mut in_cluster = false;
            if at != "ConditionGroup" {
                let n = self.g.node(None, &action_name);
                self.g.node_attr(n, "shape", "plain");
                if let Some(p) = parent {
                    self.g.add_to_cluster(p, n);
                }
                ret = Some(n);
                node = Some(n);
            }
            let display = action
                .s("displayName")
                .map(|d| encode(&d))
                .unwrap_or_default();
            let or = |d: &str, fallback: &str| {
                if display.is_empty() {
                    fallback.to_string()
                } else {
                    d.to_string()
                }
            };
            self.icon(&at);
            let label: Option<String> = match at.as_str() {
                "AdaptiveCard" => {
                    let mut h = self.card_start(&at, &format!("Adaptive Card: {display}"), None);
                    match action.get("card") {
                        Some(c) => h += &render_adaptive_card(&c.to_string()),
                        None => h += &body_row("Adaptive Card definition not found"),
                    }
                    if let Some(b) = action
                        .map("output")
                        .and_then(|o| o.map("binding"))
                        .and_then(Y::as_map)
                    {
                        h += WHITE_TABLE;
                        h += "<tr><td><b>Output Binding:</b></td></tr>";
                        for (k, v) in b {
                            h += &format!(
                                "<tr><td><b>{k}:</b> {}</td></tr>",
                                format_variable(&v.to_string())
                            );
                        }
                        h += "</table></td></tr>";
                    }
                    Some(h + CARD_END)
                }
                "Question" => {
                    let mut h = self.card_start(&at, &format!("Question: {display}"), None);
                    if let Some(p) = action.s("prompt") {
                        h += WHITE_TABLE;
                        h += &format!("<tr><td>{}</td></tr>", multi_line(&encode(&p)));
                        h += "</table></td></tr>";
                    }
                    if let Some(e) = action.get("entity") {
                        h += &body_row(&format_entity(e));
                    }
                    if let Some(v) = action.s("variable") {
                        let v = if v.len() >= 5 && v[..5].eq_ignore_ascii_case("init:") {
                            v[5..].to_string()
                        } else {
                            v
                        };
                        h += &body_row(&format!(
                            "<b>Save user response as:</b><br/> {}",
                            format_variable(&v)
                        ));
                    }
                    if let Some(choices) = action.seq("choices") {
                        h += &body_row("<b>Choices:</b>");
                        h += WHITE_TABLE;
                        for choice in choices {
                            if choice.is_map() {
                                let mut text = choice.se("value");
                                if let Some(syn) = choice.seq("synonyms") {
                                    text += &format!(
                                        " (synonyms: {})",
                                        syn.iter()
                                            .map(|s| s.to_string())
                                            .collect::<Vec<_>>()
                                            .join(", ")
                                    );
                                }
                                h += &format!("<tr><td>{}</td></tr>", encode(&text));
                            } else {
                                h += &format!("<tr><td>{}</td></tr>", encode(&choice.to_string()));
                            }
                        }
                        h += "</table></td></tr>";
                    }
                    Some(h + CARD_END)
                }
                "ConditionGroup" => {
                    in_cluster = true;
                    let cl = self
                        .g
                        .subgraph_in(parent, &format!("cluster_{}", get_safe_name(&action_name)));
                    self.g.cluster_attr(cl, "style", "filled");
                    self.g.cluster_attr(cl, "fillcolor", fill_colour(&at));
                    self.g.cluster_attr(cl, "color", colour(&at));
                    self.g.cluster_attr(cl, "penwidth", "1");
                    let mut last_nodes = Vec::new();
                    if let Some(conds) = action.seq("conditions") {
                        for cond in conds {
                            let id = get_safe_name(&cond.se("id"));
                            let cn = self.g.node(None, &format!("conditionnode-{id}"));
                            self.g.node_attr(cn, "shape", "plain");
                            let h = self.card_start(&at, "Condition", None)
                                + &body_row(&format_condition(&cond.se("condition")))
                                + CARD_END;
                            self.g.node_html_label(cn, &h);
                            let e = self
                                .g
                                .edge(prev, cn, &format!("edge to conditionnode-{id}"));
                            self.g.edge_attr(e, "weight", "1");
                            self.g.add_to_cluster(cl, cn);
                            let last = self.add_actions(cond, cn, "actions", Some(cl));
                            last_nodes.push(last.unwrap_or(cn));
                        }
                    }
                    if action.get("elseActions").is_some() {
                        let en = self.g.node(None, &format!("elseactionsnode-{action_name}"));
                        self.g.node_attr(en, "shape", "plain");
                        let h = self.card_start(&at, "Condition", None)
                            + &body_row("All Other Conditions")
                            + CARD_END;
                        self.g.node_html_label(en, &h);
                        let e = self.g.edge(
                            prev,
                            en,
                            &format!("edge to elseactionsnode-{action_name}"),
                        );
                        self.g.edge_attr(e, "weight", "1");
                        self.g.add_to_cluster(cl, en);
                        let last = self.add_actions(action, en, "elseActions", Some(cl));
                        last_nodes.push(last.unwrap_or(en));
                    }
                    let exit = self.g.node(None, &format!("{action_name}_cluster_exit"));
                    for (k, v) in [
                        ("margin", "0"),
                        ("style", "invis"),
                        ("width", "0"),
                        ("height", "0"),
                        ("shape", "point"),
                    ] {
                        self.g.node_attr(exit, k, v);
                    }
                    self.g.add_to_cluster(cl, exit);
                    for last in last_nodes {
                        let name = self.g.nodes[last].name.clone();
                        let e = self.g.edge(last, exit, &format!("to_exit_{name}"));
                        self.g.edge_attr(e, "style", "invis");
                        self.g.edge_attr(e, "weight", "100");
                        self.g.edge_attr(e, "minlen", "1");
                    }
                    ret = Some(exit);
                    prev = exit;
                    None
                }
                "AIModel" => {
                    let mut h = self.card_start(&at, &or(&display, "Prompt"), None);
                    if let Some(id) = action.s("aIModelId") {
                        let label = match self.ai_model_name(&id) {
                            Some(n) => format!("<b>Prompt:</b> {}", encode(&n)),
                            None => format!("<b>AI Model ID:</b> {}", multi_line(&encode(&id))),
                        };
                        h += &body_row(&label);
                    }
                    h += &Self::bindings("Inputs", action.map("input"));
                    h += &Self::bindings("Outputs", action.map("output"));
                    Some(h + CARD_END)
                }
                "Message" => {
                    let mut text: Option<String> = None;
                    let mut content: Option<String> = None;
                    match action.get("activity") {
                        Some(a @ Y::Map(_)) => {
                            if let Some(seq) = a.seq("text") {
                                text = seq.first().map(|f| f.to_string());
                            } else if let Some(att) = a.seq("attachments") {
                                let mut c = String::new();
                                for at_ in att {
                                    if !at_.is_map() {
                                        continue;
                                    }
                                    let Some(k) = at_.s("kind") else { continue };
                                    match (k.as_str(), at_.get("cardContent")) {
                                        ("AdaptiveCardTemplate", Some(cc)) => {
                                            c += &render_adaptive_card(&cc.to_string())
                                        }
                                        _ => {
                                            c += &body_row(&format!("[Attachment: {}]", encode(&k)))
                                        }
                                    }
                                }
                                if !c.is_empty() {
                                    content = Some(c);
                                }
                            }
                        }
                        Some(Y::Scalar(s)) => text = Some(s.clone()),
                        _ => {}
                    }
                    let mut h = self.card_start(&at, "Message", None);
                    if let Some(t) = text {
                        h += &body_row(&get_safe_name(&t).replace('\n', "<br/>"));
                    } else if let Some(c) = content {
                        h += &c;
                    } else {
                        h += &body_row("(message content)");
                    }
                    Some(h + CARD_END)
                }
                "SetVariable" | "SetTextVariable" => {
                    let title = if at == "SetVariable" {
                        "Set Variable"
                    } else {
                        "Set Text Variable"
                    };
                    let mut h = self.card_start(&at, title, None);
                    h += &body_row(&format!(
                        "<table border=\"1\" cellpadding=\"4\"><tr><td>{}</td></tr></table>",
                        format_variable(&action.se("variable"))
                    ));
                    h += &body_row("To Value");
                    let v = strip_eq(action.se("value"));
                    h += &body_row(&format!(
                        "<table border=\"1\" cellpadding=\"4\"><tr><td>{}</td></tr></table>",
                        multi_line(&encode(&v))
                    ));
                    Some(h + CARD_END)
                }
                "CancelAllDialogs" => {
                    Some(self.card_start(&at, &or(&display, "End all topics"), None) + CARD_END)
                }
                "LogCustomTelemetry" => Some(
                    self.card_start(&at, &or(&display, "Log custom telemetry event"), None)
                        + CARD_END,
                ),
                "InvokeFlow" => {
                    let mut h =
                        self.card_start(&at, &or(&format!("Flow: {display}"), "Call a flow"), None);
                    if let Some(id) = action.s("flowId") {
                        let label = match self.ctx.flow_name_by_id(&id).filter(|n| !n.is_empty()) {
                            Some(n) => format!("<b>Flow: </b> {}", encode(&n)),
                            None => format!("<b>Flow ID: </b> {}", multi_line(&encode(&id))),
                        };
                        h += &body_row(&label);
                    }
                    h += &Self::bindings("Inputs", action.map("input"));
                    h += &Self::bindings("Outputs", action.map("output"));
                    Some(h + CARD_END)
                }
                "InvokeConnector" => {
                    let mut h = self.card_start(
                        &at,
                        &or(&format!("Connector: {display}"), "Call a connector"),
                        None,
                    );
                    if let Some(c) = action.s("connectionReference") {
                        h += &body_row(&format!("<b>Connection:</b> {}", multi_line(&encode(&c))));
                    }
                    Some(h + CARD_END)
                }
                "EndConversation" => {
                    Some(self.card_start(&at, &or(&display, "End conversation"), None) + CARD_END)
                }
                "EndDialog" => {
                    Some(self.card_start(&at, &or(&display, "End dialog"), None) + CARD_END)
                }
                "OAuthInput" => {
                    let title = action.s("title").unwrap_or_else(|| "Sign in".into());
                    let text = action.se("text");
                    let mut h = self.card_start(&at, &format!("Sign In: {}", encode(&title)), None);
                    if !text.is_empty() {
                        h += &body_row(&multi_line(&encode(&text)));
                    }
                    Some(h + CARD_END)
                }
                "SearchAndSummarize" => {
                    let mut h =
                        self.card_start(&at, &or(&display, "Search and summarize content"), None);
                    if let Some(v) = action.s("variable") {
                        h += &body_row(&format!("<b>Save to:</b> {}", format_variable(&v)));
                    }
                    Some(h + CARD_END)
                }
                "RedirectToTopic" => {
                    let mut h = self.card_start(
                        &at,
                        &or(&format!("Redirect: {display}"), "Redirect to topic"),
                        None,
                    );
                    if let Some(d) = action.s("dialog") {
                        h += &body_row(&format!(
                            "<table border=\"1\" cellpadding=\"4\"><tr><td><b>Target Topic:</b> {}</td></tr></table>",
                            encode(after_last_dot(&d))
                        ));
                    }
                    if let Some(id) = action.s("actionId") {
                        h += &body_row(&format!(
                            "<table border=\"1\" cellpadding=\"4\"><tr><td><b>Go to:</b> {}</td></tr></table>",
                            encode(&id)
                        ));
                    }
                    h += &Self::bindings("Inputs", action.map("input"));
                    h += &Self::bindings("Outputs", action.map("output"));
                    Some(h + CARD_END)
                }
                "ClearAllVariables" => {
                    let mut h = self.card_start(&at, &or(&display, "Clear all variables"), None);
                    if let Some(v) = action.s("variables") {
                        h += &body_row(&format!("<b>Scope:</b> {}", encode(&v)));
                    }
                    Some(h + CARD_END)
                }
                "CSATQuestion" => {
                    let mut h = self.card_start(&at, &or(&display, "Customer satisfaction"), None);
                    if let Some(v) = action.s("conversationOutcome") {
                        h += &body_row(&format!("<b>Conversation outcome:</b> {}", encode(&v)));
                    }
                    Some(h + CARD_END)
                }
                "HttpRequest" => {
                    let mut h = self.card_start(&at, &or(&display, "HTTP Request"), None);
                    if let Some(u) = action.s("url") {
                        h += &body_row(&format!(
                            "<b>URL:</b><br/>{}",
                            multi_line(&encode(&strip_eq(u)))
                        ));
                    }
                    if let Some(r) = action.s("response") {
                        h += &body_row(&format!("<b>Response:</b> {}", format_variable(&r)));
                    }
                    if let Some(props) = action
                        .map("responseSchema")
                        .and_then(|s| s.map("properties"))
                        .and_then(Y::as_map)
                    {
                        h += WHITE_TABLE;
                        h += "<tr><td><b>Response Schema:</b></td></tr>";
                        for (k, v) in props {
                            h += &format!(
                                "<tr><td>{}: {}</td></tr>",
                                encode(&k.to_string()),
                                encode(&v.to_string())
                            );
                        }
                        h += "</table></td></tr>";
                    }
                    Some(h + CARD_END)
                }
                "EditTable" => {
                    let mut h = self.card_start(&at, &or(&display, "Edit table"), None);
                    if let Some(c) = action.s("changeType") {
                        h += &body_row(&format!("<b>Change type:</b> {}", encode(&c)));
                    }
                    if let Some(c) = action.s("itemsVariable") {
                        h += &body_row(&format!("<b>Table:</b> {}", format_variable(&c)));
                    }
                    match action.get("value") {
                        Some(Y::Map(m)) => {
                            h += "<tr><td cellpadding=\"8\" bgcolor=\"white\"><table border=\"1\" cellpadding=\"4\"><tr><td colspan=\"2\"><b>Value:</b></td></tr>";
                            for (k, v) in m {
                                h += &format!(
                                    "<tr><td><b>{}:</b></td><td>{}</td></tr>",
                                    encode(&k.to_string()),
                                    format_variable(&v.to_string())
                                );
                            }
                            h += "</table></td></tr>";
                        }
                        Some(v) => {
                            h += &body_row(&format!(
                                "<b>Value:</b><br/>{}",
                                multi_line(&encode(&strip_eq(v.to_string())))
                            ));
                        }
                        None => {}
                    }
                    Some(h + CARD_END)
                }
                "ReplaceDialog" => {
                    let mut h = self.card_start(
                        &at,
                        &or(&format!("Replace: {display}"), "Replace dialog"),
                        None,
                    );
                    if let Some(d) = action.s("dialog") {
                        h += &body_row(&format!(
                            "<table border=\"1\" cellpadding=\"4\"><tr><td><b>Target Topic:</b> {}</td></tr></table>",
                            encode(after_last_dot(&d))
                        ));
                    }
                    Some(h + CARD_END)
                }
                "ParseValue" => {
                    let mut h = self.card_start(&at, &or(&display, "Parse value"), None);
                    if let Some(v) = action.s("variable") {
                        h += &body_row(&format!("<b>Variable:</b> {}", format_variable(&v)));
                    }
                    if let Some(v) = action.s("value") {
                        h += &body_row(&format!(
                            "<b>Value:</b> {}",
                            multi_line(&encode(&strip_eq(v)))
                        ));
                    }
                    if let Some(props) = action
                        .map("valueType")
                        .and_then(|s| s.map("properties"))
                        .and_then(Y::as_map)
                    {
                        h += WHITE_TABLE;
                        h += "<tr><td><b>Schema Properties:</b></td></tr>";
                        for (k, v) in props {
                            h += &format!(
                                "<tr><td>{}: {}</td></tr>",
                                encode(&k.to_string()),
                                format_schema_type(v)
                            );
                        }
                        h += "</table></td></tr>";
                    }
                    Some(h + CARD_END)
                }
                _ => {
                    if let Some(n) = node {
                        self.g.node_attr(n, "label", &get_safe_name(&action_name));
                    }
                    None
                }
            };
            if let (Some(n), Some(l)) = (node, label) {
                self.g.node_html_label(n, &l);
            }
            if !in_cluster && let Some(n) = node {
                self.g.edge(prev, n, &action_name);
                prev = n;
            }
        }
        ret
    }

    fn ai_model_name(&self, id: &str) -> Option<String> {
        if id.is_empty() {
            return None;
        }
        let id = id.trim_matches(['{', '}']);
        let m = self
            .agent
            .ai_models
            .iter()
            .find(|m| m.id().trim_matches(['{', '}']).eq_ignore_ascii_case(id))?;
        let name = m.localized_name();
        let name = if name.is_empty() { m.name() } else { name };
        (!name.is_empty()).then_some(name)
    }
}

fn after_last_dot(s: &str) -> &str {
    match s.rfind('.') {
        Some(i) => &s[i + 1..],
        None => s,
    }
}

fn format_schema_type(v: &Y) -> String {
    if let Y::Scalar(s) = v {
        return encode(s);
    }
    if v.is_map() {
        let m = v.map("type").unwrap_or(v);
        let mut parts = Vec::new();
        if let Some(k) = m.s("kind").filter(|k| !k.is_empty()) {
            parts.push(format!("<b>{}</b>", encode(&k)));
        }
        if let Some(props) = m.map("properties").and_then(Y::as_map) {
            let names: Vec<String> = props
                .iter()
                .map(|(k, c)| format!("{}: {}", encode(&k.to_string()), format_schema_type(c)))
                .collect();
            if !names.is_empty() {
                parts.push(format!("{{ {} }}", names.join(", ")));
            }
        }
        if !parts.is_empty() {
            return parts.join(" ");
        }
    }
    encode(&v.to_string())
}

fn format_entity(e: &Y) -> String {
    if e.is_map() {
        let kind = e.s("kind");
        let entity_id = e.s("entityId");
        if let Some(id) = entity_id.filter(|i| !i.is_empty()) {
            let display = match id.rfind('.') {
                Some(i) if i < id.len() - 1 => &id[i + 1..],
                _ => id.as_str(),
            };
            let mut r = format!("<b>Identify:</b> {}", encode(display));
            if let Some(k) = kind.as_deref().filter(|k| !k.is_empty()) {
                r += &format!(
                    " <font point-size=\"9\">({})</font>",
                    encode(&k.replace("EntityReference", ""))
                );
            }
            return r;
        }
        if kind.as_deref() == Some("EmbeddedEntity")
            && let Some(def) = e.map("definition")
        {
            let label = match def.s("kind").filter(|k| !k.is_empty()) {
                Some(k) => k.replace("Entity", ""),
                None => "Embedded".into(),
            };
            let mut r = format!(
                "<b>Identify:</b> {} <font point-size=\"9\">(Embedded)</font>",
                encode(&label)
            );
            if let Some(items) = def.seq("items") {
                let names: Vec<String> = items
                    .iter()
                    .filter(|i| i.is_map())
                    .filter_map(|i| i.s("displayName"))
                    .map(|d| encode(&d))
                    .collect();
                if !names.is_empty() {
                    r += &format!("<br/>{}", names.join(", "));
                }
            }
            return r;
        }
        if let Some(k) = kind.filter(|k| !k.is_empty()) {
            let mut r = format!("<b>Identify:</b> {}", encode(&k.replace("Entity", "")));
            if let Some(items) = e.s("items") {
                r += &format!(
                    "<br/><font point-size=\"9\">Items: {}</font>",
                    format_variable(&strip_eq(items))
                );
            }
            return r;
        }
    }
    let text = e.to_string();
    if let Some(t) = text.strip_suffix("PrebuiltEntity") {
        return format!(
            "<b>Identify:</b> {} <font point-size=\"9\">(Prebuilt)</font>",
            encode(t)
        );
    }
    format!("<b>Identify:</b> {}", encode(&text))
}

fn format_condition(cond: &str) -> String {
    static OR: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s*\|\|\s*").unwrap());
    static AND: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\s*&&\s*").unwrap());
    let cond = match cond.strip_prefix('=') {
        Some(r) => r.trim().to_string(),
        None => cond.to_string(),
    };
    for (re, word) in [(&OR, "Or"), (&AND, "And")] {
        let parts: Vec<&str> = re.split(&cond).collect();
        if parts.len() > 1 {
            let mut h = String::from("<table border=\"0\" cellpadding=\"3\">");
            for (i, p) in parts.iter().enumerate() {
                if i > 0 {
                    h += &format!("<tr><td><b>{word}</b></td></tr>");
                }
                h += &format!(
                    "<tr><td><table border=\"1\" cellpadding=\"4\"><tr><td>{}</td></tr></table></td></tr>",
                    format_single_condition(p.trim())
                );
            }
            h += "</table>";
            return h;
        }
    }
    format!(
        "<table border=\"1\" cellpadding=\"4\"><tr><td>{}</td></tr></table>",
        format_single_condition(&cond)
    )
}

fn format_single_condition(c: &str) -> String {
    static RE: LazyLock<Regex> =
        LazyLock::new(|| Regex::new(r"(?s)^(.+?)\s*(<>|!=|>=|<=|=|>|<)\s*(.+)$").unwrap());
    let c = c.trim();
    if let Some(m) = RE.captures(c) {
        let op = match &m[2] {
            "=" => "is equal to",
            "<>" | "!=" => "is not equal to",
            ">" => "is greater than",
            "<" => "is less than",
            ">=" => "is greater than or equal to",
            "<=" => "is less than or equal to",
            o => o,
        };
        return format!(
            "{}<br/><b><i>{}</i></b><br/>{}",
            format_variable(m[1].trim()),
            encode(op),
            encode(m[3].trim())
        );
    }
    multi_line(&encode(c))
}

/// generateMultiLineText: break at about 65 characters, not inside an
/// HTML entity.
fn multi_line(text: &str) -> String {
    const MAX: usize = 65;
    let mut out = String::new();
    let mut line = 0usize;
    for w in text.split(' ') {
        let mut word: Vec<char> = w.chars().collect();
        while word.len() > MAX {
            if line > 0 {
                out += "<br/>";
                line = 0;
            }
            let mut brk = MAX;
            if let Some(amp) = word[..MAX].iter().rposition(|&c| c == '&')
                && let Some(semi) = word[amp..].iter().position(|&c| c == ';').map(|p| p + amp)
                && semi >= brk
            {
                brk = if amp > 0 { amp } else { semi + 1 };
            }
            if brk == 0 {
                brk = MAX;
            }
            out.extend(&word[..brk]);
            out += "<br/>";
            word.drain(..brk);
        }
        if line + word.len() + 1 >= MAX && line > 0 {
            out += "<br/>";
            line = 0;
        }
        out.extend(&word);
        out.push(' ');
        line += word.len() + 1;
    }
    out
}

// ---------------------------------------------------------------------------
// Adaptive cards
// ---------------------------------------------------------------------------

/// JToken.ToString(): strings as they are, other values as JSON.
fn jstr(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        Value::Bool(b) => if *b { "True" } else { "False" }.into(),
        Value::Number(n) => n.to_string(),
        other => serde_json::to_string_pretty(other).unwrap_or_default(),
    }
}

fn get<'v>(o: &'v Map<String, Value>, key: &str) -> Option<&'v Value> {
    o.get(key)
}

fn gs(o: &Map<String, Value>, key: &str) -> Option<String> {
    get(o, key).map(jstr)
}

fn gb(o: &Map<String, Value>, key: &str) -> bool {
    match get(o, key) {
        Some(Value::Bool(b)) => *b,
        Some(Value::String(s)) => s.eq_ignore_ascii_case("true"),
        _ => false,
    }
}

fn y_to_json(y: &Y) -> Value {
    match y {
        Y::Scalar(s) => Value::String(s.clone()),
        Y::Seq(v) => Value::Array(v.iter().map(y_to_json).collect()),
        Y::Map(m) => Value::Object(
            m.iter()
                .map(|(k, v)| (k.to_string(), y_to_json(v)))
                .collect(),
        ),
    }
}

fn truncate_2000(s: &str) -> String {
    if s.encode_utf16().count() > 2000 {
        let u: Vec<u16> = s.encode_utf16().take(2000).collect();
        format!("{}\n...", String::from_utf16_lossy(&u))
    } else {
        s.to_string()
    }
}

fn parse_object(s: &str) -> Option<Map<String, Value>> {
    match serde_json::from_str::<Value>(s) {
        Ok(Value::Object(o)) => Some(o),
        _ => None,
    }
}

fn render_adaptive_card(source: &str) -> String {
    let json = source.strip_prefix('=').unwrap_or(source);
    let card = parse_object(json)
        .or_else(|| parse_object(&sanitize_power_fx_json(json)))
        .or_else(|| match yaml::load(json).map(|y| y_to_json(&y)) {
            Some(Value::Object(o)) => Some(o),
            _ => None,
        });
    let Some(card) = card else {
        return body_row(&multi_line(&encode(&truncate_2000(json))));
    };
    let mut rows = Vec::new();
    if let Some(Value::Array(body)) = get(&card, "body") {
        for e in body {
            let h = render_element(e.as_object());
            if !h.is_empty() {
                rows.push(format!("<tr><td>{h}</td></tr>"));
            }
        }
    }
    if let Some(Value::Array(actions)) = get(&card, "actions") {
        let mut has = false;
        for a in actions {
            let h = render_card_action(a.as_object());
            if !h.is_empty() {
                if !has {
                    rows.push("<tr><td> </td></tr>".into());
                    has = true;
                }
                rows.push(format!("<tr><td>{h}</td></tr>"));
            }
        }
    }
    if rows.is_empty() {
        return body_row("(empty card)");
    }
    format!("{WHITE_TABLE}{}</table></td></tr>", rows.concat())
}

fn render_element(e: Option<&Map<String, Value>>) -> String {
    let Some(e) = e else { return String::new() };
    let ty = gs(e, "type").unwrap_or_default();
    match ty.as_str() {
        "TextBlock" => {
            let mut t = multi_line(&encode(&gs(e, "text").unwrap_or_default()));
            if gs(e, "weight").as_deref() == Some("Bolder") {
                t = format!("<b>{t}</b>");
            }
            if gb(e, "isSubtle") {
                t = format!("<i>{t}</i>");
            }
            t
        }
        "Input.Text" => {
            let placeholder = gs(e, "placeholder").unwrap_or_default();
            let label = gs(e, "label").unwrap_or_default();
            let req = if gb(e, "isRequired") {
                "<font color=\"red\"> *</font>"
            } else {
                ""
            };
            let mut h = String::from("<table border=\"0\" cellpadding=\"2\">");
            if !label.is_empty() {
                h += &format!("<tr><td>{}{req}</td></tr>", multi_line(&encode(&label)));
            }
            if !placeholder.is_empty() {
                h += &format!(
                    "<tr><td><table border=\"1\" cellpadding=\"4\" color=\"#cccccc\"><tr><td><font color=\"#999999\">{}</font></td></tr></table></td></tr>",
                    multi_line(&encode(&placeholder))
                );
            }
            h += "</table>";
            h
        }
        "Input.ChoiceSet" => {
            let label = gs(e, "label").unwrap_or_default();
            let ind = if gb(e, "isMultiSelect") { "[ ]" } else { "( )" };
            let choices = match get(e, "choices") {
                Some(Value::Array(c)) => c
                    .iter()
                    .map(|ch| {
                        let title = ch.get("title").map(jstr).unwrap_or_default();
                        format!("  {ind} {}", encode(&title))
                    })
                    .collect::<Vec<_>>()
                    .join("<br/>"),
                _ => String::new(),
            };
            let req = if gb(e, "isRequired") {
                "<font color=\"red\"> *</font>"
            } else {
                ""
            };
            let sel = if label.is_empty() {
                String::new()
            } else {
                format!("{}{req}", multi_line(&encode(&label)))
            };
            format!("{sel}<br/>{choices}")
        }
        "Input.Date" | "Input.Number" => {
            let id = gs(e, "id").unwrap_or_default();
            let label = gs(e, "label").unwrap_or_default();
            let min = gs(e, "min").unwrap_or_default();
            let max = gs(e, "max").unwrap_or_default();
            let cons = if !min.is_empty() || !max.is_empty() {
                format!("<br/>Range: {min} to {max}")
            } else {
                String::new()
            };
            let what = if ty == "Input.Date" { "Date" } else { "Number" };
            format!("<b>{what} Input:</b> {label} (ID: {id}){cons}")
        }
        "Input.Toggle" => {
            let id = gs(e, "id").unwrap_or_default();
            let title = gs(e, "title").unwrap_or_default();
            let on = gs(e, "valueOn").unwrap_or_else(|| "true".into());
            let off = gs(e, "valueOff").unwrap_or_else(|| "false".into());
            format!("<b>Toggle:</b> {title} (ID: {id})<br/>Values: {off}/{on}")
        }
        "Container" => render_container(e),
        "ColumnSet" => {
            if let Some(Value::Array(cols)) = get(e, "columns") {
                let mut col_html = Vec::new();
                for col in cols {
                    let Some(co) = col.as_object() else { continue };
                    let mut cells = Vec::new();
                    if let Some(Value::Array(items)) = co.get("items") {
                        for i in items {
                            let h = render_element(i.as_object());
                            if !h.is_empty() {
                                cells.push(format!("<tr><td>{h}</td></tr>"));
                            }
                        }
                    }
                    let content = if cells.is_empty() {
                        "(empty)".to_string()
                    } else {
                        format!(
                            "<table border=\"0\" cellpadding=\"1\">{}</table>",
                            cells.concat()
                        )
                    };
                    col_html.push(format!(
                        "<td cellpadding=\"4\" valign=\"top\">{content}</td>"
                    ));
                }
                if !col_html.is_empty() {
                    return format!(
                        "<table border=\"0\" cellpadding=\"2\"><tr>{}</tr></table>",
                        col_html.concat()
                    );
                }
            }
            "<b>Column Set</b> (empty)".into()
        }
        "Image" => {
            let url = gs(e, "url").unwrap_or_default();
            let alt = gs(e, "altText").unwrap_or_default();
            let label = if alt.is_empty() {
                "Image".into()
            } else {
                encode(&alt)
            };
            let hint = if url.is_empty() {
                String::new()
            } else {
                let u: Vec<u16> = url.encode_utf16().collect();
                let d = if u.len() > 50 {
                    format!("{}...", String::from_utf16_lossy(&u[..50]))
                } else {
                    url.clone()
                };
                format!("<br/>{}", encode(&d))
            };
            format!("[img] <b>{label}</b>{hint}")
        }
        "FactSet" => match get(e, "facts") {
            Some(Value::Array(facts)) => facts
                .iter()
                .map(|f| {
                    let t = f.get("title").map(jstr).unwrap_or_default();
                    let v = f.get("value").map(jstr).unwrap_or_default();
                    format!("<b>{}</b> {}", encode(&t), multi_line(&encode(&v)))
                })
                .collect::<Vec<_>>()
                .join("<br/>"),
            _ => "<b>Fact Set</b> with 0 fact(s)".into(),
        },
        "ActionSet" => {
            if let Some(Value::Array(actions)) = get(e, "actions") {
                let b: Vec<String> = actions
                    .iter()
                    .map(|a| render_card_action(a.as_object()))
                    .filter(|h| !h.is_empty())
                    .map(|h| format!("<tr><td>{h}</td></tr>"))
                    .collect();
                if !b.is_empty() {
                    return format!(
                        "<table border=\"0\" cellpadding=\"2\">{}</table>",
                        b.concat()
                    );
                }
            }
            "<b>Action Set</b> (empty)".into()
        }
        other => format!("<i>Element: {}(not supported yet)</i>", encode(other)),
    }
}

fn render_container(e: &Map<String, Value>) -> String {
    match get(e, "items") {
        Some(Value::Array(items)) => {
            let rows: Vec<String> = items
                .iter()
                .map(|i| render_element(i.as_object()))
                .filter(|h| !h.is_empty())
                .map(|h| format!("<tr><td>{h}</td></tr>"))
                .collect();
            if rows.is_empty() {
                "(empty container)".into()
            } else {
                format!(
                    "<table border=\"0\" cellpadding=\"2\">{}</table>",
                    rows.concat()
                )
            }
        }
        Some(tok) if !tok.is_null() => {
            let expr = jstr(tok);
            let mut rows = Vec::new();
            match (expr.find('{'), expr.rfind('}')) {
                (Some(s), Some(e_)) if e_ > s => {
                    let prefix = expr[..s].trim();
                    if !prefix.is_empty() {
                        rows.push(format!(
                            "<tr><td><i>{}</i></td></tr>",
                            multi_line(&encode(prefix))
                        ));
                    }
                    let tpl = &expr[s..=e_];
                    let obj =
                        parse_object(tpl).or_else(|| parse_object(&sanitize_power_fx_json(tpl)));
                    if let Some(o) = obj {
                        let r = render_element(Some(&o));
                        if !r.is_empty() {
                            rows.push(format!(
                                "<tr><td><table border=\"1\" cellpadding=\"4\" color=\"#cccccc\"><tr><td>{r}</td></tr></table></td></tr>"
                            ));
                        }
                    }
                }
                _ => rows.push(format!(
                    "<tr><td><i>{}</i></td></tr>",
                    multi_line(&encode(&expr))
                )),
            }
            format!(
                "<table border=\"0\" cellpadding=\"2\">{}</table>",
                rows.concat()
            )
        }
        _ => "(empty container)".into(),
    }
}

fn render_card_action(a: Option<&Map<String, Value>>) -> String {
    let Some(a) = a else { return String::new() };
    let title = gs(a, "title").unwrap_or_else(|| "Action".into());
    format!(
        "<table border=\"1\" cellpadding=\"4\" bgcolor=\"#f3f2f1\"><tr><td>{}</td></tr></table>",
        encode(&title)
    )
}

// ---------------------------------------------------------------------------
// SanitizePowerFxJson: turn a Power Fx record (as used in adaptive cards)
// into JSON.
// ---------------------------------------------------------------------------

fn is_letter(c: char) -> bool {
    c.is_alphabetic()
}
fn is_letter_or_digit(c: char) -> bool {
    c.is_alphanumeric()
}

fn escape_json(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
        .replace('\t', "\\t")
}

fn followed_by_colon(s: &[char], pos: usize) -> bool {
    let mut j = pos;
    while j < s.len() && (is_letter_or_digit(s[j]) || s[j] == '_' || s[j] == '$') {
        j += 1;
    }
    while j < s.len() && (s[j] == ' ' || s[j] == '\t') {
        j += 1;
    }
    j < s.len() && s[j] == ':'
}

fn consume_expr(s: &[char], mut pos: usize) -> usize {
    let mut depth = 0;
    let mut in_str = false;
    while pos < s.len() {
        let c = s[pos];
        if in_str {
            if c == '\\' && pos + 1 < s.len() {
                pos += 2;
                continue;
            }
            if c == '"' {
                in_str = false;
            }
            pos += 1;
            continue;
        }
        match c {
            '"' => {
                in_str = true;
                pos += 1;
            }
            '(' => {
                depth += 1;
                pos += 1;
            }
            ')' => {
                if depth > 0 {
                    depth -= 1;
                    pos += 1;
                } else {
                    break;
                }
                if depth == 0 {
                    break;
                }
            }
            ',' | '}' | ']' | '\n' | '\r' if depth == 0 => break,
            _ => pos += 1,
        }
    }
    pos
}

fn push_str_char(sb: &mut String, s: &[char], i: &mut usize) {
    if s[*i] == '\\' && *i + 1 < s.len() {
        sb.push(s[*i]);
        sb.push(s[*i + 1]);
        *i += 2;
    } else {
        match s[*i] {
            '\n' => sb.push_str("\\n"),
            '\r' => sb.push_str("\\r"),
            '\t' => sb.push_str("\\t"),
            c => sb.push(c),
        }
        *i += 1;
    }
}

pub fn sanitize_power_fx_json(input: &str) -> String {
    let s: Vec<char> = input.chars().collect();
    let mut sb = String::with_capacity(input.len() * 2);
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        if c == '"' {
            sb.push(c);
            i += 1;
            while i < s.len() && s[i] != '"' {
                push_str_char(&mut sb, &s, &mut i);
            }
            if i < s.len() {
                let mut j = i + 1;
                while j < s.len() && (s[j] == ' ' || s[j] == '\t') {
                    j += 1;
                }
                if j < s.len() && s[j] == '&' {
                    j += 1;
                    while j < s.len() && matches!(s[j], ' ' | '\t' | '\n' | '\r') {
                        j += 1;
                    }
                    while j < s.len() {
                        if s[j] == '"' {
                            j += 1;
                            while j < s.len() && s[j] != '"' {
                                push_str_char(&mut sb, &s, &mut j);
                            }
                            if j < s.len() {
                                j += 1;
                            }
                        } else {
                            let start = j;
                            j = consume_expr(&s, j);
                            let expr: String =
                                s[start..j].iter().collect::<String>().trim().to_string();
                            sb.push_str(&format!(" {{{}}}", expr.replace('"', "\\\"")));
                        }
                        let mut k = j;
                        while k < s.len() && (s[k] == ' ' || s[k] == '\t') {
                            k += 1;
                        }
                        if k < s.len() && s[k] == '&' {
                            k += 1;
                            while k < s.len() && (s[k] == ' ' || s[k] == '\t') {
                                k += 1;
                            }
                            j = k;
                        } else {
                            break;
                        }
                    }
                    sb.push('"');
                    i = j;
                    continue;
                }
                sb.push(s[i]);
                i += 1;
            }
        } else if c == '\'' {
            sb.push('"');
            i += 1;
            while i < s.len() && s[i] != '\'' {
                if s[i] == '"' {
                    sb.push_str("\\\"");
                    i += 1;
                } else if s[i] == '\\' && i + 1 < s.len() {
                    sb.push(s[i]);
                    sb.push(s[i + 1]);
                    i += 2;
                } else if s[i] == '\n' {
                    sb.push_str("\\n");
                    i += 1;
                } else if s[i] == '\r' {
                    sb.push_str("\\r");
                    i += 1;
                } else {
                    sb.push(s[i]);
                    i += 1;
                }
            }
            if i < s.len() {
                i += 1;
            }
            sb.push('"');
        } else if is_letter(c) || c == '_' || c == '$' {
            if followed_by_colon(&s, i) {
                sb.push('"');
                while i < s.len() && (is_letter_or_digit(s[i]) || s[i] == '_' || s[i] == '$') {
                    sb.push(s[i]);
                    i += 1;
                }
                sb.push('"');
            } else {
                let mut j = i;
                while j < s.len() && (is_letter_or_digit(s[j]) || s[j] == '_') {
                    j += 1;
                }
                let ident: String = s[i..j].iter().collect();
                if ident == "true" || ident == "false" || ident == "null" {
                    sb.push_str(&ident);
                    i = j;
                } else {
                    let end = consume_expr(&s, i);
                    let expr: String = s[i..end].iter().collect::<String>().trim().to_string();
                    sb.push('"');
                    sb.push_str(&escape_json(&expr));
                    sb.push('"');
                    i = end;
                }
            }
        } else {
            sb.push(c);
            i += 1;
        }
    }
    sb
}

// ---------------------------------------------------------------------------
// Topic data flow graph
// ---------------------------------------------------------------------------

const SYSTEM_TOPICS: [&str; 12] = [
    "Greeting",
    "Goodbye",
    "ThankYou",
    "Fallback",
    "MultipleTopicsMatched",
    "Escalate",
    "OnError",
    "ResetConversation",
    "StartOver",
    "Signin",
    "ConversationStart",
    "Search",
];

/// SecurityElement.Escape
fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// BuildTopicDataFlowGraph: topic-dataflow.svg/.png in the agent folder
/// (only when topics call other topics).
pub fn build_topic_data_flow_graph(
    agent: &Agent,
    calls: &[TopicCallInfo],
    folder: &Path,
) -> Result<()> {
    if calls.is_empty() {
        return Ok(());
    }
    let mut g = Graph::new(
        true,
        &format!("TopicDataFlow_{}", get_safe_name(&agent.name)),
    );
    g.graph_attr("rankdir", "LR");
    g.graph_attr("fontname", "helvetica");
    g.graph_attr("nodesep", "0.8");
    g.graph_attr("ranksep", "1.2");
    g.node_default("shape", "plain");
    g.node_default("fontname", "helvetica");
    g.edge_default("fontname", "helvetica");
    g.edge_default("fontsize", "9");
    let involved = |schema: &str| {
        calls.iter().any(|c| {
            c.source_topic_schema_name.eq_ignore_ascii_case(schema)
                || c.target_topic_schema_name.eq_ignore_ascii_case(schema)
        })
    };
    let mut node_map: Vec<(String, usize)> = Vec::new();
    let find = |m: &Vec<(String, usize)>, k: &str| {
        m.iter()
            .find(|(s, _)| s.eq_ignore_ascii_case(k))
            .map(|(_, n)| *n)
    };
    for topic in agent.topics() {
        if !involved(&topic.schema_name) {
            continue;
        }
        let n = g.node(None, &get_safe_name(&topic.schema_name));
        match node_map
            .iter_mut()
            .find(|(s, _)| s.eq_ignore_ascii_case(&topic.schema_name))
        {
            Some(e) => e.1 = n,
            None => node_map.push((topic.schema_name.clone(), n)),
        }
        let trigger = topic.trigger_type_for_topic();
        let inputs = topic.input_type_properties();
        let outputs = topic.output_type_properties();
        let file = topic.topic_file_name();
        let system = SYSTEM_TOPICS.iter().any(|s| s.eq_ignore_ascii_case(&file));
        let (header, fill) = if system {
            ("#999999", "#f0f0f0")
        } else {
            ("#0078d4", "#e7f3ff")
        };
        let mut sb = String::from(
            "<TABLE BORDER=\"0\" CELLBORDER=\"1\" CELLSPACING=\"0\" CELLPADDING=\"4\">",
        );
        sb += &format!(
            "<TR><TD COLSPAN=\"2\" BGCOLOR=\"{header}\" ALIGN=\"CENTER\"><FONT COLOR=\"white\"><B>{}</B></FONT></TD></TR>",
            xml_escape(&topic.name)
        );
        sb += &format!(
            "<TR><TD COLSPAN=\"2\" BGCOLOR=\"{fill}\" ALIGN=\"CENTER\"><FONT POINT-SIZE=\"9\">{}</FONT></TD></TR>",
            xml_escape(&trigger)
        );
        let rows = inputs.len().max(outputs.len());
        if rows > 0 {
            sb += "<TR><TD BGCOLOR=\"#f5f5f5\" ALIGN=\"CENTER\"><FONT POINT-SIZE=\"8\"><B>Inputs</B></FONT></TD><TD BGCOLOR=\"#f5f5f5\" ALIGN=\"CENTER\"><FONT POINT-SIZE=\"8\"><B>Outputs</B></FONT></TD></TR>";
            for i in 0..rows {
                sb += "<TR>";
                for list in [&inputs, &outputs] {
                    match list.get(i) {
                        Some(p) => {
                            sb += &format!(
                                "<TD ALIGN=\"LEFT\"><FONT POINT-SIZE=\"8\">{}: {}</FONT></TD>",
                                xml_escape(&p.name),
                                xml_escape(&p.kind)
                            )
                        }
                        None => sb += "<TD></TD>",
                    }
                }
                sb += "</TR>";
            }
        }
        sb += "</TABLE>";
        g.node_html_label(n, &sb);
    }
    for call in calls {
        if find(&node_map, &call.target_topic_schema_name).is_none() {
            let n = g.node(None, &get_safe_name(&call.target_topic_schema_name));
            node_map.push((call.target_topic_schema_name.clone(), n));
            g.node_html_label(
                n,
                &format!(
                    "<TABLE BORDER=\"0\" CELLBORDER=\"1\" CELLSPACING=\"0\" CELLPADDING=\"4\"><TR><TD BGCOLOR=\"#cccccc\" ALIGN=\"CENTER\"><FONT COLOR=\"white\"><B>{}</B></FONT></TD></TR></TABLE>",
                    xml_escape(&call.target_topic_name)
                ),
            );
        }
    }
    for call in calls {
        let (Some(src), Some(tgt)) = (
            find(&node_map, &call.source_topic_schema_name),
            find(&node_map, &call.target_topic_schema_name),
        ) else {
            continue;
        };
        let e = g.edge(
            src,
            tgt,
            &format!(
                "{}->{}_{}",
                call.source_topic_schema_name, call.target_topic_schema_name, call.call_kind
            ),
        );
        if !call.input_bindings.is_empty() {
            let label = call
                .input_bindings
                .iter()
                .map(|(k, _)| k.as_str())
                .collect::<Vec<_>>()
                .join("\n");
            g.edge_attr(e, "label", &label);
        }
        if call.call_kind == "ReplaceDialog" {
            g.edge_attr(e, "style", "dashed");
            g.edge_attr(e, "color", "#0077ff");
        } else {
            g.edge_attr(e, "color", "#333333");
        }
    }
    write_graph(&g, &folder.join("topic-dataflow"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multi_line_breaks_long_text() {
        let t = "a ".repeat(40);
        assert!(multi_line(&t).contains("<br/>"));
        let long = "x".repeat(70);
        assert_eq!(
            multi_line(&long),
            format!("{}<br/>{} ", "x".repeat(65), "x".repeat(5))
        );
    }

    #[test]
    fn conditions_are_readable() {
        let h = format_condition("=Topic.Age >= 18 && Topic.Name <> \"\"");
        assert!(h.contains("<b>And</b>"));
        assert!(h.contains("is greater than or equal to"));
        assert!(h.contains("is not equal to"));
    }

    #[test]
    fn power_fx_record_becomes_json() {
        let s =
            sanitize_power_fx_json("{type: 'TextBlock', text: \"Hi \" & Topic.Name, wrap: true}");
        let v: Value = serde_json::from_str(&s).unwrap();
        assert_eq!(v["type"], "TextBlock");
        assert_eq!(v["text"], "Hi  {Topic.Name}");
        assert_eq!(v["wrap"], true);
    }
}
