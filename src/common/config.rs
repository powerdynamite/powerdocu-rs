//! Port of PowerDocu.Common/ConfigHelper.cs and OutputFormatHelper.cs.
//! Field names match the JSON keys of PowerDocu's `powerdocu.config.json`,
//! so an existing config file can be loaded as is.

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::path::Path;

pub mod output_format {
    pub const WORD: &str = "Word";
    pub const MARKDOWN: &str = "Markdown";
    pub const HTML: &str = "HTML";
    pub const ALL: &str = "All";
}

pub mod flow_action_sort_order {
    pub const BY_NAME: &str = "By name";
    pub const BY_ORDER: &str = "By order of appearance";
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
#[allow(non_snake_case)]
pub struct Config {
    pub outputFormat: String,
    pub documentChangesOnlyCanvasApps: bool,
    pub documentDefaultValuesCanvasApps: bool,
    pub flowActionSortOrder: String,
    pub wordTemplate: Option<String>,
    pub documentSampleData: bool,
    pub documentSolution: bool,
    pub documentFlows: bool,
    pub documentAgents: bool,
    pub documentModelDrivenApps: bool,
    pub documentBusinessProcessFlows: bool,
    pub documentDesktopFlows: bool,
    pub documentClassicWorkflows: bool,
    pub documentDataflows: bool,
    pub documentApps: bool,
    pub documentAppProperties: bool,
    pub documentAppVariables: bool,
    pub documentAppDataSources: bool,
    pub documentAppResources: bool,
    pub documentAppControls: bool,
    pub documentDefaultColumns: bool,
    pub addTableOfContents: bool,
    pub showAllComponentsInGraph: bool,
    pub checkForUpdatesOnLaunch: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            outputFormat: output_format::ALL.into(),
            documentChangesOnlyCanvasApps: true,
            documentDefaultValuesCanvasApps: true,
            flowActionSortOrder: flow_action_sort_order::BY_NAME.into(),
            wordTemplate: None,
            documentSampleData: false,
            documentSolution: true,
            documentFlows: true,
            documentAgents: true,
            documentModelDrivenApps: true,
            documentBusinessProcessFlows: true,
            documentDesktopFlows: true,
            documentClassicWorkflows: true,
            documentDataflows: false,
            documentApps: true,
            documentAppProperties: true,
            documentAppVariables: true,
            documentAppDataSources: true,
            documentAppResources: true,
            documentAppControls: true,
            documentDefaultColumns: false,
            addTableOfContents: false,
            showAllComponentsInGraph: true,
            checkForUpdatesOnLaunch: true,
        }
    }
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(path)
            .with_context(|| format!("cannot read {}", path.display()))?;
        Ok(serde_json::from_str(text.trim_start_matches('\u{feff}'))?)
    }

    pub fn word(&self) -> bool {
        self.outputFormat == output_format::WORD || self.outputFormat == output_format::ALL
    }
    pub fn markdown(&self) -> bool {
        self.outputFormat == output_format::MARKDOWN || self.outputFormat == output_format::ALL
    }
    pub fn html(&self) -> bool {
        self.outputFormat == output_format::HTML || self.outputFormat == output_format::ALL
    }
}
