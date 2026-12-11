# Technical specification

Status: current implementation contract. Product scope is owned by the [PRD](prd.md); design rationale is owned by [ADRs](adr/README.md).

## Execution

Rust 1.100.1, edition 2024. Axum owns routing and JSON APIs. Maud renders the HTML shell and HTMX status fragments. Vanilla ES modules handle the canvas, details, drafts, and asynchronous proposals. Graph/editor modules load through dynamic `import()`. Static dependencies are local, including HTMX; there is no frontend bundler or React/JSX.

The process validates the initial workspace, then listens on 127.0.0.1. The server rejects non-local Host values, mismatched Origin, and cross-site Fetch Metadata. CSP restricts scripts and connections to the same origin. It is not a multi-user internet service.

## Source and compiled model

`models/*.k` compose one project model. The server sends source to a separate `sgf-model` process using the pinned KCL Rust interpreter. The worker parses import restrictions, evaluates the source, and validates its JSON projection again against the immutable embedded schema. The server checks semantic references. Direct evaluation has a 30-second timeout; background model operations use 240 seconds per worker invocation; serialized worker input is limited to 16 MiB, including JSON escaping, the embedded schema and edit metadata. The server checks this shared limit before spawning any worker mode and returns HTTP 422 `model_input_limit` without changing files; the standalone worker independently enforces the same bound. This is separate from the HTTP request-body limit. Successful semantic validation results are cached in memory by project root, worker path and the SHA-256 revision of all module names/source, including the app schema. Every read still reloads and hashes current disk source. Concurrent requests for a retained key share one initialization; failed or cancelled work can retry. The LRU retains at most four results, each limited to 8 MiB of serialized model JSON. Larger valid results are returned without retention. These limits bound retained serialized data, not exact process memory or concurrent workers. Restart clears the cache; replacing a worker binary requires restarting the server.

For ordinary model programs, the worker parses each input module once for the safety checks, then transfers those same module syntax trees into the pinned KCL executor. The historical allowlist entry `strings` is not a built-in in the pinned library; programs mentioning it retain the source-runner path after the safety checks to preserve their existing unresolved-import diagnostics. The program contains the one supported main package; no user package or filesystem import resolution is added. The separate immutable-schema validation program still runs against the resulting JSON. Source filenames, module order, native diagnostics and the worker resource limits remain part of the contract. See [ADR 0033](adr/0033-prepared-kcl-execution.md).

Before execution, the import walker gathers JSON/YAML aliases and checks their uses across authored modules. JSON permits `encode`, `decode`, `validate`, and `merge`; YAML permits `encode`, `decode`, `validate`, `encode_all`, and `decode_all`. File-writing helpers and passing whole serialization modules as values are rejected, including aliases and dynamic access. Use direct named members; aliases for pure functions remain supported. Alias names are reserved across authored modules during this conservative check, so choose descriptive names that do not shadow model fields. The immutable app schema is trusted and excluded from this authored-use scan.

The exported root has `version`, localized `name` and `description`, `contexts`, `nodes`, and `links`. Node/link map keys are stable IDs. Node kinds and fields are defined in [`models/schema.k`](../models/schema.k). Each node's context and non-empty intent reference must exist; each link endpoint must exist. Unknown kinds and structurally invalid fields fail KCL validation. `value_object`, `external_system` and `event_handler` are explicit roles. After endpoint validation, the validator indexes incoming event links; every handler must have at least one such subscription or validation returns `invalid_event_handler`. This rule applies to source edits, direct edits and generated proposals through the common compilation path. Subscriptions use existing links, so scoped retrieval retains event dependencies without a second reference field. Specification batching includes subscription links and source-event dependencies when a handler record is required; closure deduplication prevents handler/link cycles from looping. Oversized dependency-inclusive batches continue to fail explicitly.

## Persistence and concurrency

The revision is SHA-256 of the serialized, ordered filename/content map. Preview, save, and chat creation include the client's revision. A stale revision returns HTTP 409. Save operations hold a per-project mutex, validate the full candidate workspace, write the old source map to `.sysgraf/history/<revision>.json`, then atomically rename one replacement file into `models/`.

Multi-module preview/save accepts `{changes, revision}`, where `changes` maps filenames to complete replacement source or `null` for deletion. Empty changes, protected names and missing deletion targets fail validation. All changes compile together. Save records history through a synced temporary file and atomic rename, stages the model directory, then atomically exchanges it with `models/`. The write lock also covers application source reads and remains held if the requesting task is cancelled during publication. Unsupported directory exchange fails without a sequential fallback. HTTP 500 `commit_uncertain` means publication completed but the following directory sync failed; refresh before retrying. See ADR 0012 for tradeoffs.

This is single-process serialization. Concurrent external file writers or multiple SysGraf processes targeting the same folder are not supported transactional collaborators. Backups are local and currently have no automatic retention policy. History restoration loads one previous file as a draft and uses the normal save path.

The source editor reviews all pending changes, including explicit deletion marks, and validates/saves them together. Restore cancels a deletion while retaining prior source edits. Save completion clears only submitted drafts that have not changed in flight; newer drafts remain based on their original revision and require conflict resolution. Single-module save remains available.

Browser storage retains per-file drafts with their base revisions, last loaded workspace, selected locale, and a running job ID. Drafts never silently become the saved model. Storage is local to the browser origin.

## HTTP contract

| Method and path | Input | Result |
|---|---|---|
| GET `/` | — | Project entry screen |
| GET `/projects/{id}` | Project ID | Model shell |
| GET/POST `/api/projects` | None / `{name, description?}` | List / created project |
| GET `/fragments/status?lang=en` | Locale | HTMX status fragment |
| GET `/api/workspace` | — | `{files, model, revision}` |
| POST `/api/preview` | `{file, source, revision}` | `{model}`; no persistence |
| POST `/api/save` | `{file, source, revision}` | Updated workspace snapshot |
| POST `/api/changes/preview` | `{changes, revision}` | `{model, changes, revision}`; per-file added/modified/deleted summary, no persistence |
| POST `/api/changes/save` | `{changes, revision}` | Updated snapshot after atomic publication |
| POST `/api/chat` | Edit fields plus `{prompt, locale}` | `{id}` of background job |
| GET `/api/jobs/{id}` | Job ID | Status and, if ready, proposed source/model |
| POST `/api/jobs/{id}/accept` | Empty JSON object | Saved snapshot, using job's base revision |
| GET `/api/history` | — | Revision IDs |
| GET `/api/history/{revision}` | SHA-256 revision | Previous filename/content map |

Errors use `{error, detail}`. The browser translates `error`; KCL diagnostics may appear as detail; raw provider stderr is not exposed. Request bodies are limited to 16 MiB. Filenames are flat `.k` basenames; path traversal and writes to `schema.k` are rejected.

## Assistant engines and preferences

The closed catalog contains `codex`, `agy` and `claude`. `GET /api/preferences` returns `{engine, revision, engines}`; each catalog item has `id`, `name` and executable `available` status. This is an installation check, not an authentication/quota check. `POST /api/preferences` accepts `{engine, revision}`, rejects stale revisions with 409, and atomically writes application-owned `.sysgraf/preferences.json`. Project-prefixed routes resolve the same application setting. Missing preferences mean Codex; malformed settings fail explicitly.

Executable paths are server-owned: `SYSGRAF_CODEX`, `SYSGRAF_AGY`, `SYSGRAF_CLAUDE`, or their CLI names on PATH. HTTP/tool inputs cannot supply a path or shell expression. Prompts travel on stdin. Codex uses an ephemeral read-only invocation and a schema/result file; Claude uses print mode, a JSON-schema result envelope, disabled tools/hooks/MCP and no session persistence; AGY uses stdin NDJSON, plan/sandbox mode and deny rules for command, file, URL and MCP actions. Exactly one successful terminal structured result is required from AGY. Each call has a 240-second deadline covering stdin and execution, and an 8 MiB output bound. Raw provider diagnostics are not returned or logged by SysGraf. Provider-owned history/settings retention remains outside SysGraf's transcript store.

Scoped proposals accept an optional `engine`. If omitted, the last recorded discussion engine is used, then the application preference. Every new turn captures engine identity; stored turn identity cannot be rewritten. Legacy records with no engine remain readable. Browser session overrides persist separately from the application preference. Interviews accept an optional engine on start, answer and retry, retain the previous question's provider with the answer, and pin one provider across context expansion calls. Specification/code-generation jobs capture the preferred engine before queuing and retain it across batches and repair attempts.

A new contextual discussion infers scope from the displayed authored scenario/use case, selected concept, bounded context, then project. Existing discussions restore their recorded scope. Navigation displays a mismatch notice; starting a discussion about the current view is explicit. The scope manifest remains the authority for included/editable/read-only/omitted source and conservative project fallbacks. Engine selection never grants wider editing permission.

The same preferences and engine controls are in the shared CLI/MCP/WebMCP catalog. See ADR 0031 for rationale.

## Assistant proposal protocol

One running refinement proposal is allowed per project; up to 20 job records are retained in memory. Legacy and scoped proposal jobs are also published atomically under the project's `.sysgraf/proposals` directory before generation starts and before completed results become visible. A job captures the base revision and selected module's draft, validates the candidate workspace, and starts the selected local CLI without a shell.

For legacy single-file requests, the prompt includes all KCL files and the user request; the response schema requires `kcl` (complete replacement module) and `summary`. Scoped requests use the selected manifest and a `changes` array. Calls use temporary working directories and the provider-specific invocation policies described above. Authentication still uses the installed CLI. Timeout: 240 seconds. The server validates generated source exactly as manual edits. No source is saved until acceptance; acceptance rechecks the revision.

Job states: `running → ready → applied`, or `running → failed`. Completed proposals remain readable and reviewable by job ID after restart. A persisted running job without a live owner becomes an interrupted failure when read; generation is never automatically replayed. Acceptance still validates the captured revision and checkpoints the applied status after the source transaction. Failure to checkpoint after a source commit is reported as an uncertain commit, not retried automatically. The chat UI surfaces CLI/validation failures. Scoped requests may attach a persistent discussion as described below. Legacy single-file requests and scoped calls without a conversation ID remain independent.

## Browser rendering and offline behavior

The assistant opens with transform-only motion, preserving text opacity and contrast throughout the animation; reduced-motion preferences disable it.

At mobile widths, the workspace heading occupies the full content width and its actions wrap below with a minimum 44-pixel height. The decorative eyebrow is omitted. Scenario selection and its add-step action share a row where space allows; the scenario label remains available to assistive technology. Full titles and descriptions are not truncated.

The graph uses positioned semantic buttons and SVG edges. Bounded-context filtering reduces visible elements; an all-context overview offsets groups to avoid overlap. This is not viewport virtualization. Pan/zoom are transient view state; saved node positions come from KCL. The outline uses a semantic table.

Service-worker caching is network-first for a fixed shell allowlist, excluding API calls and writes. The last loaded model is browser storage, not an API cache. Draft editing can continue offline; validating, saving and generating proposals require the local server. No write queue replays mutations on reconnect.

## Scale-up design

Planned, not implemented:

1. A KCL package root (`kcl.mod`) and packages per bounded context, with versioned shared contracts and explicit dependencies.
2. Separate semantic model and named view/layout packages. Coordinates should not pollute business-contract changes.
3. A normalized indexed graph with stable namespaced IDs, source ownership, and adjacency indexes.
4. Whole-workspace content-hash compilation reuse is implemented. Dependency-aware invalidation and validation of changed contexts plus affected contracts remain future work.
5. Server-side neighborhood queries, level-of-detail rendering, and viewport virtualization.
6. AI context selection by intent, ownership and dependency closure; a multi-file proposal manifest with atomic acceptance.
7. Benchmarks for compilation, memory, first render, navigation, and incremental change at agreed sizes.

Do not bypass source preservation by converting arbitrary KCL back from JSON: definitions, comments, references, and constraints would be lost. Package-aware source edits and provenance must be designed before enabling rich visual mutation.

## Direct authored-field edits

POST `/api/edits/preview` and `/api/edits/save` accept a revision and an array of model-key paths with replacement JSON values. The isolated worker's `--edit` mode locates authored values using KCL AST spans, changes only their source ranges, and inserts missing leaf keys into unambiguously owned literal maps. It does not reconstruct KCL from compiled JSON. Candidate source is evaluated against the immutable contract and checked for domain-reference integrity before returning. Save reuses the multi-module transaction path and rechecks the revision under the publication lock. Empty edit batches, ambiguous targets and invalid candidates fail without publication. Browser drafts are not part of these requests; clients must resolve them before using direct save. The card dialog enforces this before opening and saving, shows ordered bilingual name/description fields and properties, and requires revalidation after each form change. Saving uses the exact reviewed module replacements through the atomic changes endpoint. Relationship forms select existing node endpoints; scenario forms edit one occurrence order/node/bilingual description or transition endpoints/labels. Transition options are occurrence IDs within the selected scenario. Scenario order is an integer from 1 to 100000 and permits parallel steps. Browser automation exposes the same form state, valid endpoint options and actions. An absent optional occurrence description can be inserted into an unambiguously owned literal step map; existing descriptions retain leaf-level edits. Computed or ambiguous owners still fail explicitly. Empty occurrence descriptions retain the projection's fallback to the shared concept description. Relationship creation/removal uses the explicit commands below; other structural creation/deletion continues to use source/assistant workflows.

## Bilingual meeting views

Locale modes are `en`, `ja`, `en-ja` and `ja-en`. The first language selects interface messages and document language. Bilingual cards use two individually language-tagged columns, matching the selected order, with wider layout spacing and two-row edge labels. These view coordinates do not modify KCL. Missing translations are marked explicitly rather than repeating English in the Japanese column. Monolingual views retain English fallback.

## Automation contract

See [automation](automation.md) for the catalog, arguments, and transports. `src/automation.rs` owns tool definitions, schema validation, domain dispatch and browser queues. `sgf` is both CLI and stdio MCP entry point; domain tools reuse the application functions. The Rust MCP SDK handles protocol negotiation. Browser registration/poll/ack endpoints share the loopback security middleware. Commands expire after 15 seconds without acknowledgement; idle tabs expire after 30 seconds. Limits: 32 registered tabs and 32 pending commands per tab. No arbitrary script evaluation is offered.

`static/automation.js` loads dynamically, registers native WebMCP when available, and services the local bridge. Model-changing WebMCP calls refresh that tab's snapshot. External CLI/MCP model mutations can be followed by `browser_refresh`; they do not silently overwrite another tab's proposal or drafts.

## Projects and guided interviews

Projects have canonical UUIDs, names of 1–120 characters, and optional descriptions up to 4000 characters. New project directories are atomically published under `.sysgraf/projects/<id>/`, containing `project.json` and `models/`. The existing root model is the `demo` project. Project-local history and interviews live under that project's `.sysgraf/`. Back up the entire application data folder, including hidden directories.

Prefix model and interview APIs with `/api/projects/{id}` in place of `/api`. Unprefixed model APIs retain demo compatibility. Each project has shared write locks, refinement jobs and interview-running state. Browser drafts/snapshots/selections use `sysgraf.project.<id>.*`; locale remains global. These are local organizational boundaries, not multi-user authorization.

| Method and project-relative path | Input | Result |
|---|---|---|
| GET `/api/interviews` | — | Interview summaries |
| POST `/api/interviews` | `{story, locale}` | New thinking interview |
| GET `/api/interviews/{id}` | — | Full interview and current version |
| POST `/api/interviews/{id}/answer` | `{version, answer, option}` | Next thinking turn; exactly one of nonempty answer or option ID |
| POST `/api/interviews/{id}/retry` | `{version}` | Resume failed/interrupted interview |
| POST `/api/interviews/{id}/apply` | Empty object | Saved snapshot after revision check |

An interview persists its story, locale, question/answers, status, version, generated source and captured revision. Status is `thinking`, `question`, `ready`, `failed` or `applied`. Answers/retries check the version to reject concurrent stale actions. Only one interview engine run per project is active at a time. An orphaned thinking record becomes a retryable interrupted failure when read after restart. Explicit retry records `previous_failure` with the error code and, for model/output validation failures only, its diagnostic. Provider stderr and filesystem failure details are excluded. This evidence survives additional clarifying answers so subsequent generation can repair the original problem. Existing records default to no prior failure. Retry still requires the current interview version and never applies generated source automatically.

The structured Codex response is an internal context request, one bilingual question with 2–6 uniquely identified options (exactly one recommendation, every option has a reason), or a bilingual summary and a `changes` array of unique module filenames and complete replacement source or explicit null deletion. Missing source fields are rejected, not interpreted as deletions. At least one answer is required before a proposal. The fixed app schema validates the combined source before preview. Applied records discard their compiled graph copy; authored source and interview decisions remain.

Interviews start with the app schema, a compact concept/scenario catalog and prior answers. The selected engine can return `kind: context` with distinct bounded-context IDs and empty question/options/source/summary. The engine retrieves their source and boundary dependencies before calling the same engine again; these reads do not become user questions or decisions. A turn permits at most eight provider calls, and a context request must expand the selected set. Unknown context IDs fail explicitly.

The interview stores `context_ids` and an append-only `context_history` of source revisions and manifests (included/omitted filenames, fallback and byte counts). Older records default to empty context fields. Each read is checkpointed while the interview remains thinking, so failure does not erase previous retrieval evidence. The prompt excludes prior compiled proposals and retrieval history. Dynamic ownership triggers explicit full-source fallback; serialized prompts remain capped at 2 MB without silent truncation. Full-project compilation and indexing still occur locally. Each provider call uses the same 240-second subprocess boundary as refinement. No automatic write replay occurs after reconnect; UI engine/automation initialization retries when the network returns. Project URLs fall back to the cached generic workspace shell offline, then load only that project's saved snapshot.

## Interview decisions and ADR projections

`decision_list` derives one accepted decision record from each persisted answer, using `ADR-<interview UUID>-<one-based answer index>` as its stable ID. The saved interview remains the source of truth; no second mutable transcript is maintained. Records preserve the story, bilingual question, every option and recommendation/tradeoff, the selected option ID (or null for free text), and the literal user answer. Old interviews require no migration.

An option's proposed tradeoff is not asserted to be the user's rationale. Separate rationale and consequences remain null until explicitly authored. Each record has a `behavior_seed` referencing the decision and story with status `needs_specification`; this release does not synthesize or execute behavior tests from those seeds.

`decision_export` returns `{file, mime, content}` for Markdown or JSON, optionally restricted to one decision ID. Markdown supports the four language modes. The Decisions dialog renders source text safely through DOM text nodes and can reopen the originating interview.

Browser navigation sends an idempotent unregister request. The server enforces the tab's project scope before removal and retains timeout cleanup as a fallback. Returning from a cached page reloads its bridge registration.

## Event-modeling projection

`static/projections.js` ranks the filtered dependency graph after condensing strongly connected components. `static/swimlanes.js` renders type rows with sticky labels, native scrolling, shared bilingual cards and SVG relationships. The scroll container reserves the sticky header height and the current responsive lane-label width plus focus clearance through native scroll padding. Keyboard focus and native scroll-to-card operations use these insets; manual panning remains native. These coordinates are view-only. UI screens use `view`; query projections use `read_model`. The `browser_view` enum adds `swimlane`; view preference is project-scoped.

Source snapshots expose the app-owned `schema.k` embedded in the running version, without overwriting stored schema copies. Compiler-contract upgrades therefore change the revision and reject proposals created against an older contract.

## Tree and card projections

`static/collections.js` renders Tree with native disclosures and Cards with responsive semantic lists. `contextTree` groups visible nodes by context then intent; intent nodes belong to their own group. Elements without an intent use Shared elements. Group labels can reference filtered-out concepts without including those concepts as visible members.

Project-local browser storage retains collapsed group IDs as JSON-serialized context/intent tuples. Search expands matches; direct selection opens the selected node's ancestors. `browser_state.treeGroups` returns visible hierarchy groups with `{id, open}`. `browser_tree_expand` requires Tree view and string `value` (`true`/`false`); optional `id` addresses one group, otherwise all rendered groups. Invalid group IDs fail without a mutation. `browser_view` additionally accepts `tree` and `cards`; `browser_pan` scrolls them. Source revision, filters and selection remain shared across presentations.

## Scoped refinement contract

`POST /api/scope` accepts a focus kind/id, saved revision and optional nullable draft map. `POST /api/proposals/scoped` accepts that focus as `scope`, plus prompt, locale, revision and drafts. Both are project-scoped and prepare the same context manifest. The isolated `sgf-model --index` worker parses literal KCL declarations without evaluating configuration to identify module ownership; full compilation separately validates the model.

Editable modules include owners of focused concepts and their touching links. Boundary neighbors, context declarations and project metadata provide read-only context. Unrelated source is omitted; a compact reference catalog retains IDs, types, ownership and names. Argument-free constructors for the fixed app schemas (`Text`, `DomainNode`, `DomainLink`, `Scenario`, `ScenarioStep`, `BehaviorCase`, `UISketch`, `SketchElement`) count as literal only when their configuration is recursively literal. Custom/qualified constructors, constructor arguments, references and calls remain opaque; companion definitions also retain fallback. Dynamic declarations trigger a visible full-context fallback, while unresolved focus ownership fails. Actual serialized prompt size remains capped at 2 MB. Selection currently recompiles and indexes the project; this is not an incremental compiler or a performance guarantee for very large projects.

The response is a summary and unique module/source changes (null deletes). Source permission checks and full-model semantic comparisons protect concepts outside the focus, including concepts sharing an editable module. The app-owned contract cannot be changed. Validation uses the original scope when drafts remove or move declarations. Accepted proposals include browser drafts and use atomic multi-module persistence. Jobs retain saved originals for review; applying clears only drafts matching the submitted or accepted source, preserving newer edits.

Guided interviews now retrieve bounded-context source through the catalog-first protocol above. Story proposals may create modules and replace/delete existing modules listed as editable in the retrieval manifest. The manifest separates these owners from read-only dependencies. Their compiled result must preserve project metadata and may alter or reference existing concepts only in requested contexts. Accepted changes use the atomic batch publication path. Saved `changes` and `originals` supply read-only source review; legacy single-file records retain their fallback. Browser review and acceptance do not replace or discard local drafts. Scoped refinement supports persistent discussions, but does not provide complete KCL dependency analysis. See ADRs 0013, 0015 and 0019.

## Authored scenario contract

`Project.scenarios` is an optional/default-empty map. Each value has bilingual `name` and `description`, an existing intent ID, `steps`, and `transitions`. A step has an existing `node` ID, integer `order` in 1–100000, and an optional bilingual `description`. Step IDs are distinct from domain node IDs; several steps can reference one concept. Transition `from`/`to` refer to steps in that same scenario, with bilingual labels. Scenario, step and transition IDs are nonempty and at most 120 bytes. Invalid references block publication through every API/tool path.

Use-case filtering in every concept projection includes the intent, its directly assigned concepts, and the unique concepts referenced by all authored scenarios for that intent. Repeated occurrences remain one concept outside Swimlanes. This derived membership never changes the concept’s owning context or intent; explicit context and search filters still apply. Tree continues to group by original ownership.

The workspace heading names the selected scenario only in authored Swimlanes; concept views name the focused intent. Its description follows the same selection. With no valid intent, the heading names the current context (or All contexts). Labels use the selected language order and are rendered as text. Navigation changes the heading without changing model content.

The scenario projection sorts distinct order values into columns, preserving the authored numbers in the header. Equal orders share a column with separate vertical slots. Explicit transition edges remain distinct from domain relationships; filtering removes hidden occurrences and their incident edges without inventing shortcuts. Context/search filters apply to referenced concepts; scenario ownership supplies intent focus, allowing reuse of concepts owned by other intents. Selecting a different intent/context clears incompatible scenario selection. Every occurrence selects its underlying domain concept.

`browser_scenario` accepts the scenario ID in `value` (empty selects dependency flow) and opens Swimlanes. `browser_state.scenario` and `browser_state.scenarios` expose selection and available IDs. Scenario KCL remains available through the shared workspace/source/change-set tools. The source ownership index records scenarios and includes shared concept owners as read-only context. Scoped semantic checks reject unrelated workflow edits and ownership reassignment. Proposal counts report scenario-only differences.

See [ADR 0014](adr/0014-authored-scenario-occurrences.md). Direct visual reordering, editable connector controls and executable UI wireframes are not implemented by this increment.

## Traceable specification generation

Project-scoped `/api/specifications` supports POST with the saved `revision` and GET for job summaries. `/api/specifications/{id}` returns status/provenance; `/api/specifications/{id}/bundle` returns a completed capture, validated draft sections and explicit review status. Unscoped HTTP requests are rejected. The `specification_start`, `specification_list`, `specification_get`, and `specification_bundle` tools expose the same operations through CLI/MCP/WebMCP, using the current project or example project by default.

Jobs capture saved files, compiled model and interview decisions under the project lock. They store atomic JSON records in `.sysgraf/specifications` inside that project's root. The source revision covers files; an additional input fingerprint covers project identity, revision, compiled model and decisions sorted by ID. Only one generation job runs per project at a time. Interrupted processes are reported as interrupted on later reads; they are not reported as ready. A new generation captures fresh inputs.

Semantic batches have a 100,000-byte prompt limit, including instructions and project metadata. Dependency closure includes referenced concepts, their contexts and intents. Every non-module catalog entry is required once; dependency entries can repeat. Original KCL is retained in the bundle but not sent in these semantic prompts. The generator does not infer omitted KCL checks. Every provider response must contain bilingual title/summary and 1–512 bilingual sections, with recognized kinds, source-based/proposed status, valid unique IDs and references. Source-based sections require citations; all required records must be covered. Batch section IDs are replaced with application-owned unique IDs. Invalid or missing output fails the whole job.

`POST /api/specifications/{id}/review` accepts `artifact_hash`, a fingerprint binding the input fingerprint and validated draft output. It atomically records a review timestamp without changing source or treating proposed sections as verified. A different fingerprint produces a conflict. `POST /api/specifications/{id}/export` accepts `format` (`markdown` or `json`) and `locale` (all four modes), returning filename, MIME type and content. JSON retains complete captured inputs; Markdown embeds the artifact fingerprint, source references and a self-contained evidence appendix, including original KCL. Provider text is escaped, and captured code/data is rendered as indented code. Downloads retain unreviewed/reviewed status; review is not a claim that tests executed.

The Specifications dialog shows bilingual summaries/sections, source evidence and generation history. It initially renders 30 sections and can reveal additional groups. It blocks generation while local drafts or proposals are unresolved and identifies output from earlier saved revisions. Closing the panel does not cancel its persistent generation job. Polling resumes when reopened. Offline generation/review/download are disabled; source bundles already downloaded can be used independently.

The shared catalog also exposes `specification_review`, `specification_export` and browser panel actions. Structural coverage does not certify the generated prose or imply that generated test descriptions ran. See [ADR 0018](adr/0018-traceable-specification-export.md).


## Code generation (in progress)

Project-scoped `/api/generations` accepts POST with `specification`, its exact `artifact_hash`, and an installed `generator` ID (currently `rust-harm-v1`); GET lists persistent job summaries. `/api/generations/{id}` reports status and provenance; `/api/generations/{id}/bundle` includes captured reviewed specifications, the test plan, generated source, and execution evidence, including incomplete or failed runs. `generation_start`, `generation_list`, `generation_get`, and `generation_bundle` expose the same handlers through the shared CLI/MCP/WebMCP catalog. Unscoped HTTP requests are rejected.

Records are atomically published under the owning project's `.sysgraf/generations`. The lifecycle is `queued → planning → testing_red → implementing → testing_green → ready`, or `failed`. A nonterminal record without a live owner is read as `interrupted`; reads never replay generation. One job per project may be active, and a shared server slot serializes provider/container work across projects. Saved model files are never changed by generation.

The reviewed specification is captured before provider execution. Prompts contain the reviewed draft sections and provenance; the original captured KCL remains in the durable bundle. The implementation prompt additionally includes the immutable test plan and observed red-phase evidence. Each prompt is limited to 2 MiB and fails explicitly rather than truncating requirements. This is not yet dependency-batched generation for arbitrarily large projects.

`SYSGRAF_GENERATOR_RUNTIME` selects the container executable (default `docker`); `SYSGRAF_GENERATOR_IMAGE` selects a locally prepared image with the required profile/toolchain labels. The default profile is `sysgraf-generator-rust-harm:1.100.1-v1`. One resolved image ID is used for both phases. Generated source is never executed on the host. See [ADR 0029](adr/0029-test-first-code-generation.md) for isolation and execution decisions. Installed profiles now supply source/scaffold rules, provider contracts, runtime commands, image requirements, test-output adapters and setup instructions. `generation_profiles` lists bilingual metadata without reading or modifying project content, even when an optional project argument is supplied. The Code panel discovers this catalog and stores an explicit generator choice per project. If that profile disappears, selection clears and generation stays disabled until another profile is chosen. Profile descriptions use literal bilingual text. `browser_generation_profile` selects an installed ID; `browser_generation_state` exposes the catalog and current selection. See [ADR 0030](adr/0030-generator-profiles.md).

`POST /api/generations/{id}/review` requires the exact generation `artifact_hash` and a ready job, and records an idempotent review timestamp. For new jobs, the hash also binds the captured profile descriptor, source/runtime policies, authoring contract and setup instructions. Records without a profile capture retain the previous hash and export representation. The hash includes captured runnable files as well as provider output, provenance and actual execution evidence. `POST /api/generations/{id}/export` requires that hash and prior review, with `format` equal to `tar` or `json`. It returns filename, MIME type, encoding and content; TAR uses Base64, JSON uses UTF-8. Both retain original acceptance tests, app-owned build files, license notices and provenance. Export uses captured files, so upgrades cannot substitute the current scaffold into historical reviewed code. Native `generation_review` and `generation_export` tools use these same handlers.

The Code dialog selects reviewed specifications and persistent generation jobs, displays ordered bilingual case expectations with actual observed results, and exposes source files and execution logs as literal text. Review and download remain separate actions. Drafts/proposals block generation; offline mode blocks generation/review/download. Polling stops when the dialog closes and resumes on reopen. Browser operations mirror the panel through `browser_generations_open/close`, `browser_generation_state/select/specification/generate/review/download/file`. The module is cached as part of the offline shell; server-backed generation history is not an offline write queue.

The Rust/HARM generation prompt includes the exact prepared Cargo manifest, app-owned entry point, crate name, permitted source patterns and reserved paths. Acceptance tests import `sysgraf_generated`; provider output cannot replace the manifest to choose another crate or dependency set. Invalid test-plan or implementation responses retain bounded inspection evidence (`rejected.stage`, error, path summary and candidate JSON up to 2 MiB). Larger candidates are omitted explicitly. Rejected content is rendered as text and is never executed, marked reviewed or exported as runnable code.

A test plan may receive at most two compiler-feedback repairs before a valid red phase. Only the profile-declared compiler failure exit (101 for Rust/HARM) with untruncated output and successful container cleanup is eligible; timeout, signal, setup, inventory and behavioral failures stop the job. Every attempted plan and its execution are checkpointed in `planning_attempts` before another provider call and included in the artifact fingerprint and evidence view. Repair prompts include the reviewed specification, scaffold, prior plan and compiler diagnostics; repaired plans must retain the original case names, section references and bilingual expectations exactly. Source-level assertion semantics still require review. After a compiling plan produces valid red evidence, its acceptance file is immutable for implementation. The implementation phase likewise permits at most two repairs for completed compiler, acceptance-test or full-suite failures. Runtime, inventory, malformed-result, timeout, truncated-output and cleanup failures are not retryable. `implementation_attempts` retains each implementation and execution before the next provider call and participates in the artifact fingerprint and evidence view. Repairs patch the preceding implementation, retaining unchanged modules, while every phase is checked against the original valid-red acceptance file. Rejected provider responses terminate the job rather than being silently repaired.



## Persistent refinement discussions

`POST /api/refinements` creates an empty project-owned discussion; `GET /api/refinements` lists discussions and `GET /api/refinements/{id}` reads a complete transcript. These endpoints use the same project prefix as model APIs. Pass the returned ID as optional `conversation` on `POST /api/proposals/scoped`. Each turn retains its literal request, locale, scope, base revision, job ID, response summary and outcome. The browser starts a discussion lazily on first submission and remembers the selected ID per project.

Before starting a follow-up, reconcile the latest turn with its durable proposal artifact. A ready proposal must be applied or discarded; `POST /api/jobs/{id}/discard` records that decision without changing source. An empty change array with a nonempty summary becomes `answered` for conversation requests, with no Apply action. Independent legacy requests preserve their prior no-change error contract. Provider summaries are bounded to 64,000 bytes. The next prompt contains fresh scoped KCL and the complete discussion with explicit outcomes; unaccepted source is not carried forward as current source. The combined serialized prompt is limited to 2 MB without truncation. Reaching that limit requires narrower scope or an explicitly new discussion.

A per-project refinement action lock serializes conversation changes, acceptance and discard. Dispatched conversation operations and proposal apply/discard finish their checkpoints in owned tasks even if the HTTP caller disconnects; cancelling a request is not an undo operation. Proposal completion publishes its artifact before exposing the result. Transcript reconciliation checkpoints `running → ready → applied/discarded` separately, preventing stale saves from rewriting earlier requests or rolling outcomes back. If a crash interrupts reservation, a running turn without a job becomes interrupted. Persisted running jobs without live owners also become interrupted; neither generation nor acceptance is replayed. A source commit and its applied-status checkpoint are separate filesystem transactions; checkpoint failure reports an uncertain commit and retains revision-conflict protection.

The UI restores requests, summaries, revisions and decisions, including pending proposals for source review. Switching discussions does not discard their proposals. All four language modes localize controls and status; authored/provider text retains its supplied language. The transcript is keyboard-scrollable. HTTP, `sgf`, MCP and WebMCP share creation/list/read and proposal operations, with browser tools for opening or starting discussions. Local disk records are not encrypted and this remains a single-user local application.

## Declarative screen sketches

See [ADR 0020](adr/0020-declarative-screen-sketches.md). `DomainNode.sketch?` and `ScenarioStep.sketch?` contain `UISketch {title: Text, elements: [SketchElement]}`. Elements have a stable nonempty `id` (at most 120 bytes in semantic validation), `kind` (`text`, `field`, `action`), bilingual `label` and optional bilingual example `value` defaulting to empty. The list preserves authored order, allows 0–32 elements and rejects duplicate IDs. Only `view` concepts and occurrences referencing `view` concepts may own sketches. The app-owned schema rejects unknown element fields/kinds; no authored scripts, URLs or HTML are executed.

Occurrence sketches replace the whole default sketch, including when their element list is empty. Missing occurrence sketches inherit the shared concept sketch. No model writes result from projection. Swimlane layout reserves additional card/lane height when sketches are present; previews display the first three elements with an explicit remaining count. The inspector shows the complete concept sketch and each authored override in the active scenario. Both layouts preserve requested language order, and use literal text nodes. Preview text may ellipsize; full inspector text wraps. Illustrated fields/actions are spans inside the selectable card, never nested interactive controls. The offline shell already includes the rendering modules; source data follows the existing project snapshot cache.

Source APIs and their shared `sgf`/MCP tools can author, validate, save and inspect this contract without a separate sketch store. Browser agents select scenarios/cards through existing WebMCP functions. Specification bundles retain sketches as part of their captured nodes/scenarios; generated prose still requires human review.

### Editing sketch values

The card/occurrence inspector exposes existing sketch titles, element labels and example values as ordered bilingual fields. It distinguishes shared concept sketches from authored occurrence overrides. Missing default example maps can be materialized when edited; the editor does not create sketches, elements or overrides implicitly. All edits retain the existing draft/proposal guards, source preview, revalidation after input changes and revision-checked save. Form state makes every field available through the existing browser automation tools.

The KCL AST editor accepts canonical zero-based list indices only when all entries are literal object maps, preserving comments, whitespace and unrelated list entries. It rejects computed entries, comprehensions, unpacking, ambiguous ownership, invalid indices and out-of-range targets. A missing bilingual `value` map may be inserted only into the identified literal sketch element. The shared API/tool batch limit is 256 edits, sufficient for all labels and example values in a 32-element bilingual sketch in one reviewed transaction.

## Structured behavior cases

See [ADR 0023](adr/0023-structured-behavior-cases.md). `Project.behaviors` defaults to an empty map. `BehaviorCase` references one owning context/intent, 1–128 distinct node IDs and up to 32 distinct scenario IDs. The intent must belong to the declared context; referenced scenarios must belong to that intent. Given/Then lists contain 1–32 localized expectations; their English text, the name and When trigger must be nonblank. Case IDs are nonempty and at most 120 bytes. Status is `proposed` or `accepted`, with no execution-result alternatives.

The source ownership index tracks case modules. Context/intent scopes include owned cases, node scopes include directly related cases, and module scopes include authored cases. Referenced concepts, their owners and scenario modules enter read-only context unless independently editable. Scoped changes preserve unrelated cases and existing case ownership. A behavior-only module may add further cases for its existing intents. Catalogs expose only case identity, name and ownership until context is retrieved. Interview proposal guards check case ownership and concept dependencies against retrieved contexts.

Specification catalogs and bounded batches include `behavior` references and their dependency closure; captured JSON and Markdown evidence retain the source record. The inspector renders cases for their owning intent and referenced concepts. Disclosure state survives language changes within a page. The service worker caches the new ES module. Browser automation exposes open/close actions and lists case IDs/open disclosures in browser state. Existing revision-checked source/edit operations remain the authoring API.

### Decision evidence for behavior cases

See [ADR 0024](adr/0024-behavior-decision-traceability.md). `BehaviorCase.decision_ids` defaults to `[]`, with at most 32 distinct canonical `ADR-{interview UUID}-{answer number}` strings. Answer numbering is one-based with at least four decimal digits. Semantic validation rejects malformed or duplicate IDs. Application compilation resolves only referenced interview files and rejects missing, mismatched or unanswered records with `invalid_decision_reference`. This availability check runs outside the whole-workspace cache on hits and misses. Reads do not recover interview jobs or acquire a nested project write lock; atomic interview writes and append-only answer positions preserve existing links.

Interview prompt records include exact ADR IDs with full alternatives and the actual selection. Scoped prompts include linked evidence for focused cases; full-source proposals include their linked evidence. All remain subject to the prompt budget. Specification dependency closure includes linked decisions, so bounded batches cannot silently drop their evidence. Captured exports remain self-contained evidence even if live records later disappear.

Case buttons open the existing Decisions panel and focus the matching record without filtering away alternatives. `browser_decision_open` takes a decision ID in `value`; `browser_state.decision` exposes the focused ID while the panel is open. Invalid IDs fail without changing the panel. Offline case views retain IDs and disable evidence buttons with a reconnect explanation. Source editing, CLI and MCP use the same validation boundary; standalone KCL evaluation cannot verify external project records.

## UTF-8 source positions

The pinned KCL source-position dependency uses a local, licensed patch recorded in [the patch record](rustc-span-upstream.md). Each source file retains cumulative UTF-8 extra-byte counts; character lookup uses binary search independently of query order. Imported source maps construct the same index. Positions inside a multibyte character remain invalid. This changes source-position lookup only: original authored KCL, import restrictions, independent immutable-contract validation and revision guards remain in force. The UTF-8 index costs one u32 per multibyte character plus its initial zero. A second cumulative index stores display widths using one usize per non-narrow character plus its initial zero; binary-searched range differences replace repeated scans within long bilingual lines. Ordinary and imported sources retain the same tab, zero-width and wide-character column semantics. The existing 30-second worker limit remains; cold compilation of very large projects may exceed it.

## KCL config normalization

The pinned semantic compiler uses the [documented local ownership patch](kcl-sema-upstream.md). Recursive config normalization consumes entries already owned by the merge pass, preserving retained subtrees rather than deep-cloning them at every level. Filtering redundant statements retains the remaining statement allocations in order. Initial merge collection, bucket ordering, override/union/insertion rules, node IDs, source metadata and type resolution remain unchanged. This reduces avoidable copying; it does not add incremental compilation or change worker limits.

## Outline relationship lookup

Each Outline render builds one endpoint index from the current model's complete relationship set, then looks up each visible concept. The index retains source order, parallel links and both incoming/outgoing relationships; self-links occur once. It is rebuilt after model changes, so proposals, saved edits and locale changes cannot reuse stale link data. Labels still use literal text rendering.

Map transforms remain ordinary CSS transforms for pan/zoom. The world container does not request permanent compositor promotion: Chromium tracing found substantial layer-construction cost on the synthetic 6,000-concept map. The browser chooses compositing; all cards and relationships remain in the DOM. No viewport culling, source changes or model-size bypass is involved.


## Relationship creation and removal

POST `/api/relationships/create/preview` and `/save` take `revision`, stable `id`, target KCL `file`, node IDs `from`/`to` and localized `label`. The corresponding `/api/relationships/remove/preview` and `/save` take `revision` and relationship `id`. All routes support the existing project prefix. Preview returns exact changed modules and the candidate model without publishing; save uses the shared revision-checked transaction and history.

The server obtains the original validated model from the exact-source-revision cache (compiling it in an isolated worker on a miss) and derives the permitted change. A candidate worker edits source and compiles only the resulting workspace. The server compares its entire model with the expected result before returning a preview or publishing. A create inserts into a literal relationship map in the selected module, creating `relationships.k` by default. A removal requires exactly one authored declaration. AST positions delimit the declaration; adjacent separators are removed while neighboring comments remain. Dotted declarations retain an empty parent map. Computed/ambiguous ownership is rejected. The resulting complete model must equal the original plus/minus exactly the requested relationship; computed side effects and domain-invalid changes fail. Each worker retains the 30-second deadline and 16 MiB serialized-input limit. Only source and command metadata cross the candidate-worker boundary; the baseline model is not serialized into that request. Linked decision evidence is checked even on cache hits. Standalone `sgf-model --relationships` and `--scenarios` retain full baseline-and-candidate validation; the internal candidate modes cannot publish files. See [ADR 0032](adr/0032-structural-validation-reuse.md).

The inspector offers Add relationship and per-link Remove actions, with ordered bilingual labels, endpoint selectors and advanced source ID/module fields. Both use the existing review dialog and publish its exact reviewed source. Draft/proposal/offline guards, input invalidation, stale-revision rejection and focus restoration remain shared. Removal leaves concepts and scenario transitions intact; a now-empty authored module remains valid source. The shared catalog exposes four native preview/save tools and two browser form open actions, using existing form inspection/edit/review/save actions. See [ADR 0027](adr/0027-relationship-commands.md).

## Scenario structure commands

POST `/api/scenarios/steps/create/preview` and `/save` take `revision`, `scenario`, stable `id`, existing concept `node`, whole-number `order` (1–100000) and localized `description`. Transition creation at `/api/scenarios/transitions/create/preview` and `/save` takes `revision`, `scenario`, `id`, occurrence IDs `from`/`to` and localized `label`. Removal at `/api/scenarios/{steps|transitions}/remove/{preview|save}` takes `revision`, `scenario` and `id`. All support project prefixes and shared native tool dispatch.

The isolated worker changes literal scenario maps and evaluates the candidate. The server derives the permitted effect and incident transition IDs from the validated baseline, and requires the complete candidate model to equal that effect. Step removal includes all incident scenario transitions, including self-loops, but preserves domain concepts, domain links, other scenarios and remaining order values. Dotted removals preserve empty parent maps. Ambiguous/computed ownership fails rather than reconstructing authored source. Preview, publication, backups and stale-revision handling reuse the relationship-command boundary and worker deadline.

The scenario toolbar opens an occurrence form even for an empty scenario. Inspector controls open connection creation and occurrence/connection removal. Forms retain the shared source review, draft/proposal/offline guards and language order. Four browser open actions use the existing form inspection, field update, validate and save actions. Eight native preview/save tools expose the same behavior through `sgf`, MCP and WebMCP. See [ADR 0028](adr/0028-scenario-structure-commands.md).

## Background model operation transport

`operation_start` accepts `{tool, arguments}` with an optional outer `project`. Its closed tool enum covers workspace/model reads, source and field previews/saves, structural relationship/scenario previews/saves and scope previews. Nested project selection and recursive operation starts are rejected. `operation_get` and `operation_cancel` accept `{id}`; `operation_list` returns metadata without large result payloads. Records contain `id`, `tool`, `status`, `can_cancel`, and either terminal `result` or `error: {status, error, detail}`. Status progresses from `queued` to `running` and then `succeeded` or `failed`; cancellation produces `cancelled`. Reads and previews remain cancellable while running, but saves become non-cancellable when they obtain an execution slot.

The registry shares two slots and eight records across projects, evicts only terminal records under capacity pressure, and rejects new work when all records are active. Result JSON is capped at 32 MiB. Failure diagnostic text is capped at 64 KiB on a UTF-8 boundary with an ellipsis; the original error code and HTTP status remain intact. Records and results disappear on restart. Existing domain handlers perform all validation and persistence. Worker calls inside queued operations have a 240-second deadline, while direct requests keep 30 seconds. HTTP arguments cannot choose a deadline or executable. The CLI/MCP client submits one operation and polls; transport loss does not resubmit it. The browser shows the cached model during loading and keeps source actions disabled until readiness is resolved. See [ADR 0034](adr/0034-background-model-operations.md).
