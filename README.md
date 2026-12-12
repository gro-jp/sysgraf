# SysGraf

**Architecture, with intent.** Model what people want to do, then connect the commands, events, APIs, services, and data that make it happen.

[Planned online demo: sysgraf.com](https://sysgraf.com) · [Download](https://github.com/gro-jp/sysgraf/releases/latest) · [Getting started](docs/getting-started.md) · [Documentation](docs/README.md) · [Changelog](CHANGELOG.md)

![SysGraf's local architecture workspace, showing a patient sign-in flow](docs/screenshots/workspace.png)

SysGraf is an open-source domain modeling workspace for distributed systems. Your model lives in readable, composable **KCL files**, rather than a proprietary diagram format. One model connects human intent to implementation concepts; focused views help you explore it without losing the bigger picture.

This is an early local preview. The hosted experience at **[sysgraf.com](https://sysgraf.com)** is planned; this repository does not yet deploy that service.

## Try it

1. Download the archive for your computer from [Releases](https://github.com/gro-jp/sysgraf/releases).
2. Extract it to a folder you can write to.
3. On macOS, open `Start SysGraf.command`. On Linux, run `./start.sh` in the extracted folder.
4. Your browser opens **http://127.0.0.1:3000**. Keep the terminal window open while using the app.

The archive includes the server, KCL validator, interface, and example models. No Rust, Node.js, account, or Codex is required to explore and edit models. macOS builds are currently unsigned; see [installation](docs/installation.md) for the normal first-launch process. Windows packages are not provided yet.

## What you can do today

- Create isolated projects, or open the clinical example with sign-in and appointment flows.
- Describe a user story and answer Codex’s guided interview, one question at a time.
- Resume saved interviews and review generated KCL before applying it.
- Review/export the interview’s decisions as ADRs, with every alternative and a traceable foundation for future behavior specs and tests.
- Filter bounded contexts and intents; search elements; pan and zoom the map.
- Inspect properties and relationships, or use the keyboard-accessible outline.
- Distinguish value objects, external systems and event handlers, with validated event subscriptions.
- Follow UI, commands, events and read models in a type-by-time Swimlanes view.
- Switch to Tree for context/intent ownership or Cards for a responsive bilingual overview.
- Create DDD concepts with reviewed source, edit card text/properties, create/remove relationships, change endpoints and adjust scenario sequences through validated forms with source review.
- Illustrate screens with bilingual fields, text and actions, including different sketches for repeated workflow occurrences. Edit their titles, labels and examples through the inspector.
- Describe Given/When/Then behavior cases in KCL, inspect them bilingually beside their concepts, and trace them to recorded interview decisions. Specification exports retain the linked evidence. These are expectations, not executed tests.
- Edit modular KCL, validate a proposal, and save it with a revision backup.
- Ask your **selected local assistant CLI** to change an architecture, preview the proposed graph, and explicitly apply it.
- Reopen project-owned refinement discussions with their earlier requests and decisions; follow up using fresh model context.
- Generate Rust/HARM code from reviewed specifications, inspect observed failing/passing tests, and review the exact files before download.
- Use English, Japanese, or both languages side by side in either order.
- Automate every available capability with `sgf`, the SysGraf MCP server, or WebMCP.
- Recover browser drafts and view the last loaded model when the server is offline.

All application JavaScript is vanilla ES modules, loaded dynamically where useful. Server-rendered HTML uses **Rust + Axum + Maud + HTMX**. No React, JSX, frontend framework, or JavaScript build step is used by the app.

[Automation: CLI, MCP and WebMCP](docs/automation.md) exposes all available app capabilities through one discoverable tool catalog.

### Meetings in two languages

Choose English, Japanese, English → Japanese, or Japanese → English. Bilingual cards place both languages side by side while the first language controls interface labels.

Choose **Add context** to create a bounded context, including in an empty project. Enter bilingual names, review the KCL, then save. Select a context and choose **Edit context** to change its names while preserving references. Choose **Add concept** to create a card in that context. The form follows the current intent and accepts both languages. Event handlers include an event subscription before validation. Review the KCL, then save.

![Create a bilingual bounded context with source review](docs/screenshots/context-authoring.png)

![Bilingual concept creation with an event subscription](docs/screenshots/concept-authoring.png)

![English and Japanese side-by-side domain cards](docs/screenshots/bilingual.png)

Swimlanes place element types on rows and logical flow steps on columns. Try the [task-lifecycle example](docs/examples/event-modeling.k).

![Event-modeling swimlanes with UI, commands, events and read models](docs/screenshots/swimlanes.png)

Relationship labels reserve space between adjacent cards, including bilingual timelines.

![Bilingual relationship labels between swimlane cards](docs/screenshots/swimlane-labels.png)

## Choose your architecture assistant

![Choose a preferred local assistant CLI](docs/screenshots/preferences.png)

Install and sign in to [Codex CLI](https://developers.openai.com/codex/cli/), [AGY CLI](https://antigravity.google/docs/cli/using/), or [Claude Code CLI](https://code.claude.com/docs/en/overview), then start SysGraf. Open **Preferences** to choose your default (initially Codex). **CLI for this discussion** overrides it for one assistant session. Create a project, select **Start with a user story**, and describe what a person needs to accomplish. The selected engine asks one question at a time, with options and an explained recommendation. Your answers persist inside the project.

To refine an existing model, open **Ask assistant**, choose **Refine model**, and try:

> Change the login flow to add WebAuthn passkeys. Show credential storage and verification.

New discussions follow the displayed use case, selected concept or bounded context. Project-wide and focused discussions have distinct labels. Existing discussions retain their scope when you navigate; **Discuss the current view** starts a new one.

Large project discussions can begin with a catalog and retrieve complete source modules as needed. **Inspect prompt context** shows the included and omitted files for each call. Retrieval stays within explicit limits; it does not silently truncate your model or conversation.

SysGraf sends the included KCL context and your request through the locally installed CLI to its authenticated model provider. It validates the generated KCL and previews the changes. Nothing is saved until you select **Apply proposal**. This integration is not an entirely offline AI model and is not available merely by visiting a hosted website.

## Generate specifications

Open **Specifications → Generate specifications** after saving your model. Review English/Japanese sections, follow citations to the exact captured evidence, and download Markdown or a JSON bundle containing the model, KCL sources and interview decisions. Review status belongs to the exact generated artifact; later model changes do not rewrite it.

Generation uses your preferred authenticated local CLI. Source coverage is checked, but generated prose still needs your judgment and generated test descriptions are not executed tests. See [getting started](docs/getting-started.md#generate-and-review-specifications).

![Bilingual specification review generated from the public task-lifecycle example](docs/screenshots/specifications.png)

## Generate tested code

Open **Code** from a reviewed specification. Your preferred local assistant writes acceptance tests and stubs; SysGraf observes the tests failing in an isolated container, requests implementation, and reruns the same tests. Inspect source and execution evidence before reviewing and downloading the project.

This requires a prepared Docker or Podman runtime in addition to an authenticated assistant CLI. The first profile targets Rust/Axum/Maud/HTMX with fixed dependencies. A public task example has been verified through real Codex, container execution, browser interactions and CLI export; this does not certify arbitrary generated applications. See [code generation](docs/code-generation.md) for setup and limits.

![Bilingual code review showing the same acceptance cases failing before implementation and passing afterward](docs/screenshots/code-generation.png)

## Build from source

Install [Rust](https://rustup.rs/), then:

```sh
git clone https://github.com/gro-jp/sysgraf.git
cd sysgraf
./scripts/setup.sh
cargo run
```

The repository pins Rust 1.100.1 and the KCL 0.13.4 Rust core. `setup.sh` builds the server, CLI, and isolated model worker; Go and a separate KCL CLI are unnecessary. See [installation](docs/installation.md) for dependencies and configuration.

## Project direction

KCL provides composition and validation; SysGraf provides modeling semantics and usable views. The first build combines files in a single KCL package. Versioned context packages, incremental indexing, richer typed API/data contracts, and large-graph virtualization remain planned work. There is no claim yet that this preview supports enterprise-sized models efficiently.

The [project-centered roadmap](docs/product-direction.md) describes the full workflow. The current model supports Map, Outline, Swimlanes, Tree and Cards; traceable specification export is available, while richer shared DDD contracts, typed executable tests and Rust/HARM code generation remain ongoing work.

Read the [product requirements](docs/prd.md), [technical specification](docs/technical-spec.md), and [architecture decisions](docs/adr/README.md). [Contributions](CONTRIBUTING.md) use test-first development and short-lived pull requests. Every merge to `main` gets a sequential release (`v0.0.1`, `v0.0.2`, …), after checks pass.

## License

Licensed under **MIT OR Apache-2.0**, at your option. See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE), and [third-party notices](THIRD_PARTY_NOTICES.md).

Tree groups the same elements by bounded context and intent. Cards offers a responsive overview, including side-by-side meeting languages.

![Context and intent hierarchy](docs/screenshots/tree.png)

![Bilingual card overview](docs/screenshots/cards-bilingual.png)

Authored scenarios can show the same screen, command or read model at several points in time without copying the domain concept. In the bundled demo, choose **Swimlanes → Scenario → Sign-in journey**. See the [task scenario example](docs/examples/task-scenario.k) and [getting-started guide](docs/getting-started.md).

![Repeated occurrences in an authored scenario](docs/screenshots/scenarios.png)
