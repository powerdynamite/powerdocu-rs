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
    component_graph, dataverse_graph, flow, flow_graph, solution, webresources,
};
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
    Ok(Context {
        config,
        full_documentation: full,
        solution: Some(solution),
        flows,
        apps: Vec::new(),
        app_modules: Vec::new(),
        agents: Vec::new(),
        business_process_flows: Vec::new(),
        dataflows: Vec::new(),
    })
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
                if config.markdown() {
                    flow::write_markdown(&content)?;
                }
                if config.html() {
                    flow::write_html(&content)?;
                }
            }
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
            eprintln!("Word output is not available yet in powerdocu-rs. Markdown and HTML are.");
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
    }
}
