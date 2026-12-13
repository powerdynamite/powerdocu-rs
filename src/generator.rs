//! Port of SolutionDocumentationGenerator.cs: parse everything in a
//! solution package, then write the documentation.

use std::path::{Path, PathBuf};
use std::time::Instant;

use anyhow::Result;

use crate::common::charset::get_safe_name;
use crate::common::config::Config;
use crate::common::source::{SolutionFiles, bytes_to_string};
use crate::context::Context;
use crate::documenters::{
    agent, ai_model, app, bpf, classic_workflow, component_graph, dataflow, dataverse_graph,
    desktop_flow, flow, flow_graph, mda, solution, webresources,
};
use crate::entities::app::{App, parse_msapp};
use crate::entities::flow::FlowType;
use crate::entities::flow::{ModernFlowType, parse_flow};
use crate::entities::solution::parse_solution;

pub struct RunOptions {
    pub full_documentation: bool,
    pub hide_publisher_contact: bool,
}

/// Folder for one package: `<output>/<safe name>` or `<input dir>/Solution <safe name>`.
pub fn solution_base_path(input: &Path, output: Option<&Path>) -> PathBuf {
    let stem = input
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_default();
    let safe = get_safe_name(&stem);
    match output {
        Some(o) => o.join(safe),
        None => input
            .parent()
            .unwrap_or(Path::new("."))
            .join(format!("Solution {safe}")),
    }
}

pub fn parse(files: &SolutionFiles, config: Config, full: bool) -> Result<Context> {
    let solution = parse_solution(files)?;
    let mut flows = Vec::new();
    for (name, data) in files.find("workflows/", ".json") {
        let file = name.rsplit('/').next().unwrap_or(name);
        if let Some(mut f) = parse_flow(&bytes_to_string(data), file) {
            if let Some(c) = solution.customizations.as_ref()
                && !f.id.is_empty()
            {
                f.modern_flow_type = ModernFlowType::from_i32(c.modern_flow_type_by_id(&f.id));
            }
            flows.push(f);
        }
    }
    let mut apps = Vec::new();
    for (name, data) in files.find("", ".msapp") {
        match parse_msapp(data) {
            Ok(a) => apps.push(a),
            Err(e) => eprintln!("Could not parse the app {name}: {e}"),
        }
    }
    let app_modules = match solution.customizations.as_ref() {
        Some(c) if config.documentModelDrivenApps => {
            crate::entities::app_module::parse_app_modules(&c.xml)
        }
        _ => Vec::new(),
    };
    let mut business_process_flows = match solution.customizations.as_ref() {
        Some(c) if config.documentBusinessProcessFlows => crate::entities::bpf::parse_bpfs(&c.xml),
        _ => Vec::new(),
    };
    crate::entities::bpf::attach_xaml(&mut business_process_flows, &solution.workflow_xaml_files);
    let desktop_flows = match solution.customizations.as_ref() {
        Some(c) if config.documentDesktopFlows => {
            crate::entities::desktop_flow::parse_desktop_flows(&c.xml)
        }
        _ => Vec::new(),
    };
    // PowerDocu reads classic workflows (and, inside the same block, dataflows)
    // only when documentClassicWorkflows is set.
    let mut classic_workflows = Vec::new();
    let mut dataflows = Vec::new();
    if let Some(c) = solution.customizations.as_ref()
        && config.documentClassicWorkflows
    {
        classic_workflows = crate::entities::classic_workflow::parse_classic_workflows(&c.xml);
        crate::entities::classic_workflow::attach_xaml(
            &mut classic_workflows,
            &solution.workflow_xaml_files,
        );
        if config.documentDataflows {
            dataflows = crate::entities::dataflow::parse_dataflows(&c.xml);
        }
    }
    // AgentDocumentationGenerator.ParseAgents (always, as in PowerDocu)
    let agents = crate::entities::agent::parse_agents(
        files,
        solution.customizations.as_ref(),
        solution
            .customizations
            .as_ref()
            .map(|c| {
                let mut v: Vec<crate::documenters::ai_model::AiModel> = c
                    .ai_model_nodes()
                    .into_iter()
                    .map(|xml| crate::documenters::ai_model::AiModel { xml })
                    .collect();
                v.sort_by(|a, b| {
                    crate::entities::table::culture_cmp(&a.localized_name(), &b.localized_name())
                });
                v
            })
            .unwrap_or_default(),
    );
    let mut ctx = Context {
        config,
        full_documentation: full,
        solution: Some(solution),
        flows,
        apps,
        app_modules,
        agents,
        business_process_flows,
        dataflows,
        classic_workflows,
        desktop_flows,
    };
    // EnrichCustomActivityMetadata
    let mut wfs = std::mem::take(&mut ctx.classic_workflows);
    let root = ctx
        .solution
        .as_ref()
        .and_then(|s| s.customizations.as_ref())
        .map(|c| c.xml);
    for wf in wfs.iter_mut() {
        crate::entities::classic_workflow::enrich::enrich_steps(&ctx, root.as_ref(), &mut wf.steps);
    }
    ctx.classic_workflows = wfs;
    Ok(ctx)
}

/// AppDocumentationGenerator.GenerateOutput: the screen navigation graph is
/// always made; the pages only with full documentation.
pub fn document_apps(ctx: &Context, base: &Path) -> Result<()> {
    if !ctx.config.documentApps {
        return Ok(());
    }
    for a in &ctx.apps {
        let folder = app::app_folder(base, &a.name);
        if let Err(e) = app::build_screen_navigation(a, &folder) {
            eprintln!(
                "Could not create the screen navigation graph for {}: {e}",
                a.name
            );
        }
        if ctx.full_documentation {
            let content = app::Content::new(ctx, a, base);
            if ctx.config.word() {
                crate::word::app::write(&content)?;
            }
            if ctx.config.markdown() {
                app::write_markdown(&content)?;
            }
            if ctx.config.html() {
                app::write_html(&content)?;
            }
        }
    }
    Ok(())
}

/// Documentation for a standalone .msapp file (no solution context).
pub fn generate_msapp(
    input: &Path,
    output: Option<&Path>,
    config: &Config,
    opts: &RunOptions,
) -> Result<App> {
    let bytes = std::fs::read(input)?;
    let a = parse_msapp(&bytes)?;
    // ParseApps: outputPath/<file name without extension>, else the input folder.
    let base = match output {
        Some(o) => o.join(
            input
                .file_stem()
                .map(|s| s.to_string_lossy().into_owned())
                .unwrap_or_default(),
        ),
        None => input.parent().unwrap_or(Path::new(".")).to_path_buf(),
    };
    let ctx = Context {
        config: config.clone(),
        full_documentation: opts.full_documentation,
        solution: None,
        flows: Vec::new(),
        apps: vec![a],
        app_modules: Vec::new(),
        agents: Vec::new(),
        business_process_flows: Vec::new(),
        dataflows: Vec::new(),
        classic_workflows: Vec::new(),
        desktop_flows: Vec::new(),
    };
    document_apps(&ctx, &base)?;
    Ok(ctx.apps.into_iter().next().unwrap())
}

pub struct Summary {
    pub name: String,
    pub version: String,
    pub folder: PathBuf,
    pub tables: usize,
    pub flows: usize,
    pub components: usize,
}

pub fn generate(
    input: &Path,
    output: Option<&Path>,
    config: &Config,
    opts: &RunOptions,
) -> Result<Summary> {
    let start = Instant::now();
    let files = SolutionFiles::open(input)?;
    let ctx = parse(&files, config.clone(), opts.full_documentation)?;
    let folder = solution_base_path(input, output);
    let s = ctx.solution.as_ref().unwrap();

    // FlowDocumentationGenerator.GenerateOutput
    if config.documentFlows {
        for f in ctx
            .flows
            .iter()
            .filter(|f| matches!(f.flow_type, FlowType::CloudFlow | FlowType::Unknown))
        {
            let content = flow::Content::new(&ctx, f, &folder);
            if let Err(e) = flow_graph::build(f, &content.folder) {
                eprintln!("Could not create the graphs for flow {}: {e}", f.name);
            }
            if opts.full_documentation {
                if config.word() {
                    crate::word::flow::write(&content)?;
                }
                if config.markdown() {
                    flow::write_markdown(&content)?;
                }
                if config.html() {
                    flow::write_html(&content)?;
                }
            }
        }
    }

    // AppDocumentationGenerator.GenerateOutput
    document_apps(&ctx, &folder)?;

    // AgentDocumentationGenerator.GenerateOutput
    if config.documentAgents {
        for a in &ctx.agents {
            agent::write(&ctx, a, &folder, opts.full_documentation)?;
        }
    }

    // AIModelDocumentationGenerator.GenerateOutput
    if config.documentSolution && opts.full_documentation {
        for m in ai_model::ai_models(&ctx) {
            if config.word() {
                crate::word::ai_model::write(&ctx, &m, &folder)?;
            }
            ai_model::write(&ctx, &m, &folder)?;
        }
    }

    // BPFDocumentationGenerator.GenerateOutput
    if config.documentBusinessProcessFlows && opts.full_documentation {
        for b in &ctx.business_process_flows {
            if config.word() {
                crate::word::bpf::write(&ctx, b, &folder)?;
            }
            bpf::write(&ctx, b, &folder)?;
        }
    }

    // DesktopFlowDocumentationGenerator.GenerateOutput
    if config.documentDesktopFlows && opts.full_documentation {
        for d in &ctx.desktop_flows {
            desktop_flow::write(&ctx, d, &folder)?;
            if config.word() {
                crate::word::desktop_flow::write(&ctx, d, &folder)?;
            }
        }
    }

    // ClassicWorkflowDocumentationGenerator.GenerateOutput
    if config.documentClassicWorkflows && opts.full_documentation {
        for w in &ctx.classic_workflows {
            classic_workflow::write(&classic_workflow::Content::new(&ctx, w, &folder))?;
        }
    }

    // DataflowDocumentationGenerator.GenerateOutput
    if config.documentDataflows && opts.full_documentation {
        for d in &ctx.dataflows {
            if config.word() {
                crate::word::dataflow::write(&ctx, d, &folder)?;
            }
            dataflow::write(&ctx, d, &folder)?;
        }
    }

    // AppModuleDocumentationGenerator.GenerateOutput (inside the solution step)
    if config.documentSolution && config.documentModelDrivenApps && opts.full_documentation {
        for m in &ctx.app_modules {
            mda::write(&mda::Content::new(&ctx, m, &folder))?;
        }
    }

    if config.documentSolution && opts.full_documentation {
        std::fs::create_dir_all(&folder)?;
        if let Err(e) = dataverse_graph::build(&ctx, &folder) {
            eprintln!("Could not create the Dataverse graph: {e}");
        }
        if let Err(e) = component_graph::build(&ctx, &folder) {
            eprintln!("Could not create the solution component graph: {e}");
        }
        let sopts = solution::Options {
            document_default_columns: config.documentDefaultColumns,
            hide_publisher_contact: opts.hide_publisher_contact,
        };
        if config.word() {
            crate::word::solution::write(&ctx, &folder, &sopts)?;
            crate::word::webresources::write(&ctx, &folder)?;
        }
        if config.markdown() {
            solution::write(&ctx, &folder, false, &sopts)?;
            webresources::write(&ctx, &folder, false)?;
        }
        if config.html() {
            solution::write(&ctx, &folder, true, &sopts)?;
            webresources::write(&ctx, &folder, true)?;
        }
    }
    let summary = Summary {
        name: s.unique_name.clone(),
        version: s.version.clone(),
        folder,
        tables: ctx.tables().len(),
        flows: ctx.flows.len(),
        components: s.components.len(),
    };
    eprintln!(
        "Documentation for {} done in {:.1?}",
        summary.name,
        start.elapsed()
    );
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(zip: &str, format: &str) -> PathBuf {
        let out =
            std::env::temp_dir().join(format!("powerdocu-rs-test-{}-{format}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        let input = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(zip);
        let config = Config {
            outputFormat: format.into(),
            ..Config::default()
        };
        let opts = RunOptions {
            full_documentation: true,
            hide_publisher_contact: true,
        };
        let s = generate(&input, Some(&out), &config, &opts).unwrap();
        s.folder
    }

    #[test]
    fn leave_request_all_outputs() {
        let dir = run("leave-request.zip", "All");
        for f in [
            "solution-LeaveRequestTemplateDataverse.md",
            "solution-LeaveRequestTemplateDataverse.html",
            "style.css",
            "dataverse.svg",
            "dataverse.png",
            "solution-components.svg",
            "solution-components.png",
            ".order",
        ] {
            assert!(dir.join(f).exists(), "{f} is missing");
        }
        let md =
            std::fs::read_to_string(dir.join("solution-LeaveRequestTemplateDataverse.md")).unwrap();
        assert!(md.starts_with("# LeaveRequestTemplateDataverse\n"));
        assert!(md.contains("## Statistics"));
        assert!(md.contains("#### Table Relationships"));
        assert!(md.contains("![Dataverse Table Relationships](dataverse.svg)"));
        let html = std::fs::read_to_string(dir.join("solution-LeaveRequestTemplateDataverse.html"))
            .unwrap();
        assert!(html.contains("<h2 id=\"publisher-details\">Publisher Details</h2>"));
        assert!(html.contains("<div class=\"nav-title\">LeaveRequestTemplateDataverse</div>"));
        let svg = std::fs::read_to_string(dir.join("dataverse.svg")).unwrap();
        assert!(svg.contains("Leave Requests (ad_LeaveRequests)"));
    }

    fn docx_body(path: &Path) -> String {
        use std::io::Read;
        let f = std::fs::File::open(path).unwrap_or_else(|_| panic!("{path:?} is missing"));
        let mut z = zip::ZipArchive::new(f).unwrap();
        let mut s = String::new();
        z.by_name("word/document.xml")
            .unwrap()
            .read_to_string(&mut s)
            .unwrap();
        assert!(z.by_name("[Content_Types].xml").is_ok());
        assert!(z.by_name("word/styles.xml").is_ok());
        s
    }

    #[test]
    fn word_documentation() {
        let dir = run("leave-request.zip", "Word");
        assert!(
            !dir.join("solution-LeaveRequestTemplateDataverse.md")
                .exists()
        );
        let sol = docx_body(&dir.join("Solution - LeaveRequestTemplateDataverse.docx"));
        assert!(sol.contains("<w:t>Statistics</w:t>"));
        assert!(sol.contains("Table Relationships"));
        assert!(sol.contains("Solution Component Dependencies"));
        let mda =
            docx_body(&dir.join("MDADoc Leave Request Management/Leave Request Management.docx"));
        assert!(mda.contains("Leave Request Management"));
        let app = dir.join("AppDoc Leave Request Template - Dataverse");
        let main = docx_body(&app.join("Leave Request Template - Dataverse.docx"));
        assert!(main.contains("App Statistics") || main.contains("Statistics"));
        let screen =
            docx_body(&app.join("Leave Request Template - Dataverse - Landing Screen.docx"));
        assert!(screen.contains("Landing"));
    }

    #[test]
    fn markdown_only_writes_no_html() {
        let dir = run("ContosoSchool.zip", "Markdown");
        assert!(dir.join("solution-ContosoSchool.md").exists());
        assert!(!dir.join("solution-ContosoSchool.html").exists());
        assert!(dir.join("Dataverse").is_dir());
    }

    #[test]
    fn flow_documentation() {
        let dir = run("ContosoSchool.zip", "HTML");
        let f = dir.join("FlowDoc CreateTemplate");
        for name in [
            "index-CreateTemplate.html",
            "connections-CreateTemplate.html",
            "variables-CreateTemplate.html",
            "triggersactions-CreateTemplate.html",
            "actions/Trigger.html",
            "actions/Switch.html",
            "actions/style.css",
            "flow.svg",
            "flow.png",
            "flow-detailed.svg",
            "flow-detailed.png",
        ] {
            assert!(f.join(name).exists(), "{name} is missing");
        }
        let sw = std::fs::read_to_string(f.join("actions/Switch.html")).unwrap();
        assert!(sw.contains("<h3>Switch Actions</h3>"));
        assert!(sw.contains("<td>Email</td><td><a href=\"ScopeEmail.html\">ScopeEmail</a></td>"));
        let vars = std::fs::read_to_string(f.join("variables-CreateTemplate.html")).unwrap();
        assert!(vars.contains("<h3>EmailText</h3>"));
        let solution = std::fs::read_to_string(dir.join("solution-ContosoSchool.html")).unwrap();
        assert!(solution.contains("FlowDoc CreateTemplate/index-CreateTemplate.html"));

        // Canvas app
        let a = dir.join("AppDoc Contoso School");
        for name in [
            "index-Contoso-School.html",
            "appdetails-Contoso-School.html",
            "variables-Contoso-School.html",
            "datasources-Contoso-School.html",
            "datasource-Parents-Contoso-School.html",
            "resources-Contoso-School.html",
            "controls-Contoso-School.html",
            "screen-Start-Screen-Contoso-School.html",
            "resources/screen.png",
            "ScreenNavigation.svg",
            "ScreenNavigation.png",
        ] {
            assert!(a.join(name).exists(), "{name} is missing");
        }
        let start =
            std::fs::read_to_string(a.join("screen-Start-Screen-Contoso-School.html")).unwrap();
        assert!(start.contains("<h2 id=\"start-screen\">Start Screen</h2>"));
        assert!(start.contains("class=\"color-swatch\""));
        assert!(solution.contains("AppDoc Contoso School/index-Contoso-School.html"));
        let comp = std::fs::read_to_string(dir.join("solution-components.svg")).unwrap();
        assert!(comp.contains("Contoso School"));
    }

    #[test]
    fn process_documentation() {
        let out =
            std::env::temp_dir().join(format!("powerdocu-rs-test-{}-proc", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        let input =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/process-samples.zip");
        let config = Config {
            outputFormat: "All".into(),
            documentDataflows: true,
            ..Config::default()
        };
        let opts = RunOptions {
            full_documentation: true,
            hide_publisher_contact: true,
        };
        let dir = generate(&input, Some(&out), &config, &opts).unwrap().folder;

        let w = dir.join("WorkflowDoc Key account check");
        for name in [
            "index-Key-account-check.md",
            "triggersactions-Key-account-check.md",
            "workflow-Key-account-check.html",
            "triggersactions-Key-account-check.html",
            "actions/Trigger.html",
            "actions/Check credit limit.html",
            "actions/Mark as key account.html",
            "workflow.svg",
            "workflow.png",
        ] {
            assert!(w.join(name).exists(), "{name} is missing");
        }
        let ta = std::fs::read_to_string(w.join("triggersactions-Key-account-check.md")).unwrap();
        assert!(ta.contains("**Otherwise (Default):**"));
        let check = std::fs::read_to_string(w.join("actions/Check credit limit.html")).unwrap();
        assert!(check.contains(">If</h3>"));

        let d = dir.join("DesktopFlowDoc Invoice reader");
        for name in [
            "desktopflow-Invoice-reader.md",
            "desktopflow-Invoice-reader.html",
            "desktopflow-detailed.svg",
            "desktopflow-subflow-Cleanup-detailed.svg",
        ] {
            assert!(d.join(name).exists(), "{name} is missing");
        }
        let md = std::fs::read_to_string(d.join("desktopflow-Invoice-reader.md")).unwrap();
        assert!(
            md.contains(
                "| 2   | Excel     | Excel.LaunchExcel.LaunchAndOpenUnderExistingProcess |"
            )
        );

        let f = dir.join("DataflowDoc Load accounts");
        let html = std::fs::read_to_string(f.join("dataflow-Load-accounts.html")).unwrap();
        assert!(html.contains("<td>Created</td><td>01/20/2025 04:25:09</td>"));
        let solution = std::fs::read_to_string(dir.join("solution-ProcessSamples.md")).unwrap();
        assert!(solution.contains("DataflowDoc%20Load%20accounts/dataflow-Load-accounts.md"));
        let _ = std::fs::remove_dir_all(&out);
    }

    #[test]
    fn agent_documentation() {
        let out =
            std::env::temp_dir().join(format!("powerdocu-rs-test-{}-agent", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        let input = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/varify-bot.zip");
        let config = Config {
            outputFormat: "All".into(),
            ..Config::default()
        };
        let opts = RunOptions {
            full_documentation: true,
            hide_publisher_contact: true,
        };
        let dir = generate(&input, Some(&out), &config, &opts).unwrap().folder;
        let a = dir.join("AgentDoc VARify Bot");
        for name in [
            "index-VARify-Bot.md",
            "index-VARify-Bot.html",
            "tools-VARify-Bot.md",
            "topics-VARify-Bot.html",
            "settings-VARify-Bot.md",
            "agentlogo-VARify-Bot.png",
            "topic-dataflow.svg",
            "Topics/topic-FavouriteTeam-VARify-Bot.md",
            "Topics/FavouriteTeam-detailed.svg",
            "Topics/FavouriteTeam-detailed.png",
            "Topics/Resources/Trigger.png",
        ] {
            assert!(a.join(name).exists(), "{name} is missing");
        }
        let tools = std::fs::read_to_string(a.join("tools-VARify-Bot.md")).unwrap();
        assert!(
            tools.contains(
                "| Get fixtures         | Connector | VARify Bot   | By agent | On      |"
            )
        );
        assert!(tools.contains("##### OpenAPI Definition"));
        let html = std::fs::read_to_string(a.join("tools-VARify-Bot.html")).unwrap();
        assert!(html.contains("<h3 id=\"get-fixtures\">Get fixtures</h3>"));
        let svg = std::fs::read_to_string(a.join("Topics/FavouriteTeam-detailed.svg")).unwrap();
        assert!(
            !svg.contains("Resources/Trigger.png\""),
            "icons are embedded"
        );
        let _ = std::fs::remove_dir_all(&out);
    }
}
