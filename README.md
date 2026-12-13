# powerdocu-rs

Generate documentation for a Microsoft Power Platform solution in milliseconds.

`powerdocu-rs` reads a solution `.zip` (or a folder from `pac solution unpack`) and writes Markdown files with [Mermaid](https://mermaid.js.org/) diagrams. GitHub, Azure DevOps wikis and VS Code show the diagrams directly.

It is a Rust port of the solution documentation part of **[PowerDocu](https://github.com/modery/PowerDocu)** by Rene Modery. All credit for the original idea, the parsing logic and the document structure goes to PowerDocu. If you need Word or HTML output, canvas app screen details or Copilot Studio agents, use the original PowerDocu.

## Why a Rust port?

- **One small binary.** About 1.2 MB, no .NET runtime, runs on Windows, macOS and Linux.
- **Fast.** A real solution takes 1 to 5 ms on a laptop.
- **Made for pipelines.** Add it to a GitHub Actions or Azure DevOps pipeline. Each solution export then gets up-to-date docs in the repo.
- **Docs as code.** Markdown and Mermaid live next to your unpacked solution, and you can see changes in a pull request diff.

## What it documents

| Area | Details |
|---|---|
| Solution | Name, version, managed or unmanaged, publisher, prefix, root components (with a pie chart), missing dependencies |
| Tables | Properties, forms, views, columns (type, required, custom), relationships, **ER diagram** |
| Cloud flows | Trigger, schedule, connectors, parameters, nested actions (conditions, switch cases, loops, scopes), **flow diagram** |
| Apps | Canvas apps (connectors, Dataverse tables), model-driven apps (tables) |
| Configuration | Environment variables, connection references, choices (option sets), security roles, web resources |

The tool does not copy the publisher's e-mail, phone number or address into the documentation.

## Example output

The [`examples`](examples) folder has output for two public [PnP Power Platform samples](https://github.com/pnp/powerplatform-samples) (MIT license):

- [Incident Reporting](examples/IncidentReporting/README.md): tables, ER diagram, model-driven app, a flow with a switch
- [Gym Membership Registration](examples/GymMembershipRegistration/README.md): three cloud flows with nested loops

```mermaid
flowchart TD
    n1(["When a row is added, modified or deleted"])
    n2{"Switch"}
    n1 --> n2
    n3["Send an email (V2)<br/><small>office365</small>"]
    n2 -->|"Case 770250000"| n3
    n4["Update Incident<br/><small>commondataserviceforapps</small>"]
    n3 --> n4
```

## Install

```sh
cargo install --git https://github.com/powerdynamite/powerdocu-rs
```

Or build from source:

```sh
git clone https://github.com/powerdynamite/powerdocu-rs
cd powerdocu-rs
cargo build --release
```

## Use

```sh
# One solution export
powerdocu-rs MySolution_1_0_0_1.zip

# Several solutions, custom output folder
powerdocu-rs Core.zip Integrations.zip --out wiki

# An unpacked solution (pac solution unpack)
powerdocu-rs ./src --out docs

# Also list system columns such as createdon and ownerid
powerdocu-rs MySolution.zip --all-columns
```

Output:

```
docs/<SolutionUniqueName>/
├── README.md          overview, components, flows, missing dependencies
├── tables.md          tables, columns, relationships, ER diagram
├── apps.md            canvas and model-driven apps
├── configuration.md   environment variables, connection references, choices, roles
└── flows/<flow>.md    one file per cloud flow, with a diagram
```

## Use in a pipeline

```yaml
# GitHub Actions: document the solution on each push
- run: cargo install --git https://github.com/powerdynamite/powerdocu-rs
- run: powerdocu-rs solutions/*.zip --out docs
```

## Status

This is a first version. It covers the solution, Dataverse and cloud flow parts of PowerDocu. Not ported yet: Word and HTML output, canvas app screens and controls, business process flows, classic workflows, desktop flows, Copilot Studio agents and AI models. Pull requests are welcome.

## License and credits

MIT. See [LICENSE](LICENSE).

- Original project: [PowerDocu](https://github.com/modery/PowerDocu) and [PowerDocu.Common](https://github.com/modery/PowerDocu.Common), Copyright (c) 2021 Rene Modery, MIT license.
- Rust port: [KaizenAI](https://kaizenai.systems).
