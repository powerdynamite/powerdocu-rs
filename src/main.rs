//! powerdocu-rs: a Rust port of PowerDocu (https://github.com/modery/PowerDocu,
//! MIT license, by Rene Modery). Same command-line options as PowerDocu's CLI.

// Parts of the model are used by later stages of the port.
#![allow(dead_code, clippy::enum_variant_names)]

mod assets;
mod assets_icons;
mod common;
mod context;
mod doc;
mod documenters;
mod docx;
mod entities;
mod generator;
mod graph;
mod word;

use std::path::PathBuf;

use anyhow::{Result, bail};
use clap::{ArgAction, Parser};

use common::config::{Config, output_format};

fn flag(v: Option<bool>) -> bool {
    v.unwrap_or(true)
}

/// Generate documentation for Power Platform solutions. Same options as PowerDocu's command line.
#[derive(Parser)]
#[command(version, about, disable_help_flag = true)]
struct Cli {
    /// Solution .zip file(s) or unpacked solution folder(s)
    inputs: Vec<PathBuf>,

    /// Semicolon delimited list of paths of items to document
    #[arg(short = 'q', long = "itemsToDocument", value_delimiter = ';')]
    items: Vec<PathBuf>,

    /// Destination to write documentation to. Will default to path of item if blank
    #[arg(short = 'o', long = "outputPath")]
    output: Option<PathBuf>,

    /// Format document as Markdown
    #[arg(short = 'm', long = "markDown")]
    markdown: bool,

    /// Format document as Word
    #[arg(short = 'w', long = "word")]
    word: bool,

    /// Format document as HTML
    #[arg(short = 'h', long = "html")]
    html: bool,

    /// Create full set of documentation (true) or images only (false)
    #[arg(short = 'f', long = "fullDocumentation")]
    full: bool,

    /// Document changes only or all properties
    #[arg(short = 'c', long = "changesOnly")]
    changes_only: bool,

    /// Document Canvas App Default values
    #[arg(short = 'd', long = "defaultValues")]
    default_values: bool,

    /// Document Sample Datasources
    #[arg(short = 'e', long = "sampledatasources")]
    sample_data: bool,

    /// Sort flows by name
    #[arg(short = 's', long = "sortFlowsByName")]
    sort_flows_by_name: bool,

    /// Path to a word template to use when generating a word document
    #[arg(short = 't', long = "wordTemplate")]
    word_template: Option<String>,

    /// Document the solution
    #[arg(short = 'l', long = "documentSolution", num_args = 0..=1, default_missing_value = "true")]
    document_solution: Option<bool>,
    /// Document flows
    #[arg(short = 'p', long = "documentFlows", num_args = 0..=1, default_missing_value = "true")]
    document_flows: Option<bool>,
    /// Document apps
    #[arg(short = 'a', long = "documentApps", num_args = 0..=1, default_missing_value = "true")]
    document_apps: Option<bool>,
    /// Document app properties
    #[arg(short = 'b', long = "documentAppProperties", num_args = 0..=1, default_missing_value = "true")]
    document_app_properties: Option<bool>,
    /// Document app variables
    #[arg(short = 'v', long = "documentAppVariables", num_args = 0..=1, default_missing_value = "true")]
    document_app_variables: Option<bool>,
    /// Document app data sources
    #[arg(short = 'x', long = "documentAppDataSources", num_args = 0..=1, default_missing_value = "true")]
    document_app_data_sources: Option<bool>,
    /// Document app resources
    #[arg(short = 'r', long = "documentAppResources", num_args = 0..=1, default_missing_value = "true")]
    document_app_resources: Option<bool>,
    /// Document app controls
    #[arg(short = 'g', long = "documentAppControls", num_args = 0..=1, default_missing_value = "true")]
    document_app_controls: Option<bool>,
    /// Document default Dataverse table columns
    #[arg(short = 'j', long = "documentDefaultColumns")]
    document_default_columns: bool,
    /// Add a Table of Contents to generated Word documents
    #[arg(short = 'n', long = "addTableOfContents")]
    add_toc: bool,
    /// Show all solution components in the relationship graph, including isolated ones
    #[arg(long = "showAllComponentsInGraph", num_args = 0..=1, default_missing_value = "true")]
    show_all_components: Option<bool>,
    /// Document Model-Driven Apps
    #[arg(short = 'k', long = "documentModelDrivenApps", num_args = 0..=1, default_missing_value = "true")]
    document_mda: Option<bool>,
    /// Document Business Process Flows
    #[arg(short = 'u', long = "documentBusinessProcessFlows", num_args = 0..=1, default_missing_value = "true")]
    document_bpf: Option<bool>,
    /// Document Classic Workflows
    #[arg(short = 'y', long = "documentClassicWorkflows", num_args = 0..=1, default_missing_value = "true")]
    document_classic: Option<bool>,
    /// Document Dataflows
    #[arg(long = "documentDataflows", num_args = 0..=1, default_missing_value = "true")]
    document_dataflows: Option<bool>,

    /// Read the settings from a PowerDocu config file (powerdocu.config.json). Command-line options are not used then.
    #[arg(long = "config")]
    config: Option<PathBuf>,

    /// Leave publisher e-mail and addresses out of the documentation (powerdocu-rs only)
    #[arg(long = "noPublisherContact")]
    no_publisher_contact: bool,

    /// Print help
    #[arg(long = "help", action = ArgAction::Help)]
    help: Option<bool>,
}

impl Cli {
    /// CommandLineOptions.FileFormat
    fn file_format(&self) -> &'static str {
        match (self.markdown, self.word, self.html) {
            (true, true, true) => output_format::ALL,
            (true, false, false) => output_format::MARKDOWN,
            (false, false, true) => output_format::HTML,
            (false, true, false) => output_format::WORD,
            (true, false, true) | (true, true, false) | (false, true, true) => output_format::ALL,
            _ => output_format::WORD,
        }
    }

    fn to_config(&self) -> Config {
        Config {
            outputFormat: self.file_format().into(),
            documentChangesOnlyCanvasApps: self.changes_only,
            documentDefaultValuesCanvasApps: self.default_values,
            documentSampleData: self.sample_data,
            flowActionSortOrder: if self.sort_flows_by_name {
                common::config::flow_action_sort_order::BY_NAME.into()
            } else {
                common::config::flow_action_sort_order::BY_ORDER.into()
            },
            wordTemplate: self.word_template.clone(),
            documentSolution: flag(self.document_solution),
            documentFlows: flag(self.document_flows),
            documentApps: flag(self.document_apps),
            documentAppProperties: flag(self.document_app_properties),
            documentAppVariables: flag(self.document_app_variables),
            documentAppDataSources: flag(self.document_app_data_sources),
            documentAppResources: flag(self.document_app_resources),
            documentAppControls: flag(self.document_app_controls),
            documentDefaultColumns: self.document_default_columns,
            addTableOfContents: self.add_toc,
            showAllComponentsInGraph: flag(self.show_all_components),
            documentModelDrivenApps: flag(self.document_mda),
            documentBusinessProcessFlows: flag(self.document_bpf),
            documentClassicWorkflows: flag(self.document_classic),
            documentDataflows: flag(self.document_dataflows),
            ..Config::default()
        }
    }
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let config = match &cli.config {
        Some(p) => Config::load(p)?,
        None => cli.to_config(),
    };
    let mut items: Vec<PathBuf> = cli.items.clone();
    items.extend(cli.inputs.iter().cloned());
    if items.is_empty() {
        bail!("No items to generate documentation on");
    }
    let opts = generator::RunOptions {
        full_documentation: cli.full || cli.config.is_some(),
        hide_publisher_contact: cli.no_publisher_contact,
    };
    for item in &items {
        if !item.exists() {
            eprintln!("{} not found. Skipping.", item.display());
            continue;
        }
        let ext = item
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if item.is_file() && ext == "msapp" {
            let a = generator::generate_msapp(item, cli.output.as_deref(), &config, &opts)?;
            println!(
                "{} -> canvas app documented ({} screens)",
                a.name,
                a.top
                    .iter()
                    .filter(|&&c| a.controls[c].kind == "screen")
                    .count()
            );
            continue;
        }
        if item.is_file() && ext != "zip" {
            eprintln!(
                "{}: no valid file, valid files are .zip (or an unpacked solution folder)",
                item.display()
            );
            continue;
        }
        let s = generator::generate(item, cli.output.as_deref(), &config, &opts)?;
        println!(
            "{} {} -> {} ({} components, {} tables, {} flows)",
            s.name,
            s.version,
            s.folder.display(),
            s.components,
            s.tables,
            s.flows
        );
    }
    Ok(())
}
