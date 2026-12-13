# Changelog

Versions are sequential release numbers, not semantic-version compatibility promises. Each entry describes what users can do differently and what still needs work.

## v0.0.67 — 2026-12-13

- Keep completed background results available until retrieved, even while another project loads repeatedly. Fresh unread results now protect their queue slots instead of disappearing before the next poll.
- The queue remains bounded: unread results become eligible for eviction five minutes after completion, and a full protected queue reports busy before starting new work. Results remain temporary and do not survive a server restart.

## v0.0.66 — 2026-12-13

- Remove a screen sketch through the reviewed editor, or remove an occurrence override to restore the shared sketch. Undo pending removal without losing unsaved form changes; independent overrides remain intact.
- The same optional-sketch removal is available through CLI, MCP and WebMCP, with revision checks and source preservation. Keyboard, touch and all four language modes are covered by regression checks.

## v0.0.65 — 2026-12-13

- Expanded regression coverage for recorded interview decisions across CLI, both MCP protocols, native WebMCP and fallback. Checks preserve all alternatives, the actual nonrecommended choice, bilingual exports and the decision links used by behavior specifications after model application and reload.

## v0.0.64 — 2026-12-13

- Expanded regression checks for assistant session overrides across CLI, both MCP protocol versions, native WebMCP and fallback. The checks verify response attribution, unchanged application defaults and reopening the same discussion after reload, using isolated Codex/AGY/Claude fixtures.

## v0.0.63 — 2026-12-13

- Inspect every blocker when a widely shared concept cannot be removed. Long reference lists now have localized page controls, counts and exact paths, available through the UI, CLI, MCP and WebMCP.
- Large removal errors retain valid JSON summaries instead of truncating a reference list mid-string. Complete reports use revision-checked reads; stale reports never authorize a save.
- Strengthened rejection tests for computed side effects and unavailable, failed, malformed or timed-out model workers. Referenced concepts still require explicit source/reference edits; removal does not cascade.

## v0.0.62 — 2026-12-13

- Remove unused concepts through an accessible, bilingual source-review dialog or CLI/MCP/WebMCP. Cancellation preserves the model; saves retain history and reject stale revisions.
- See which relationships, concepts, scenarios or behavior cases still reference a concept. Referenced or ambiguously authored concepts require reference edits or coordinated source changes; removal never silently cascades.
- Native/facade removal refreshes all model views and recovers selection and keyboard focus.

## v0.0.61 — 2026-12-13

- Read-only automation polling no longer covers the model with notifications. Successful external actions receive a localized acknowledgement without raw tool names, including in Japanese views.
- Failed requests no longer announce success, and pending actions wait for execution before acknowledgement. Background jobs retain their separate progress status.

## v0.0.60 — 2026-12-13

- Create contexts, concepts and relationships in existing literal KCL modules even when their top-level collection has not been declared yet. A context-only module can now grow concepts and event subscriptions through the same reviewed creation commands.
- Existing literal maps are reused, comments and neighboring declarations are preserved, and computed or ambiguous ownership still fails explicitly. Preview isolation, full-model validation, backups and stale-revision protection remain in place.

## v0.0.59 — 2026-12-13

- CLI, MCP and WebMCP can create UI concepts with declarative screen sketches. Previously, the tool catalog advertised sketches but rejected every nonempty sketch before model validation.
- The shared input schema now describes bilingual titles, ordered text/field/action elements and optional example values. Regression checks cover preview isolation, persistence/reload, stale writes, literal text rendering and rejection of duplicate element identifiers across all five adapter paths. Sketches remain illustrations, not executable forms.

## v0.0.58 — 2026-12-13

- Regression checks now exercise coordinated module authoring, deletion/restore, historical source recovery and stale-draft preservation through CLI, both MCP protocol paths, native WebMCP and fallback. They verify saved files, graph changes and browser drafts.
- These checks use isolated synthetic projects and the real KCL worker. Application behavior is unchanged; complete automation coverage and absence of all possible regressions are not claimed.

## v0.0.57 — 2026-12-13

- Rust API tests now launch the KCL worker from their active build directory. Coverage runs record worker-side execution instead of silently using an uninstrumented debug binary; custom target/profile tests use the corresponding worker too.
- This improves regression evidence without changing app behavior. Browser and generated-application execution remain outside the Rust coverage report; full test coverage is not yet established.

## v0.0.56 — 2026-12-13

- Regression checks now exercise occurrence-removal review, combined draft preview, decision review, generation selection/closing, specification input selection and specification pagination through CLI, both MCP protocol paths, native WebMCP and fallback. They verify actual dialog state, selection, keyboard focus and saved-model preservation.
- These checks use synthetic assistant and generator-runtime fixtures. They do not establish real-provider/compiler behavior or complete coverage of every automation tool; application behavior is unchanged.

## v0.0.55 — 2026-12-13

- Create screen sketches and independent occurrence overrides from the inspector. Add, remove, change type and reorder text, field and action illustrations with keyboard/touch controls and bilingual editing.
- Review and validate source before saving. Shared screens and other occurrences retain their content; an empty override intentionally displays an empty screen. CLI/MCP source edits and browser automation expose the same operations.
- Structural edits replace the selected sketch value, including any expressions/comments inside it. Removing the optional sketch to restore inheritance still uses source or assistant editing. Sketches remain illustrations, not executable forms.

## v0.0.54 — 2026-12-13

- Code-generation planning and implementation now receive the original interview decisions and structured behavior cases captured with the reviewed specification, including alternatives, recommendations, actual answers and proposed/accepted status. The evidence also remains available during repairs.
- Unselected alternatives and proposed cases are context, not automatically approved requirements. Complete evidence counts toward the existing prompt-size limit; oversized generation inputs fail explicitly. Large-project generation batching remains unfinished.

## v0.0.53 — 2026-12-13

- The workspace language selector's accessible name follows the selected interface language, including Japanese-first bilingual mode and reloads.
- Offline reconnection messages refer to the assistant rather than naming Codex, so they also apply when AGY or Claude is selected.

## v0.0.52 — 2026-12-13

- Offline projects show a persistent status message above the model, including on narrow touch screens where the header status is hidden. The message supports all four language modes and clears after a successful reconnection. Source drafts remain editable; validation and saving require the local server.
- Cached startup keeps source actions disabled until the fresh workspace arrives or offline recovery completes, avoiding a brief enabled state that could lose an early click.

## v0.0.51 — 2026-12-12

- Find scenarios by ID, translated name/description, owning use case or context from a compact search control beside the scenario picker. The current flow stays selected while filtering, including when no results match. Search works with cached offline models and resets on reload without losing the selected scenario.
- CLI, MCP and WebMCP can search or close the picker and inspect matching IDs. Keyboard, bilingual, touch and accessibility checks cover a synthetic thousand-scenario fixture; this does not establish whole-project compilation performance.

## v0.0.50 — 2026-12-12

- Native WebMCP failures retain machine-readable error codes and details alongside translated messages. Failed background operations also return their operation ID, so browser agents can recognize stale revisions and inspect the original result without parsing translated prose. Uncoded failures remain text-only.
- The automation guide now documents all five model views and their exact CLI/MCP/WebMCP values, with a swimlane command example. Label visibility is documented separately from view selection.

## v0.0.49 — 2026-12-12

- Browser agents can open and close Preferences from the project-entry screen before opening a project. The commands use the same dialog as the manual button, support all four language modes, and leave the saved assistant preference unchanged.

## v0.0.48 — 2026-12-12

- Batch field edits reuse parsed source for unchanged modules, avoiding a full-project reparse for every field. Changed modules are reparsed before later edits so inserted bilingual labels and shifted source positions remain correct.
- The reuse lasts only for one request and is released before final validation. Complete KCL/schema validation, ambiguity checks, revision conflicts and source preservation remain required; this does not establish a large-project latency guarantee.

## v0.0.47 — 2026-12-12

- Edit a bounded context’s English and Japanese names from the context navigation, review the exact KCL changes, and save without changing IDs or references. Additional authored translations and unrelated source remain intact.
- Open the same reviewed form through browser automation; native CLI/MCP callers use the existing model-edit operations. The form supports all four language modes, keyboard focus return and touch layouts. Computed or ambiguous source still requires source editing.

## v0.0.46 — 2026-12-12

- Create bounded contexts directly, including in an empty project. Enter English/Japanese names, review the KCL, and save; the workspace focuses the new context so you can add concepts immediately.
- Use the same creation through `sgf`, MCP, WebMCP and cancellable model operations. Reject duplicate IDs, stale revisions, unsafe filenames and changes to unrelated model data while preserving source comments and backups.
- Context creation supports keyboard focus return, all four language modes and touch layouts. Context removal and richer contract editing remain source/assistant workflows.

## v0.0.45 — 2026-12-12

- Keep relationship labels clear of adjacent cards in dependency and authored swimlanes. Horizontal gaps accommodate the displayed language text; vertical labels sit between rows, including bilingual meetings and narrow screens.
- Preserve compact timelines when labels do not need extra room. Long horizontal labels can widen the scrollable timeline; arbitrary crossing relationships are not automatically rerouted.

## v0.0.44 — 2026-12-12

- Render large-map card details near the viewport while retaining every concept button, accessible name and connector. Panning and keyboard focus reveal details; selected cards remain populated. Other views retain their existing rendering.

- Reduce temporary allocations during KCL union subtype checks. A local thousand-use-case fixture compiled approximately 10–16% faster in two comparisons with identical output; cold compilation remains substantial and still evaluates the whole workspace.
- Preserve model validation, source diagnostics and revision checks, with allocation regression tests and comparisons against the original subtype checker.

## v0.0.43 — 2026-12-12

- Keep large loaded models available offline using project-scoped IndexedDB snapshots. Migrate older browser snapshots only after a successful cache write, and preserve full source and model content.
- Report browser storage failures without treating a successful server save as failed. Browser quota and eviction still apply; drafts remain in their existing browser storage.

## v0.0.42 — 2026-12-12

- Add DDD concepts through a bilingual, keyboard-accessible form with source review. Choose a bounded context, inherit or change the focused intent, and create event handlers together with an event subscription.
- Use the same atomic creation command through HTTP, `sgf`, MCP and WebMCP, including background operations. Preserve unrelated source and reject duplicate IDs, invalid references and stale revisions. Creating contexts and deleting concepts remain source/assistant workflows.

## v0.0.41 — 2026-12-12

- Start project-wide discussions that exceed the full-source prompt budget from a catalog, then let the selected CLI request complete source modules. Keep drafts, discussion history, revision checks and explicit proposal acceptance; reject edits to unread modules and overrides of their declarations.
- Inspect the source context prepared for each assistant prompt from the chat, including after reload and through the proposal API/CLI/MCP. Retrieval is bounded to eight responses and the existing 2 MB prompt limit; dynamic KCL, oversized modules/catalogs and long histories can still require narrower scope.

## v0.0.40 — 2026-12-12

- Keep only the latest successful model-load notice so repeated reads do not stack completed messages above the diagram. Active work, errors, cancellations and save notices retain their existing handling; replaced notices do not delete server results.
- Strengthen decision-export regression checks for complete alternatives, actual choices, bilingual ordering, single-decision filtering, project isolation and corrupt records. This release adds verification of existing export behavior.

## v0.0.39 — 2026-12-12

- Keep model-operation notices compact on phones so bilingual descriptions leave more room for the diagram. Status text, cancellation and 44-pixel dismissal controls remain available.

## v0.0.38 — 2026-12-12

- Give mobile workspace titles the full width, wrap actions beneath them with 44-pixel touch targets, and keep scenario selection beside its add-step action. Bilingual headings and descriptions stay visible with more room for the diagram.

## v0.0.37 — 2026-12-12

- Show the active scenario name and description in authored Swimlanes, and the focused use-case name in Map, Outline, Tree and Cards. Clearing focus restores the context heading; all four language modes follow the same scope.

## v0.0.36 — 2026-12-12

- Run model loading and direct-edit previews/saves as bounded background operations with visible progress. Keep the cached model visible while loading; allow cancellation of queued work and running previews, while protecting a save once publication begins. CLI, MCP and WebMCP use the same operation handlers.
- Preserve original validation and conflict errors, with bounded diagnostic text. Operation records are held in memory and may be evicted; connection loss never automatically retries a save. Large models still require whole-project KCL evaluation, now with a 240-second worker budget for queued operations.

## v0.0.35 — 2026-12-11

- Avoid parsing project source twice during KCL evaluation by executing the syntax trees already checked for restricted imports. Preserve native diagnostics, independent app-schema validation and existing worker limits. Whole-project evaluation can still exceed the deadline on large models.

## v0.0.34 — 2026-12-11

- Reuse the validated source revision when previewing relationship and scenario changes, avoiding a second baseline compilation inside the edit worker. Keep exact whole-model checks, literal source ownership, stale-revision rejection and backups. Large candidates still compile as a whole with the existing 30-second and 16 MiB worker limits.

## v0.0.33 — 2026-12-11

- Reduce repeated copying while KCL merges project modules, preserving authored source, merge behavior and diagnostic locations. Large projects still compile as a whole under the existing 30-second deadline; this does not guarantee a particular project capacity.

## v0.0.32 — 2026-12-11

- Explain oversized model evaluation input in English and Japanese instead of reporting a broken pipe. Check the unchanged 16 MiB limit before starting evaluation, indexing or edit workers; preserve source files and browser drafts when the limit is exceeded.
- Keep assistant text fully opaque throughout its slide-in animation so intermediate frames preserve contrast; reduced-motion mode still disables the animation.

## v0.0.31 — 2026-12-11

- Reduce repeated source-position work when compiling long bilingual KCL lines while preserving diagnostic columns and authored source. Whole-project semantic evaluation and the existing 30-second deadline remain; this is not a guarantee for arbitrarily large projects.

## v0.0.30 — 2026-12-11

- Keep shared scenario concepts visible when switching a focused use case from Swimlanes to Map, Outline, Tree or Cards. Repeated occurrences appear once in concept views, preserving selection, original ownership and explicit context/search filters.

## v0.0.29 — 2026-12-11

- Choose Codex, AGY or Claude Code in Preferences, and override the CLI for an individual architecture discussion or user-story interview. Preserve engine attribution and keep in-flight generation jobs on their captured engine.
- Start discussions from the displayed use case, scenario, selected element or bounded context. Distinguish focused and project-wide conversations; show when navigation differs from an existing discussion and offer a new discussion for the current view.
- Keep the assistant controls and composer visible on phone screens, with scrolling for short landscape windows. Local CLI authentication and availability remain the user's installed tools' responsibility; no silent provider fallback.

## v0.0.28 — 2026-12-11

- Discover installed code generators through the UI, CLI, MCP and WebMCP. Keep an explicit generator choice per project, with bilingual descriptions and no silent fallback when a profile disappears.
- Separate generator source rules, scaffolds, runtime commands and test-output adapters from shared review and red/green safeguards. New artifacts capture their generator contract; historical exports remain independent of installed profiles.
- Rust/HARM remains the only production generator. The alternate profile is a protocol test fixture; external plugin installation, new production languages and large-project generation remain unfinished.

## v0.0.27 — 2026-12-11

- Generate Rust/Axum/Maud/HTMX code from an explicitly reviewed specification. Observe compiled acceptance tests failing before implementation, rerun the same tests afterward, and inspect bilingual expectations, source and actual execution evidence in the Code panel.
- Retain generation history, bounded compiler/implementation repair attempts and rejected output inside each project. Review and export the exact tested files through the UI, `sgf`, MCP or WebMCP without changing the KCL model.
- Run generated code in fresh, offline, resource-bounded containers with a pinned image, fixed dependencies and no host project mounts. Ship the runtime build context and preserve original tests, scaffold files and provenance in downloads.
- The initial profile requires local Codex plus a prepared Docker/Podman runtime. A public task example passed real generation, browser checks and exact-file export; this is not clinical validation or a guarantee for arbitrary generated applications. Additional generator profiles/plugins, arbitrary dependency sets and large-project code batching remain unfinished.

## v0.0.26 — 2026-12-11

- Keep scrolled and keyboard-focused timeline cards clear of sticky lane names and time headers. Responsive scroll insets follow the lane width, preserving readable bilingual cards on phone-width screens without changing the model or its sequence.

## v0.0.25 — 2026-12-11

- Add repeated occurrences and connections to a scenario from the UI, CLI, MCP or WebMCP, with bilingual descriptions, explicit sequence positions and KCL review before saving.
- Remove an occurrence together with its incident scenario connections while retaining shared concepts, other scenarios and the remaining sequence. Remove individual connections without inventing replacement paths.
- Preserve source ownership, backups and revision checks. Computed or ambiguous declarations require source editing; creating new domain concepts remains a separate workflow.

## v0.0.24 — 2026-12-11

- Guide Codex to use explicit KCL constructors for complete new records, while preserving existing source and partial augmentations. This can reduce inference work in large models; full-project compilation and its limits remain.
- Keep focused context selection precise for literal app-schema constructors, and allow direct text edits inside typed sketch elements without rewriting their surrounding source. Computed/custom forms retain conservative handling.

## v0.0.23 — 2026-12-11

- Add or remove domain relationships from the inspector, with bilingual labels, endpoint selection and explicit KCL review before saving. The same commands are available through CLI, MCP and WebMCP.
- Preserve unrelated source and concepts; reject stale saves, ambiguous/computed ownership, unrelated computed effects and invalid event-handler subscriptions. Empty modules remain after removal; concept and occurrence creation/removal still require source or assistant workflows.

## v0.0.22 — 2026-12-11

- Let the browser choose map compositing instead of keeping a permanent layer hint; large maps become usable sooner without dropping cards or connections.
- Index relationships once when rendering Outline, avoiding a full relationship scan for every concept. Preserve link order, incoming/outgoing links and single self-link entries. Large-project compilation and initial map rendering still need further work.

## v0.0.21 — 2026-12-11

- Correct UTF-8 source positions when lookups advance from a multibyte character, including imported source maps. Avoid repeatedly scanning earlier Unicode characters during KCL parsing.
- Preserve readable Japanese source and the same compiled models. Large-project cold compilation can still exceed the validation deadline; this change is not a complete scale guarantee.

## v0.0.20 — 2026-12-11

- Check the current changelog heading before publication so a missing release date is caught by CI.

- Give Codex the prior model-validation diagnostic when retrying a failed interview, including across further clarification questions. Preserve recorded answers and project metadata; corrected proposals still require explicit acceptance. Provider stderr is excluded from retry context.

## v0.0.19 — 2026-12-11

- Link behavior expectations to recorded interview decisions. Open the exact ADR from a case to inspect every alternative and the actual choice, including choices that differ from the recommendation.
- Validate linked answers within the project, retain their evidence in scoped refinement and specification batches, and give interview generation stable decision IDs. Cached models still recheck record availability.
- Decision IDs remain visible offline; opening the interview evidence requires reconnection. Links record provenance, not proof that a case correctly interprets a decision or that a test has run. KCL with decision links requires its project interview records.

## v0.0.18 — 2026-12-11

- Store structured Given/When/Then behavior expectations in KCL, with validated context/intent ownership and concept/scenario references. Inspect cases beside related concepts in all four language modes, including offline.
- Carry case dependencies into scoped refinement and specification exports. CLI/MCP/WebMCP share the same source operations and browser disclosure controls. Cases describe proposed or agreed expectations; they are not executed tests, and typed fixtures/code generation remain unfinished.

## v0.0.17 — 2026-12-11

- Model value objects, external systems and event handlers as distinct DDD roles in all views and language modes. Handlers require an incoming domain event; subscriptions remain ordinary shared graph links. The legend follows the types actually visible in the selected view and filters.
- Preserve subscribed event evidence in scoped edits and bounded specification generation. The public shipping example demonstrates the roles. Runtime delivery guarantees and typed payload contracts remain future work.

## v0.0.16 — 2026-12-11

- Reuse validated models when project source has not changed, reducing repeated reads while preserving external-edit detection and revision checks. Retention is bounded; cold compilation and browser rendering are unchanged.
- Keep KCL model evaluation free of JSON/YAML file-writing helpers. Pure encoding, decoding, validation and JSON merging remain available; whole serialization modules cannot be passed as values.

## v0.0.15 — 2026-12-11

- Edit existing screen sketch titles, element labels and example values from the card or occurrence inspector, including English/Japanese pairs and previously empty examples.
- Preserve comments and other elements while editing literal KCL lists. Keep the same validation, source review, revision checks and CLI/MCP/WebMCP operations; support up to 256 edits in one batch for full bilingual sketches.
- Sketch/element creation, deletion and computed list editing still use the source or assistant workflow.

## v0.0.14 — 2026-12-11

- Show declarative screen sketches in swimlanes, with ordered text, fields and action illustrations. Reuse a shared screen while showing different before/after sketches at its scenario occurrences.
- Keep bilingual sketch columns, safe literal rendering, complete inspector content and offline viewing. The public task example demonstrates three screen states. Existing project source is preserved.
- Sketches are illustrations, not executable forms. Richer layouts and a dedicated visual sketch editor remain unfinished.

## v0.0.13 — 2026-12-11

- Keep refinement discussions inside their project, with complete requests, scopes, source revisions, summaries and apply/discard outcomes. Follow-ups use current scoped KCL alongside earlier decisions.
- Reopen discussions and pending proposals after reload, switch discussions, and receive explanations without an unnecessary Apply action. Expose these actions through HTTP, `sgf`, MCP and WebMCP.
- Retain proposal artifacts across server restarts and report interrupted work without replaying generation. Reject oversized combined context explicitly; provider calls remain ephemeral, and complete history is not silently summarized or truncated.

## v0.0.12 — 2026-12-11

- Describe each scenario occurrence directly in English and Japanese, including steps that had no authored description. Repeated appearances of a screen can explain different states without changing their shared concept or other occurrences.
- The same fields are available through browser automation, with validation, source review, revision checks and touch/keyboard support. Clearing both descriptions restores the shared concept description in the timeline.

## v0.0.11 — 2026-12-11

- Generate persistent, project-owned specification drafts through local Codex using bounded semantic batches. Retain exact KCL/model inputs and all interview alternatives and answers with revision and provenance fingerprints.
- Reject unknown references and incomplete source coverage; keep generated text explicitly unreviewed. Expose generation, status, listing and complete source bundles through project HTTP APIs, `sgf`, MCP and WebMCP.
- Review generated specifications in all four language modes, inspect captured evidence from citations, and download self-contained Markdown or complete JSON bundles. Record review against the exact artifact fingerprint; clearly identify earlier captured revisions. Keep all panel actions available to browser agents. Preserve citation focus while other generation jobs run, and move keyboard focus to newly revealed sections during pagination.
- Limits: semantic batches do not extract arbitrary KCL checks; a single oversized record fails explicitly. Structural reference coverage does not certify prose, and generated test descriptions are not executed tests. Typed contracts and code generation remain unfinished.

## v0.0.10 — 2026-12-11

- Edit card names, descriptions and properties with ordered English/Japanese fields. Validate and review source changes before saving; preserve unsaved form values on revision conflicts.
- Change relationship endpoints and bilingual labels from the inspector. Edit scenario occurrence order/referenced concepts and transitions between repeated occurrences; redraw all projections from the same model.
- Preserve authored KCL outside selected values using AST source locations. Insert missing literal-map fields, reject ambiguous/computed ownership, and validate complete edits in an isolated worker before atomic publication.
- Expose direct edits and all form controls through HTTP, `sgf`, MCP and WebMCP. Retain source drafts by requiring their resolution before direct UI editing.
- Limits: create/remove concepts, properties or occurrences through source or the assistant; scenario occurrence descriptions still use source editing. Compilation remains whole-project, and typed design artifacts, specification export and code generation remain unfinished.

## v0.0.9 — 2026-12-11

- Generate a story across multiple KCL modules, including replacements and explicit deletions within retrieved context ownership. Validate and accept the whole change set atomically.
- Review every interview source change in a read-only before/after dialog; preserve editor drafts during review and acceptance. Older single-file interviews remain readable and applicable.
- Open interview source review through `browser_story_review` in CLI, MCP and WebMCP.
- Replace a timing-dependent concurrency test with an explicit synchronization signal.
- Limits: context retrieval still uses whole-project compilation/indexing; typed artifact schemas, visual editing, specification export and code generation remain unfinished.

## v0.0.8 — 2026-12-11

- Start story interviews with a compact model catalog; Codex retrieves relevant bounded-context source as needed instead of sending every module before the first question.
- Retain revision-bound retrieval manifests alongside the complete interview and decisions. Inspect them through the existing interview API, CLI and MCP functions.
- Reject non-expanding/unknown context requests and proposal changes or references outside retrieved contexts; preserve project metadata.
- Limits: catalogs and expanded prompts still have a 2 MB cap, dynamic KCL may require all source, and local validation/indexing still operates on the full project. Story generation still proposes one new module.

## v0.0.7 — 2026-12-10

- Follow authored scenarios in Swimlanes: repeat a screen, command or read model at multiple logical steps while retaining one shared domain concept.
- Represent parallel steps and return transitions, preserve scenario choice across reload/offline use, and control it through CLI, MCP and WebMCP.
- Validate scenario ownership/references and protect unrelated workflows during scoped Codex changes. Proposal summaries now include scenario-only changes.
- Try the bundled sign-in journey or the public task lifecycle example.
- Limits: step numbers represent logical order, not elapsed time. Sequence changes still use KCL or the assistant; visual reordering and generated UI wireframes remain unfinished.

## v0.0.6 — 2026-12-10

- Choose a project, bounded context, intent, element or module as the assistant's editing scope; inspect included and omitted source before sending.
- Review and apply validated multi-module Codex proposals, including browser drafts, while preserving newer local edits.
- Inspect before/after source without replacing editor drafts; use scope selection and review through CLI, MCP and WebMCP.
- Make the scrollable user-story list keyboard accessible.
- Limits: dynamic KCL can require full source context, the 2 MB prompt cap still applies, and scope preparation still compiles the whole project. Initial interviews retain their existing protocol.

## v0.0.5 — 2026-12-10

### Added

- Review, validate and save coordinated KCL module changes together; move concepts between modules without intermediate invalid saves.
- Mark modules for deletion or restore them before saving. Pending changes survive browser reload and preserve newer edits made during a save.
- Use the same change-set operations through `sgf`, MCP and WebMCP, with revision conflicts, complete-workspace validation and source history.

### Reliability

- Publish multi-module changes through one atomic directory exchange. Readers see a complete generation; unsupported filesystems fail before publication.
- Persist source history through a synced temporary file before publication. Report post-publication synchronization failures explicitly.

### Known limitations

- Multi-module staging copies the model directory and requires filesystem support for atomic directory exchange. Interrupted staging directories have no automatic cleanup yet.
- Codex still proposes one module at a time. Scoped multi-module AI proposals, external concurrent writers and multi-server transactions remain future work.

## v0.0.4 — 2026-12-10

### Added

- Explore bounded contexts and their intents in a collapsible Tree, or browse the same elements in a responsive Cards view.
- Preserve filters, selection and bilingual ordering across all five presentations; use the new views offline.
- Expand/collapse tree groups with touch, keyboard, CLI, MCP or WebMCP; collapsed groups are remembered per project.

### Fixed

- Skip-to-model navigation now focuses the active presentation, including Outline and Swimlanes.

### Known limitations

- The tree describes context ownership and intent membership; it does not infer a call hierarchy. These projections do not add manual sequence editing or browser virtualization.

## v0.0.3 — 2026-12-10

### Added

- Explore the same model as an event-modeling swimlane timeline: element types vertically, logical flow sequence horizontally, with branch and loop connections.
- Distinguish read models from UI screens in KCL, Codex prompts and diagram colors.
- Keep selection and use-case filters across views, remember the view per project, and scroll timelines with touch or keyboard controls.
- Use bilingual cards, offline viewing and `browser_view` automation in Swimlanes.
- A public task-lifecycle example demonstrates UI → command → event → read model → UI.

### Known limitations

- Timeline steps are derived from dependencies rather than recorded timestamps. Repeated scenario occurrences, interactive wireframes and manual sequence editing remain future work.

## v0.0.2 — 2026-12-10

### Added

- Native KCL model source and an isolated Rust evaluator replace the CUE runtime; no Go installation is needed.

- Create and open projects from the first screen. Each project keeps its own KCL, revision history, interview records, jobs and browser drafts.
- Start a use case with a user story. Codex asks one question at a time, offers choices with one explained recommendation, and accepts a free-text answer.
- Resume interviews after reload, retry interrupted runs, and review validated KCL and the proposed graph before applying.
- Review every answered interview question as a project ADR, retaining all alternatives, recommendation reasons and the actual choice. Export Markdown/JSON with stable decision IDs and behavior-specification seeds.
- Browser-agent registrations are released on navigation, preventing rapid browsing from exhausting the tab limit.
- Project and interview operations across `sgf`, MCP and WebMCP, including browser-agent project creation and navigation.
- Project-scoped offline snapshots and recovery of chat/automation after reconnecting.

### Known limitations

- This increment implements project ownership and interviews. Swimlane/tree/card projections, typed design artifacts, dependency-selected context, specification export and code generation are still planned.
- Interviews currently add one flat KCL module and send the complete project source, with a 2 MB context limit. Large-project performance is not yet established.
- Interview answers persist locally; the older single-module refinement jobs remain in memory and are lost on server restart.
- Hosting, Windows packaging, signing, manual screen-reader review and measured complete coverage remain outstanding.

## v0.0.1 — 2026-12-10

### Added

- A local Rust architecture workspace with an intent-led clinical-platform example.
- Context and intent filtering, search, graph pan/zoom, element inspection, and an accessible outline.
- Modular CUE source editing, validation, draft recovery, revision checks, and local history backups.
- Local Codex CLI proposals with validated CUE, graph preview, explicit apply/discard, and change counts.
- English/Japanese interface and example labels, keyboard interaction, reduced-motion support, and offline model viewing.
- Downloadable local bundles, contributor and architecture docs, screenshots, test pipeline, and sequential-release automation.

- Bilingual meeting views: English/Japanese side-by-side cards in either order, with explicit missing-translation states.
- `sgf` CLI, stdio SysGraf MCP server, and progressive native WebMCP support share a validated feature catalog and an acknowledged browser control bridge.

### Known limitations

- This is a local preview; sysgraf.com hosting is planned and not deployed by this release.
- CUE composition is currently one package of flat files. Versioned packages, incremental validation, and very-large-model benchmarks are future work.
- Edit through CUE or Codex; visual element creation and persisted drag layout are not implemented.
- Chat changes one module at a time, sends the workspace to the CLI's provider, and has a 2 MB context limit.
- Windows packages and signed/notarized macOS applications are not yet available.
- Automated tests cover defined behavior; manual assistive-technology and linguistic review remain necessary.
