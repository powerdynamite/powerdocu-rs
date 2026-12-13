# powerdocu-rs

A Rust port of **[PowerDocu](https://github.com/modery/PowerDocu)** by Rene Modery: generate documentation for Microsoft Power Platform solutions.

All credit for the original tool, its parsing logic and its document structure goes to PowerDocu (MIT license). This port keeps the same output layout, the same command-line options and the same config file, and runs as one small binary on Windows, macOS and Linux without the .NET runtime.

> **Status:** the port was done in stages. All 7 stages (solution documentation, cloud flows, canvas apps, model-driven apps, process components, Copilot Studio agents, Word output and a browser app) are complete. See [Port status](#port-status).

## Why a Rust port?

- **One small binary**, no .NET runtime. Runs on Windows, macOS and Linux, and in CI pipelines.
- **Fast.** A solution with 6 tables and its diagrams takes approximately 0.1 s.
- **Browser version planned.** The same Rust code will run as WebAssembly in a web page, so the files stay on your computer.

## Browser app

The [`web`](web) folder is a browser version of powerdocu-rs. It is the same program, compiled to WebAssembly. Drop a solution file on the page, select the formats, and the documentation is made in the browser. The file is not uploaded. You can look at the HTML pages on the page and download all files as a .zip file. Build it with `./web/build.sh`.

## Use

The options are the same as PowerDocu's command line:

```sh
# Markdown and HTML, full documentation
powerdocu-rs -q MySolution_1_0_0_1.zip -o docs -m -h -f

# Several solutions (semicolon separated, as in PowerDocu)
powerdocu-rs -q "Core.zip;Integrations.zip" -o docs -m -f

# Use the settings of a PowerDocu config file (powerdocu.config.json)
powerdocu-rs MySolution.zip -o docs --config powerdocu.config.json

# An unpacked solution folder (pac solution unpack) also works
powerdocu-rs ./src -o docs -m -h -f

# A canvas app file (.msapp) without a solution
powerdocu-rs MyApp.msapp -o docs -m -h -f
```

| Option | Meaning |
|---|---|
| `-q, --itemsToDocument` | Semicolon delimited list of items to document (paths can also be given without `-q`) |
| `-o, --outputPath` | Output folder. Default: `Solution <name>` next to the input file |
| `-m`, `-h`, `-w` | Markdown, HTML, Word. All three or two of them: all formats. None: Word (as PowerDocu) |
| `-f, --fullDocumentation` | Create the full documentation (without it, PowerDocu makes images only) |
| `-c, --changesonly`, `-d, --defaultvalues`, `-e, --sampledatasources` | Canvas apps: only changed properties, show default values, document sample data sources |
| `-j, --documentDefaultColumns` | Also document the default Dataverse columns |
| `--showAllComponentsInGraph [true\|false]` | Show isolated components in the component graph (default true) |
| `-l -p -a -b -v -x -r -g -k -u -y --documentDataflows` | Same as PowerDocu (document solution, flows, apps, ...) |
| `--config <file>` | Read all settings from a PowerDocu config file |
| `--noPublisherContact` | powerdocu-rs only: leave the publisher e-mail and addresses out |

Use `--help` for help (`-h` is HTML, as in PowerDocu).

## Output

The same layout as PowerDocu ([OUTPUT-STRUCTURE.MD](https://github.com/modery/PowerDocu/blob/main/OUTPUT-STRUCTURE.MD)):

```
<output>/<solution file name>/
├── solution-<Name>.md / .html      solution overview, publisher, statistics, all components, dependencies
├── webresources-<Name>.md / .html  web resources (when the solution has them)
├── WebResources/                   one page per script or markup file, image files
├── Dataverse/                      form wireframes (.svg and .png)
├── Resources/                      security role access level icons
├── FlowDoc <flow name>/            one folder per cloud flow:
│   ├── index-<flow>.md / .html     overview with flow.svg and flow-detailed.svg
│   ├── connections-, variables-, triggersactions-<flow>.md / .html
│   └── actions/                    one page per action, and the trigger page
├── AppDoc <app name>/              one folder per canvas app:
│   ├── index-, appdetails-, variables-, datasources-, resources-, controls-<app>.md / .html
│   ├── screen-<screen>-<app>.md / .html   all controls of a screen with their properties
│   ├── datasource-<name>-<app>.md / .html one page per data source
│   ├── ScreenNavigation.svg / .png        screen navigation diagram
│   └── resources/                  control icons, app logo, image resources
├── MDADoc <app name>/              model-driven app: properties, site map (with sitemap SVG), tables, forms, views, roles
├── BPFDoc <process name>/          business process flow: stages, steps, branches, diagram
├── AIModelDoc <model name>/        AI Builder model: properties, configuration
├── WorkflowDoc <workflow name>/    classic (background/real-time) workflow: trigger, steps, conditions, diagram
├── DesktopFlowDoc <flow name>/     desktop flow (Power Automate Desktop): actions, variables, subflows, diagrams
├── DataflowDoc <dataflow name>/    dataflow: queries, M code, field mappings, refresh settings
├── AgentDoc <agent name>/          Copilot Studio agent:
│   ├── index-, knowledge-, tools-, entities-, variables-, agents-, topics-, channels-, settings-<agent>.md / .html
│   ├── topic-dataflow.svg / .png   which topics call other topics, with the data they pass
│   ├── Topics/                     one page and one flow diagram (<topic>-detailed.svg / .png) per topic
│   └── Knowledge/                  one page per knowledge source
├── dataverse.svg / .png            table relationship diagram
├── solution-components.svg / .png  solution component relationship diagram
├── style.css                       HTML stylesheet (the same as PowerDocu)
└── .order                          page order for Azure DevOps wikis
```

The [`examples`](examples) folder has the output for five public [PnP Power Platform samples](https://github.com/pnp/powerplatform-samples) (MIT license), and one small synthetic solution:

- [Leave Request](examples/leave-request/solution-LeaveRequestTemplateDataverse.md): 6 tables, lookups, forms, views
- [Prompt Manager](examples/PromptManager_1_0_0_6_managed/solution-PromptManager.md): security roles, managed solution
- [Incident Reporting](examples/incident-reporting/solution-IncidentReporting.md): option sets, environment variables, forms, a cloud flow with a switch ([flow](examples/incident-reporting/FlowDoc%20IncidentAssignment/index-IncidentAssignment.md))
- [Contoso School](examples/ContosoSchool/solution-ContosoSchool.md): cloud flows with variables, scopes and a switch ([flow](examples/ContosoSchool/FlowDoc%20CreateTemplate/index-CreateTemplate.md)), and a canvas app ([app](examples/ContosoSchool/AppDoc%20Contoso%20School/index-Contoso-School.md))
- The Leave Request canvas app: [app](examples/leave-request/AppDoc%20Leave%20Request%20Template%20-%20Dataverse/index-Leave-Request-Template---Dataverse.md), with 8 screens, variables, collections and a screen navigation diagram
- Model-driven apps: [Leave Request Management](examples/leave-request/MDADoc%20Leave%20Request%20Management/mda-Leave-Request-Management.md), [Incident Monitoring](examples/incident-reporting/MDADoc%20Incident%20Monitoring/mda-Incident-Monitoring.md)
- Copilot Studio agent: [VARify Bot](examples/varify-bot/AgentDoc%20VARify%20Bot/index-VARify-Bot.md) with connector and flow tools, topics with conditions and questions ([topics](examples/varify-bot/AgentDoc%20VARify%20Bot/topics-VARify-Bot.md), [tools](examples/varify-bot/AgentDoc%20VARify%20Bot/tools-VARify-Bot.md))
- [Process samples](examples/process-samples/solution-ProcessSamples.md) (made for this project): a classic workflow ([workflow](examples/process-samples/WorkflowDoc%20Key%20account%20check/index-Key-account-check.md)), a desktop flow ([desktop flow](examples/process-samples/DesktopFlowDoc%20Invoice%20reader/desktopflow-Invoice-reader.md)) and a dataflow ([dataflow](examples/process-samples/DataflowDoc%20Load%20accounts/dataflow-Load-accounts.md))

### Word output

With `-w`, powerdocu-rs writes the same Word documents as PowerDocu, in the same folders:

```
<output>/<solution file name>/
├── Solution - <Name>.docx              solution overview, components, diagrams, dependencies
├── WebResources - <Name>.docx          web resources with image previews and source code
├── FlowDoc <flow>/<flow>.docx          cloud flow
├── AppDoc <app>/<app>.docx             canvas app, and <app> - <screen> Screen.docx per screen
├── MDADoc, BPFDoc, WorkflowDoc, DesktopFlowDoc, DataflowDoc, AIModelDoc, AgentDoc <name>/<name>.docx
```

The documents use PowerDocu's styles, or the styles of the Word template given with `-t`. Examples are in [`examples/word`](examples/word).

### Diagrams

PowerDocu uses Graphviz for its diagrams. powerdocu-rs uses the Graphviz `dot` program if it is installed, so the diagrams are the same. If Graphviz is not installed, a built-in layout makes the diagrams, so no other software is necessary. PNG files are made from the SVG files with [resvg](https://github.com/linebender/resvg).

## Port status

| Stage | Content | Status |
|---|---|---|
| 1 | Solution page (Markdown + HTML): publisher, statistics, environment variables, security roles, tables with columns, forms (wireframes) and views, option sets, workflows, AI models, web resources, command bar buttons, setting definitions, formulas, dependencies; Dataverse and component graphs; PowerDocu CLI options and config file | Done |
| 2 | Cloud flows: overview, connections, variables, trigger and action pages with inputs and expressions, run-after conditions, top-level and detailed flow diagrams; flow links in the component graph | Done |
| 3 | Canvas apps (.msapp, in a solution or alone): app properties and preview flags, statistics, variables and collections with their use, data sources with table definitions, resources, controls by screen with properties, colours and default values, control icons, app logo, screen navigation diagram; canvas app links in the component graph | Done |
| 4 | Model-driven apps (site map, tables, forms, views, roles), business process flows (stages, steps, diagram), classic workflows (XAML steps, conditions, field values, diagram), desktop flows (Robin script actions, variables, subflows, diagrams), dataflows (queries, M code, mappings, refresh), AI models; their links in the component graph | Done |
| 5 | Copilot Studio agents: overview, instructions, knowledge sources (with Dataverse tables and glossary), tools (connectors with OpenAPI definitions, flows, prompts, MCP servers), connected agents, topics with trigger phrases, variables and actions, topic flow diagrams (cards for messages, questions, conditions, adaptive cards and more), topic data flow diagram, entities, global variables with their use, settings; agent links in the component graph | Done |
| 6 | Word (.docx) output for all document types: solution, web resources, cloud flows, canvas apps (main document and one document per screen), model-driven apps, business process flows, classic workflows, desktop flows, dataflows, AI models, agents; Word template (`-t`, .dotx/.docm), table of contents option, SVG diagrams with PNG copies | Done |
| 7 | Browser app (WebAssembly): the same program runs in the browser, with preview and .zip download (replaces PowerDocu's Windows GUI). See [`web`](web) | Done |

Differences from PowerDocu that are known:

- The built-in diagram layout is not the same as Graphviz when Graphviz is not installed. For flows it draws the same cards, container boxes and yes/no branches from top to bottom.
- Connector names come from the connector list that PowerDocu ships. Connector icons are used if PowerDocu's icon folder exists (`%APPDATA%\PowerDocu\ConnectorIcons`, on Linux and macOS `~/.config/PowerDocu/ConnectorIcons`). The `-i` icon download is not ported yet.
- Text values that look like dates stay as they are in the flow definition (PowerDocu changes them to the local date format).
- The trigger page HTML closes its tables correctly (PowerDocu writes one `</table>` too many for some inputs).
- Canvas app formulas are read with a small Power Fx tokenizer (PowerDocu uses the Power Fx engine) to find variables, collections and screen navigation. Usual formulas give the same result.
- Canvas app HTML pages close the first control table before the first property category (PowerDocu leaves it open). Markdown links to data source pages use the file name that is written (PowerDocu links to an unsafe name when the data source name has special characters).
- The built-in diagram layout does not put containers inside other containers (Graphviz does). Install Graphviz for the same workflow and desktop flow diagrams as PowerDocu.
- Dataflow dates are shown in UTC in the format `MM/dd/yyyy HH:mm:ss`. As in PowerDocu, dataflows are read only when classic workflows are documented.
- Agent topic diagrams with the built-in layout put condition branches one below the other (Graphviz puts them side by side). Card icons are shown only in Graphviz diagrams.
- Word documents: diagrams are added as SVG with a PNG copy, so that all Word versions and LibreOffice can show them (PowerDocu adds some diagrams as SVG only). Part ids are fixed values (PowerDocu uses random numbers), so the same input gives the same document. Colour fills are written without `#`, as Word expects.
- The desktop flow Word document has no connector, environment variable and engine version sections, because PowerDocu's parser never fills them.
- Text in Markdown tables is escaped and padded in the same way as PowerDocu's Markdown library, but the files are not identical byte by byte.

## Build

```sh
git clone https://github.com/powerdynamite/powerdocu-rs
cd powerdocu-rs
cargo build --release
cargo test
```

## License and credits

MIT. See [LICENSE](LICENSE).

- Original tool: [PowerDocu](https://github.com/modery/PowerDocu) by Rene Modery and contributors (MIT). The stylesheet and the security role icons in `assets/` come from PowerDocu.
- Rust port: [KaizenAI](https://kaizenai.systems).
- Test solutions: [pnp/powerplatform-samples](https://github.com/pnp/powerplatform-samples) (MIT).
