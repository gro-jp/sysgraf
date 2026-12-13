# Automate SysGraf

The app, `sgf` CLI, SysGraf MCP server, and WebMCP share one tool catalog. Model operations use the same KCL validation, revision checks, and backups as the UI. Browser operations control an actual open tab and wait for its acknowledgement. Read-only requests stay quiet. A successful external action shows a localized acknowledgement; background work still has its own progress state. Internal tool names stay in the automation protocol rather than the user-facing notice.

![A localized external-action acknowledgement in the Japanese–English view](screenshots/automation-notice-ja-en.png)

## Terminal

Release archives include `sgf` alongside `sysgraf`. From the extracted folder:

```sh
./sgf serve
```

In another terminal:

```sh
./sgf tools
./sgf workspace_get
./sgf preferences_get
./sgf browser_list
./sgf browser_locale --json '{"value":"en-ja"}'
./sgf browser_view --json '{"value":"swimlane"}'
./sgf browser_context --json '{"value":"identity"}'
./sgf browser_source_open --json '{"value":"identity.k"}'
```

Put `sgf` on your PATH if you prefer running it without `./`. For a source checkout, use `cargo run --bin sgf -- tools`. `sgf serve` uses the current directory as the workspace unless `SYSGRAF_ROOT` is set. A copied CLI alone is a client, not a complete application bundle.

Every tool accepts `--json`, `--file path.json`, or `--stdin`. `sgf call TOOL` is an equivalent spelling. Output is JSON; failures are JSON on stderr and exit status 1. Help is `sgf help`. `--url http://127.0.0.1:3000` or `SYSGRAF_URL` selects a local server. External URLs, proxies and redirects are not supported.

Use `sgf project_list` or `sgf project_create --json '{"name":"Appointments"}'` first. Pass `--project <id>` (or `SYSGRAF_PROJECT`) on subsequent commands, including `mcp`, to set the default project. Individual tool arguments may override this with `project`. With no selection, model operations retain the example (`demo`) behavior. `project_list` and `project_create` operate on the project collection.

For coordinated edits, `model_changes_preview` and `model_changes_save` accept `{changes: {"module.k": "complete source", "obsolete.k": null}, revision}`. Preview checks the combined result; save publishes the complete validated set with history and revision conflict detection.

For individual model fields, `model_edits_preview` and `model_edits_save` accept `{revision, edits: [{path: ["nodes", "patient", "name", "ja"], value: "利用者"}]}`. Paths identify model keys, not filenames. Preview returns the compiled candidate and complete changed modules for review. Save checks the revision again under the transaction lock and backs up the previous source. Up to 256 edits are validated together. Literal fields and missing leaf keys in literal maps can be edited; ambiguous ownership and computed parent maps require source editing. Existing comments and unrelated source remain intact. These operations do not include unsaved browser drafts.

Read `workspace_get` to obtain current source and revision. Send `{file, source, revision}` to `model_preview`, then `model_save` when ready. `model_save` also creates new modules; it preserves other source files. Do not generate authored KCL by round-tripping exported JSON: that loses comments, constraints and references.

## MCP clients

Run the local app, then configure your MCP client with an absolute binary path:

```json
{
  "mcpServers": {
    "sysgraf": {
      "command": "/absolute/path/to/sgf",
      "args": ["--url", "http://127.0.0.1:3000", "mcp"]
    }
  }
}
```

Client configuration formats differ; the process command is always `sgf mcp`. It speaks MCP over stdio; stdout contains protocol messages only. The Rust SDK handles current MCP and legacy initialization. Opening an MCP connection does not start the app or apply a proposal.

Native WebMCP failures set `isError: true` and retain a readable, translated message in `content`. When a stable error code is available, `structuredContent` contains `{error, detail}` and, for a failed background operation, `operation_id`. Use the code (for example, `conflict`) for programmatic handling and `operation_get` to inspect the retained operation. Uncoded failures, such as a network exception, remain text-only; do not assume every failure has a structured code.

## Feature reference

`sgf tools` and GET `/api/tools` are the authoritative, machine-readable schemas. Call HTTP tools with POST `/api/tools/call` and `{name, arguments}`. Every named operation below is exposed to CLI, MCP and WebMCP.

| Capability | Tools | Arguments |
|---|---|---|
| Generate/list specifications | `specification_start`, `specification_list` | Saved `revision` / none |
| Read specification/evidence | `specification_get`, `specification_bundle` | Job `id` |
| Review/export specification | `specification_review`, `specification_export` | `id`, `artifact_hash` / `id`, `format` (`markdown` or `json`), `locale` |
| Open/close specification panel | `browser_specifications_open`, `browser_specifications_close` | None |
| Inspect/select displayed specification | `browser_specification_state`, `browser_specification_select` | None / job `id` |
| Generate/review/download in browser | `browser_specification_generate`, `browser_specification_review`, `browser_specification_download` | None / none / `value`: `markdown` or `json` |
| Inspect evidence/show more sections | `browser_specification_evidence`, `browser_specification_more` | `value`: JSON array `[kind,id]` from state sources / none |
| Discover generators | `generation_profiles` | None; application-wide installed catalog |
| Select browser generator | `browser_generation_profile` | Installed profile `id` |
| Start/list code generation | `generation_start`, `generation_list` | Reviewed specification `specification`, exact `artifact_hash`, `generator: rust-harm-v1` / none |
| Read generated code/evidence | `generation_get`, `generation_bundle` | Generation `id` |
| Review/export code | `generation_review`, `generation_export` | `id`, exact `artifact_hash` / same plus `format: tar` or `json` |
| Code panel | `browser_generations_open`, `browser_generations_close`, `browser_generation_state` | None |
| Select code job/specification/file | `browser_generation_select`, `browser_generation_specification`, `browser_generation_file` | Job `id` / specification `id` / filename in `value` |
| Generate/review/download code in browser | `browser_generation_generate`, `browser_generation_review`, `browser_generation_download` | None / none / `value: tar` or `json` |
| List/create projects | `project_list`, `project_create` | None / `name`, optional `description` |
| List/start interviews | `interview_list`, `interview_start` | None / `story`, `locale` (all four modes) |
| Read/answer interview | `interview_get`, `interview_answer` | `id` / `id`, `version`, `answer` or `option` |
| Retry/apply interview | `interview_retry`, `interview_apply` | `id`, `version` / `id` |
| Open project in browser | `browser_project_open` | Project ID in `value` |
| Start/open story in browser | `browser_new_story`, `browser_story_open` | None / interview `id` |
| Review story source | `browser_story_review` | Ready interview `id`; use `browser_proposal_file` and `browser_proposal_review_close` to navigate/close |
| Read/export decision ADRs | `decision_list`, `decision_export` | None / optional `id`, `locale` (four modes), `format` (`markdown` or `json`) |
| Decision panel | `browser_decisions_open`, `browser_decisions_close` | None |
| Read/export all KCL and graph | `workspace_get`, `model_export` | None |
| Create relationship | `relationship_create_preview`, `relationship_create_save` | `revision`, `id`, `file`, `from`, `to`, localized `label` |
| Remove relationship | `relationship_remove_preview`, `relationship_remove_save` | `revision`, `id` |
| Open create/remove form | `browser_relationship_create_open`, `browser_relationship_remove_open` | Source node ID / relationship ID in `value`; shared `browser_card_edit_*` controls |
| Preview/save model fields | `model_edits_preview`, `model_edits_save` | `revision`, `edits` (path/value array) |
| Validate/save/create module | `model_preview`, `model_save` | `file`, `source`, `revision` |
| Generate proposal | `proposal_create` | Edit fields plus `prompt`, `locale` (`en` or `ja`) |
| Poll/apply/discard proposal | `proposal_get`, `proposal_apply`, `proposal_discard` | `id` |
| Read backups | `history_list`, `history_get` | None / `revision` |
| Find open tabs | `browser_list` | None |
| Inspect/reload view | `browser_state`, `browser_refresh` | Optional `client` |
| Language order | `browser_locale` | `value`: `en`, `ja`, `en-ja`, `ja-en` |
| Focus/filter | `browser_context`, `browser_intent`, `browser_search` | `value`: context ID (`all` supported), intent ID (empty clears), search text |
| Open relationship form | `browser_relationship_edit_open` | Link ID in `value`; shared `browser_card_edit_*` controls operate on the form |
| Open scenario form | `browser_step_edit_open`, `browser_transition_edit_open` | Scenario ID in `id`, occurrence/transition ID in `value`; shared form controls apply, including bilingual occurrence descriptions |
| Open/read card form | `browser_card_edit_open`, `browser_card_edit_state` | Node ID in `value` / none |
| Edit card form | `browser_card_edit_set`, `browser_card_edit_property` | Field ID from form state and `value` / new property key in `id` and `value` |
| Change sketch structure | `browser_card_edit_sketch` | `value`: `create`, `add`, `remove`, `up`, `down`; existing element `id` for remove/moves, optional new `id` for add; then validate/save |
| Validate/save/close card form | `browser_card_edit_validate`, `browser_card_edit_save`, `browser_card_edit_close` | None; saving requires validation after the last edit |
| Inspect element | `browser_select`, `browser_details_close` | Node ID in `value` / none |
| Find scenarios | `browser_scenario_search` | Search text in `value`; empty text clears. Returns `scenarioSearchOpen`, `scenarioSearch` and matching IDs in `scenarioMatches` through browser state; keeps the current flow unchanged |
| Close scenario search | `browser_scenario_search_close` | None; closes and clears the query, preserving the current flow |
| Switch model view | `browser_view` | `value`: `graph` (Map), `list` (Outline), `swimlane`, `tree`, or `cards` |
| Show/hide relationship labels | `browser_labels` | `value`: `true` or `false` as strings |
| Navigate canvas | `browser_fit`, `browser_zoom`, `browser_pan` | None / `value`: `in`/`out` / numeric `x`, `y` screen deltas |
| Source panel | `browser_source_open`, `browser_source_close` | Filename in `value` / none |
| Browser drafts | `browser_draft_get`, `browser_draft_set`, `browser_draft_discard` | `file`; setter also `source` |
| Validate/save draft | `browser_draft_validate`, `browser_draft_save` | `file` (defaults to selected file) |
| Validate/save all drafts | `browser_drafts_preview`, `browser_drafts_save` | None |
| Mark/restore deletion | `browser_module_delete`, `browser_module_restore` | Optional `file` |
| New unsaved module | `browser_module_create` | New `file`, optional `source` |
| Restore backup as draft | `browser_history_restore`, `browser_history_open` | `file`, `revision` / optional `file` |
| Assistant panel/input | `browser_chat_open`, `browser_chat_close`, `browser_chat_prompt` | None / none / prompt text in `value` (does not submit) |
| Preview/discard visible proposal | `browser_proposal_preview`, `browser_proposal_discard` | Job `id` / none |
| Export current draft/view | `browser_export` | Optional `file`; returns source and visible model without triggering a download |

`browser_control` is a convenience dispatcher with `action` equal to the suffix of any browser action above. All browser tools accept optional `client` and `project`. Project-scoped calls only target tabs registered in that project. The entry screen supports project creation, project navigation, locale and state inspection; other browser actions require an open project. A navigation acknowledgement means navigation was requested; wait for the destination tab before further UI calls. Specify it when multiple tabs are connected. Drafts and view state belong to that tab. `browser_refresh` deliberately reloads the saved model and clears its proposal preview; drafts remain. Discarding a preview does not delete its server job. `proposal_discard` changes the server job; use the browser action too when clearing a visible preview.

There is no arbitrary JavaScript execution, shell execution, background write replay, or automatic proposal acceptance. Local automation has the same editing authority as the local UI. Server-side model operations need no open tab; browser operations do. A timeout means the result is unknown: inspect state before retrying a write.

## WebMCP and browser access

When supported, SysGraf registers its tools with `document.modelContext`, with a compatibility fallback to `navigator.modelContext`. Native registration uses an AbortSignal for cleanup. Tool execution receives cancellation signals. Native availability depends on the browser and its feature settings; the app does not claim every browser supports WebMCP.

The local bridge works without native WebMCP. Browser-side integrations can also use the structured facade:

```js
window.sysgraf.tools
await window.sysgraf.call('browser_locale', {value: 'ja-en'})
await window.sysgraf.call('workspace_get')
window.sysgraf.client
window.sysgraf.native // true only after native registration succeeds
```

Each automation action shows a localized notification. Actions operate through the same product state and rendering functions as human interactions. HTTP origin/host checks also cover registration, polling and acknowledgements. Tabs expire after missed heartbeats; the bridge limits connected tabs and pending commands. Offline shell viewing remains available, but automation requires the running local server.

## Guided interview from a terminal or agent

Call `interview_start`, then poll `interview_get` until it asks a question or reports a failure. Present one question and all options, including the recommendation reason. Submit `interview_answer` with the returned version and either an option ID or a free-text answer. Repeat until `ready`; inspect the returned source/model before `interview_apply`. The apply operation uses the captured source revision, so edits made after generation cause a conflict instead of being overwritten. A failed/interrupted run can be retried with its current version. Applying does not require an open browser; refresh a tab to see externally applied changes.

`browser_view` accepts `graph`, `list`, `swimlane`, `tree`, or `cards`. In Swimlanes, `browser_pan` scrolls the timeline and `browser_fit` returns to its start. Zoom controls apply to the graph view.

Tree and Cards also support `browser_pan` scrolling. In Tree, `browser_state.treeGroups` reports stable group IDs and their open state. Call `browser_tree_expand` with `value: "true"` or `"false"` and optional `id`; omitting `id` expands/collapses all rendered groups. Selecting a tree element opens its ancestors. The same operation is registered with CLI, MCP and native WebMCP.

## Scoped model refinement

Call `scope_preview` with `kind` (`project`, `context`, `intent`, `node`, or `module`), target `id` (empty for project), and saved `revision`. Optional `drafts` maps module filenames to complete source or `null` for deletion. The response identifies editable, read-only and omitted source files; dynamic KCL may require full context without widening editing permissions.

Call `proposal_create_scoped` with `scope: {kind, id}`, `revision`, `prompt`, `locale` and optional `drafts`. Poll `proposal_get`; a ready job includes `changes`, saved `originals`, and its scope manifest. Inspect every changed module before `proposal_apply`. Generation validates the complete candidate and rejects changes outside the selected semantic focus. Applying publishes the coordinated changes atomically and checks the captured revision.

In a browser, `browser_scope` selects the kind in `value` and optional target `id`. `browser_state.scope` reports the selection. `browser_proposal_review` opens a ready job by `id`; `browser_proposal_file` selects a `file`, and `browser_proposal_review_close` closes the review. Source review is read-only and leaves browser drafts intact. These operations share the CLI, MCP and WebMCP catalog.

## Authored scenario timelines

Use `workspace_get.model.scenarios` or `browser_state.scenarios` to discover scenario IDs. `browser_scenario` with `value: "<id>"` selects an authored workflow, focuses its intent and opens Swimlanes; an empty value returns to dependency flow. `browser_state.scenario` reports the selection. Repeated cards refer to the same concept ID for `browser_select`. Author or change `scenarios` through the ordinary revision-checked source/change-set tools or scoped proposals; viewing a scenario does not write source.

Interview reads also return `context_ids` and `context_history`: source revisions and manifests of included/omitted modules, byte counts and dynamic-source fallback. Source retrieval occurs inside the thinking state; clients continue polling and present only actual interview questions. These internal reads do not create decision ADRs.

Ready interviews expose `changes` (filename → complete source or explicit null deletion) and `originals` for before/after review. `interview_apply` validates and publishes the entire change set atomically. Older single-file records use their saved `file`/`source` as a compatibility fallback. Browser review and acceptance preserve local drafts; a draft based on an older revision still needs reconciliation before saving.


### Persistent refinement discussions

Use `refinement_create` to obtain a discussion ID, then pass it as `conversation` to `proposal_create_scoped`. `refinement_list` and `refinement_get` return project-owned transcripts. Resolve a ready turn with `proposal_apply` or `proposal_discard` before following up; empty-change answers have status `answered` and cannot be applied. All tools accept the ordinary optional `project` argument. Existing calls without a conversation ID remain independent.

`browser_refinement_new` starts a blank discussion in the current tab without generating anything. `browser_refinement_open` takes an `id`, restores its transcript and previews any ready proposal. `browser_state.conversation` reports the selected discussion. These same operations are available through `sgf`, MCP and WebMCP; starting a new discussion does not discard proposals in other discussions.

Screen sketches use the same edit operations. For example, `["nodes", "board", "sketch", "elements", "0", "value", "ja"]` edits the first literal element's Japanese example. Occurrence paths begin `["scenarios", scenarioId, "steps", stepId, "sketch"]`. Index segments must be canonical zero-based decimals. Only literal object lists are addressable: comprehensions, unpacking and computed entries require source editing. A missing element `value` map may be inserted into an unambiguously owned literal element. `browser_card_edit_open` and `browser_step_edit_open` expose sketch fields through the existing form state and set/validate/save tools; The form state includes `sketch.value.elements` with stable IDs for structure commands. `browser_card_edit_sketch` explicitly creates a sketch or inherited occurrence override, adds/removes elements and reorders them. Structural edits replace the selected sketch value in reviewed source; text-only edits retain their targeted paths. There is no separate sketch store.

### Behavior expectations

`model_get` includes `model.behaviors`. Author cases through the existing revision-checked module/change-set tools; direct paths such as `["behaviors", "add_task", "when", "en"]` use the existing targeted edit API. These operations remain available through `sgf` and MCP.

`browser_behavior_open` takes a case ID in `value`, selects its owning intent when needed, and expands the case in the inspector. `browser_behavior_close` collapses a visible case. `browser_state.behaviors` lists case IDs and `openBehaviors` lists expanded cases in the current inspector. Native WebMCP and the acknowledged browser bridge use the same actions. The offline UI remains readable; the server-backed automation bridge requires connectivity.

### Open a case's recorded decision

`browser_decision_open` accepts `value` containing an exact project decision ID from `decision_list` or a case's `decision_ids`. It focuses that ADR in the Decisions panel; `browser_state.decision` returns its ID while open. `browser_decisions_open` opens the full list, and `browser_decisions_close` closes it. These actions are available through `sgf`, MCP and WebMCP. Existing model edit/source tools can change `behaviors.<id>.decision_ids`; nonexistent project answers are rejected before persistence.


### Assistant preferences and session engines

`preferences_get` returns the application default, revision and installed engine catalog. `preferences_set` accepts `engine` (`codex`, `agy`, `claude`) and the current `revision`; stale writes return a conflict. These two tools are global and do not accept `project`. They never change CLI accounts or executable paths.

Pass optional `engine` to `proposal_create_scoped`, `interview_start`, `interview_answer`, or `interview_retry`. Omission keeps an existing discussion/interview's recorded engine, otherwise it uses the preference. A new choice applies to future calls; historical turns retain their original attribution. Specification and code-generation jobs capture the default before queuing.

`browser_preferences_open` and `browser_preferences_close` control the dialog. `browser_assistant_engine` takes `value` with an engine ID and changes only the current browser session. `browser_state` reports `assistantEngine`, `preferredEngine`, and `preferencesOpen`. Use `preferences_set` for revision-checked saves through CLI/MCP/WebMCP.

## Background model operations

The CLI/MCP client waits for model reads, previews and saves through the shared operation queue. The returned success value and revision/conflict semantics are unchanged. To start work without waiting, inspect it later, or cancel a validation explicitly:

```sh
./sgf --project PROJECT_ID operation_start --json '{"tool":"workspace_get","arguments":{}}'
./sgf --project PROJECT_ID operation_list
./sgf --project PROJECT_ID operation_get --json '{"id":"OPERATION_ID"}'
./sgf --project PROJECT_ID operation_cancel --json '{"id":"OPERATION_ID"}'
```

Choose the project on the outer operation request. Nested project overrides are rejected. `operation_start` publishes the exact supported tool enum in the catalog; provider and browser actions are not recursively queued. Running saves cannot be cancelled. A disconnected client does not stop a save or automatically retry it. Check the operation and current model before retrying. Results are bounded, evictable and cleared by server restart; this is not durable job history.

`browser_state.operations` lists the current tab’s visible operation notices without model results or diagnostic source. `browser_operation_dismiss` takes an `id` and hides a completed notice; it never removes the server result and rejects queued/running work. The acknowledged browser bridge makes this action available through `sgf`, MCP and WebMCP.

## Create domain concepts

`concept_create_preview` and `concept_create_save` take the current `revision`, a new stable `id`, target `file`, complete `node`, and optional `links`. The node uses the app's DomainNode fields; incident links use `from`, `to` and localized `label`. Event handlers need an incoming event link in the same request. Existing IDs cannot be replaced. Both operations support `operation_start` and project scoping.

For browser interaction, call `browser_concept_create_open`, inspect `browser_card_edit_state`, set fields using `browser_card_edit_set`, then validate and save with `browser_card_edit_validate` and `browser_card_edit_save`. Closing the form discards its pending values. The form offers existing bounded contexts and intents. Create a context with **Add context**. Unreferenced concepts can be removed through the reviewed removal form below; coupled records require coordinated source changes.

## Remove an unreferenced concept

Use `concept_remove_preview` with `{revision, id}`, review its returned source/model, then call `concept_remove_save` with the same captured revision and ID. A stale revision fails; source history is retained. `concept_referenced` includes a bounded diagnostic sample of model-key paths in its JSON-encoded error detail. For every relationship, owned concept, scenario or behavior-case reference, call `concept_references` with `{revision, id, offset, limit}` and enumerate pages until `offset + paths.length` reaches `total`. The default page size is 50, maximum 100; each read checks the captured revision. Do not retry by deleting those records automatically.

`browser_concept_remove_open` takes the concept ID in `value` and opens the same review dialog as **Remove concept**. Use `browser_card_edit_validate`, `browser_card_edit_save` and `browser_card_edit_close` to review, save or cancel. Invalid validation rejects the automation call and leaves the diagnostic visible. Computed/multiple declarations and coordinated removals require the source/change-set workflow. Native browser saves refresh the owning project; command-line changes can be inspected by reloading the workspace.

The dialog shows 50 reference paths at a time. `browser_concept_references_page` with `value: "next"` or `"previous"` controls its pages, while `browser_card_edit_state.references` returns the current paths and count. Changing a saved model makes older report requests fail with a revision conflict.
