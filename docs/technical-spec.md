# Technical specification

Status: implementation contract for the first local release. Product scope is owned by the [PRD](prd.md); design rationale is owned by [ADRs](adr/README.md).

## Execution

Rust 1.100.1, edition 2024. Axum owns routing and JSON APIs. Maud renders the HTML shell and HTMX status fragments. Vanilla ES modules handle the canvas, details, drafts, and asynchronous proposals. Graph/editor modules load through dynamic `import()`. Static dependencies are local, including HTMX; there is no frontend bundler or React/JSX.

The process validates the initial workspace, then listens on 127.0.0.1. The server rejects non-local Host values, mismatched Origin, and cross-site Fetch Metadata. CSP restricts scripts and connections to the same origin. It is not a multi-user internet service.

## Source and compiled model

`models/*.cue` form one `architecture` package. The server copies the candidate files to an isolated temporary directory, adds its embedded schema contract, invokes `cue export -e model --out json`, and checks semantic references. CUE has a 30-second execution timeout. The embedded schema prevents workspace edits from relaxing the contract.

The exported root has `version`, localized `name` and `description`, `contexts`, `nodes`, and `links`. Node/link map keys are stable IDs. Node kinds and fields are defined in [`models/schema.cue`](../models/schema.cue). Each node's context and non-empty intent reference must exist; each link endpoint must exist. Unknown kinds and structurally invalid fields fail CUE validation.

## Persistence and concurrency

The revision is SHA-256 of the serialized, ordered filename/content map. Preview, save, and chat creation include the client's revision. A stale revision returns HTTP 409. Save operations hold a process-wide mutex, validate the full candidate workspace, write the old source map to `.sysgraf/history/<revision>.json`, then atomically rename one replacement file into `models/`.

This is single-process serialization. Concurrent external file writers or multiple SysGraf processes targeting the same folder are not supported transactional collaborators. Backups are local and currently have no automatic retention policy. History restoration loads one previous file as a draft and uses the normal save path.

Browser storage retains per-file drafts with their base revisions, last loaded workspace, selected locale, and a running job ID. Drafts never silently become the saved model. Storage is local to the browser origin.

## HTTP contract

| Method and path | Input | Result |
|---|---|---|
| GET `/` | — | Maud shell |
| GET `/fragments/status?lang=en` | Locale | HTMX status fragment |
| GET `/api/workspace` | — | `{files, model, revision}` |
| POST `/api/preview` | `{file, source, revision}` | `{model}`; no persistence |
| POST `/api/save` | `{file, source, revision}` | Updated workspace snapshot |
| POST `/api/chat` | Edit fields plus `{prompt, locale}` | `{id}` of background job |
| GET `/api/jobs/{id}` | Job ID | Status and, if ready, proposed source/model |
| POST `/api/jobs/{id}/accept` | Empty JSON object | Saved snapshot, using job's base revision |
| GET `/api/history` | — | Revision IDs |
| GET `/api/history/{revision}` | SHA-256 revision | Previous filename/content map |

Errors use `{error, detail}`. The browser translates `error`; original CUE/CLI diagnostics appear as detail. Request bodies are limited to 16 MiB. Filenames are flat `.cue` basenames; path traversal and writes to `schema.cue` are rejected.

## Codex proposal protocol

One running proposal is allowed per server; up to 20 job records are retained in memory. A job captures the base revision and selected module's draft, validates the candidate workspace, and starts the configured Codex executable without a shell.

The prompt includes all CUE files and the user request. The response JSON schema requires `cue` (complete replacement selected module) and `summary`. Execution is ephemeral, in a temporary directory, with read-only sandboxing and user config ignored. Authentication still uses the installed CLI. Timeout: 240 seconds. The server validates generated source exactly as manual edits. No source is saved until acceptance; acceptance rechecks the revision.

Job states: `running → ready → applied`, or `running → failed`. Server restart loses pending proposals. The chat UI surfaces CLI/validation failures. Conversations are independent change requests, not a persistent multi-turn Codex session.

## Browser rendering and offline behavior

The graph uses positioned semantic buttons and SVG edges. Bounded-context filtering reduces visible elements; an all-context overview offsets groups to avoid overlap. This is not viewport virtualization. Pan/zoom are transient view state; saved node positions come from CUE. The outline uses a semantic table.

Service-worker caching is network-first for a fixed shell allowlist, excluding API calls and writes. The last loaded model is browser storage, not an API cache. Draft editing can continue offline; validating, saving and generating proposals require the local server. No write queue replays mutations on reconnect.

## Scale-up design

Planned, not implemented:

1. A CUE module root (`cue.mod/module.cue`) and packages per bounded context, with versioned shared contracts and explicit dependencies.
2. Separate semantic model and named view/layout packages. Coordinates should not pollute business-contract changes.
3. A normalized indexed graph with stable namespaced IDs, source ownership, and adjacency indexes.
4. Content-hash compilation cache and dependency-aware invalidation; validate changed contexts plus affected contracts.
5. Server-side neighborhood queries, level-of-detail rendering, and viewport virtualization.
6. AI context selection by intent, ownership and dependency closure; a multi-file proposal manifest with atomic acceptance.
7. Benchmarks for compilation, memory, first render, navigation, and incremental change at agreed sizes.

Do not bypass source preservation by converting arbitrary CUE back from JSON: definitions, comments, references, and constraints would be lost. Package-aware source edits and provenance must be designed before enabling rich visual mutation.

## Bilingual meeting views

Locale modes are `en`, `ja`, `en-ja` and `ja-en`. The first language selects interface messages and document language. Bilingual cards use two individually language-tagged columns, matching the selected order, with wider layout spacing and two-row edge labels. These view coordinates do not modify CUE. Missing translations are marked explicitly rather than repeating English in the Japanese column. Monolingual views retain English fallback.

## Automation contract

See [automation](automation.md) for the catalog, arguments, and transports. `src/automation.rs` owns tool definitions, schema validation, domain dispatch and browser queues. `sgf` is both CLI and stdio MCP entry point; domain tools reuse the application functions. The Rust MCP SDK handles protocol negotiation. Browser registration/poll/ack endpoints share the loopback security middleware. Commands expire after 15 seconds without acknowledgement; idle tabs expire after 30 seconds. Limits: 32 registered tabs and 32 pending commands per tab. No arbitrary script evaluation is offered.

`static/automation.js` loads dynamically, registers native WebMCP when available, and services the local bridge. Model-changing WebMCP calls refresh that tab's snapshot. External CLI/MCP model mutations can be followed by `browser_refresh`; they do not silently overwrite another tab's proposal or drafts.
