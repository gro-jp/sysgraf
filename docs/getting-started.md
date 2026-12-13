# Your first model in five minutes

Follow [installation](installation.md), then open http://127.0.0.1:3000. The example is a fictional clinical platform; no real patient data is included.

## Choose an assistant

Open **Preferences** from the project list or workspace. Choose Codex CLI, AGY CLI, or Claude Code CLI, then **Save preferences**. Codex is the initial default. Install/authenticate the CLI using its vendor instructions: [Codex](https://developers.openai.com/codex/cli/), [AGY](https://antigravity.google/docs/cli/using/), [Claude Code](https://code.claude.com/docs/en/overview).

The Architecture Assistant shows the effective engine and a **CLI for this discussion** selector. Change it for this discussion or interview without changing your default. Saved turns retain their engine attribution; reopening a discussion restores its selection. A missing or failed CLI reports an error instead of silently choosing another.

New model discussions follow the visible scenario/use case, selected concept, or bounded context. **Whole project** is visibly distinct. Navigating elsewhere does not retarget an existing discussion: use **Discuss the current view** to start a new one. Expand **Model context** to inspect or explicitly change its scope.

## 1. Create a project and describe a story

The first screen lists your projects. Enter a name and optional description, then select **Create project**. Everything you create stays inside that project. Select **Start with a user story**, for example:

> As a patient, I want to book an appointment and receive confirmation.

With an authenticated local Codex, AGY or Claude Code CLI, SysGraf starts a guided interview. Answer one question at a time using the suggested options or your own text. One option is marked recommended and explains why. Reloading preserves the interview. If a run is interrupted, reopen the story and retry.

After the interview, select **Review model**, inspect the graph and KCL, then **Apply proposal**. Until you apply, the saved model remains unchanged. Add another story using **New user story** in the sidebar. Select a previous story to revisit its interview.

Select **Decisions** to review the ADRs derived from your answers, including every option and its tradeoff. **Export ADRs** downloads Markdown; CLI/MCP also provide JSON. Older saved interviews appear here automatically. These records are inputs for later behavior specs and tests; they do not claim that tests have already been generated.

To start manually, choose **Add context**, enter English and Japanese names, select **Validate changes**, review the KCL, and choose **Create context**. The workspace selects your new boundary. To rename an existing boundary, select it and choose **Edit context**; validate and review its source changes before saving. Use **Add concept** to add the first domain element.

![Edit bounded-context names with source review](screenshots/context-editing.png)

![Project entry screen](screenshots/projects.png)

## 2. Explore the example

Return to the project list and open **Care, connected**. The example is ready to explore without Codex.

### Follow an intent

Choose **Identity & access**. Follow **Patient → Sign in securely → Authentication API → Authenticate patient**. The remaining elements show the owning service, emitted event, session, and destination screen.

Select a card to read its explanation, inspect its properties, and follow related elements. Select **Appointments** to explore a second bounded context. Click an intent in the sidebar to focus on that journey.

![The identity context](screenshots/workspace.png)

## 3. Find your way around

- Search by name, ID, type, or description. Press `/` to focus search on desktop.
- Drag empty canvas space to pan; use a trackpad to pan, or Ctrl/Cmd + scroll to zoom.
- Use the zoom buttons or **Fit to view** to recover the whole diagram.
- Focus the canvas and use arrow keys to pan, `+` / `−` to zoom, `0` to fit.
- Use Tab and Enter to select cards. **Outline** presents the same model in a readable table.
- Choose **日本語** to switch the interface and example model labels to Japanese.

### Edit a card

Select a card in any view, then choose **Edit card**. Change its English/Japanese name or description, edit existing properties, or add a property. If the card owns a screen sketch, the same form also edits its title, element labels and example values. These changes affect every occurrence that inherits the sketch. Both languages remain visible, with the selected language order first. Select **Validate changes**, review the generated source changes, then **Save changes**. Saving updates every view of the shared concept. Escape closes the editor without saving.

![Japanese-first bilingual card editor on a touch screen](screenshots/card-editor.png)

Save or discard source drafts and finish any proposal preview before opening the card editor. Ambiguous or computed KCL ownership still requires source editing. If another writer changes the project, saving fails with a revision conflict and retains your form input.

### Adjust connections and scenario order

In the card inspector, select **Edit relationship** beneath a connection to choose its source/destination and edit its bilingual label. In **Swimlanes**, choose an authored scenario and select a card. The inspector lists each occurrence of that concept and its transitions. **Edit scenario step** changes that occurrence's logical order, referenced element, or English/Japanese description. An occurrence with its own sketch also exposes its sketch text and example values here; those changes affect only that occurrence. Use descriptions to explain different states of the same screen, such as entering credentials and showing a signed-in session; other occurrences and the shared concept stay unchanged. Equal orders remain parallel. **Edit scenario transition** chooses from occurrence IDs, so two appearances of the same screen stay distinguishable. Every form uses **Validate changes**, source review, then **Save changes**.

![Japanese-first bilingual scenario step editing on a touch viewport](screenshots/step-editor.png)

## 4. Make a small source change

Open **KCL source** and choose `identity.k`. Change an English description. Select **Validate & preview**. Invalid KCL produces a diagnostic and leaves the saved model unchanged.

Select **Save module** to keep a valid change. The server writes the file to the project’s `models/` and records the previous workspace under its `.sysgraf/history/`. New projects live under `.sysgraf/projects/<id>/`; the example uses the original root `models/`. **Revision history** loads a previous module into the editor as a draft, so you can inspect and save it to restore that module.

When an edit spans several modules, edit each file first. The pending-change list shows additions, modifications and deletions. Choose **Validate all changes** to check them together, then **Save all changes** to publish the complete set. **Mark for deletion** removes a module only when saved; **Restore module** cancels that mark. A new unsaved module can simply be discarded.

![Review coordinated source changes](screenshots/source-changes.png)

Large model loads, validation and saves run in the background. The **Model operations** panel shows whether work is queued, running or complete. Your previously loaded model remains visible while a fresh copy loads. **Cancel** stops queued work or a running validation; once saving starts, wait for its result. Closing the tab does not cancel a save.

If the connection is lost, inspect the current model before retrying a save. Operation records are temporary and disappear when the server restarts. They are not a replacement for revision history.

![Illustrative pending validation state using the public example model](screenshots/background-validation.png)

Browser drafts are retained locally across reloads. They are not backups across devices or browsers. Export a module or back up the workspace folder for portability.

## 5. Propose an architecture change

If your preferred CLI is installed and authenticated, open **Ask assistant** and select **Refine model**:

> Add passkeys to the sign-in flow, including credential storage and verification.

Choose the context, intent, element, module or whole project to refine. **Included and omitted modules** shows which KCL source the assistant receives and may edit, including relevant browser drafts. A proposal can change several editable modules together while preserving unrelated source. SysGraf validates the complete change set and shows its model differences. Select **Review proposed source**, then **Apply proposal** or **Discard**. The discussion remains available for follow-up requests after reload.

![The local architecture assistant](screenshots/assistant.png)

The CLI uses its authenticated provider; prompts and model context may leave your computer. No AI provider account is needed for ordinary source editing.

## 6. Create your own module

Select **New module**, use a filename such as `billing.k`, and add context, nodes, and relationships using the [modeling guide](modeling.md). Save to create the file. Stable IDs connect elements across files.

Author with KCL, Codex, or the direct edit forms. Drag-to-create elements, auto-layout persistence, and full schema/code generation are not implemented yet.

## Choose a perspective

The view buttons show the same model: **Map** for spatial relationships, **Outline** for a table, **Swimlanes** for type-by-flow sequence, **Tree** for context/intent ownership, and **Cards** for a responsive overview. Filters and selection carry across views. Tree groups can be expanded with touch or the keyboard. English/Japanese meeting modes work on every card; changes to the view never rewrite your KCL.

## Refine a focused part of a project

Open **Ask assistant → Refine model**. Choose a context, intent/use case, element, module or the whole project. Expand **Included and omitted modules** to see what the assistant receives and may edit. Describe the change, then review the proposed model and **Review proposed source** for each affected module. Applying validates and saves the complete change set together.

![Read-only review of a multi-module proposal](screenshots/scoped-proposal.png)

Reviewing source does not replace your drafts. If you edited a draft after sending the request, that newer draft remains after acceptance. A stale revision requires refreshing and reconciling your changes; the assistant cannot silently overwrite a newer saved project. If a request needs a wider scope, select it explicitly and try again.

## Follow a scenario across time

In the bundled example, choose **Swimlanes → Scenario → Sign-in journey**. The same portal appears before and after authentication. Selecting either occurrence opens the one shared domain concept; switching to Map shows that concept once. Choose **Dependency flow** to return to the graph-derived timeline.

The [task scenario example](examples/task-scenario.k) shows one board three times and one read model twice. To try it, create an empty project, replace its `workspace.k` in **KCL source** with that example, validate and save, then select **Add and finish a task** in Swimlanes. Existing projects receive the new contract without rewriting their models; they show the scenario selector once scenarios have been authored or generated. Change step order through the inspector, KCL or the assistant; drag reordering is not yet available.

![Authored task scenario with repeated UI and read-model occurrences](screenshots/scenarios.png)

For a large project, choose the magnifying-glass button beside **Scenario**. Search by scenario ID, name, description, owning use case or bounded context. Search checks all authored languages, so Japanese text also works in the English interface. The picker shows matching flows and retains your current selection under **Current scenario** when it does not match. Filtering never changes the diagram or saved model; choose a result to switch flows. **Clear** restores every choice. Escape closes search and returns keyboard focus to its button. Search text resets on reload, while the selected scenario remains saved. Search also works with the cached offline model.

![Bilingual scenario search across a synthetic thousand-flow example](screenshots/scenario-search.png)

The page heading follows your focus: an authored scenario in Swimlanes, its use case in the other views, or the selected context when you clear focus. The heading and description follow your language order.

![The active scenario named above the bilingual workspace](screenshots/focused-workspace.png)

On phones, the full heading sits above the action buttons, leaving more room for the diagram. Scenario selection and adding a step remain touch-friendly.

![Japanese-first bilingual workspace on a phone-sized viewport](screenshots/mobile-workspace.png)


## See screen sketches in a workflow

The task example above includes a task-entry field and an Add action, then separate pending and completed screen states. Each appearance references the same board concept. Swimlanes show the first three sketch elements; select the screen to read complete content in the inspector, including authored occurrence overrides. English/Japanese meeting modes keep paired sketch columns in the selected order. The pictures are illustrations, not working forms.

Ask the assistant to add a screen sketch or author `sketch` in KCL. A sketch has `title` and ordered `elements`; each element has `id`, `kind` (`text`, `field` or `action`), `label` and optional `value`, with bilingual text maps. Put a default on a `view` node or a complete state-specific override on its scenario step. Validate and review before saving. Existing projects are not modified automatically. Tables, interactive prototypes and visual creation/removal of sketch elements are not yet available.

![Task-entry screen sketch in an authored workflow](screenshots/screen-sketches.png)

![Japanese-first editing of sketch labels and examples](screenshots/sketch-editor.png)

## Generate and review specifications

1. Save or discard source drafts and resolve any visible proposal.
2. Open **Specifications** and choose **Generate specifications**. Your preferred local CLI must be installed and signed in.
3. Read the bilingual summaries and sections. **Source-based** and **Proposed addition** distinguish modeled evidence from suggested additions. Select a citation to inspect its captured record; the evidence selector also includes original KCL files.
4. Choose **Mark as reviewed** when you have reviewed that artifact. This records its fingerprint and timestamp; it does not modify the model or claim that tests passed.
5. Download **Markdown** for a self-contained specification with evidence links, or **source bundle** for JSON containing all captured inputs and output.

You can close the panel while generation runs and reopen it later. A server restart interrupts unfinished jobs; generate again to capture the current project. Older specifications remain available and are labeled when they describe an earlier saved revision. Downloads can retain unreviewed status if you prefer reviewing outside the app.

The generator splits separate semantic records into bounded calls. A single scenario or record too large for its dependency-inclusive budget fails explicitly; split it before retrying. Raw KCL is retained as evidence, but this generator does not extract arbitrary native KCL checks. Specifications describe tests; they do not execute them.


## Continue a modeling discussion

![A saved refinement discussion beside the bilingual model](screenshots/refinement-discussion.png)

Open the assistant and choose **Refine model**. Select the scope, describe the change and review the proposal. Apply or discard it before the next request in that discussion. Follow-ups include the earlier discussion and the current scoped model; a discarded proposal is not treated as an accepted design.

The **Discussion** selector reopens saved requests and decisions after reload. **New discussion** starts a separate thread within the same project. An answer that needs no model changes is saved without an Apply action. If generation was interrupted by a server restart, the app reports it; submit a new request when ready. If the complete discussion and source exceed the context limit, narrow the scope or explicitly start a new discussion.

Large project-wide discussions can start with a catalog and retrieve complete source modules as needed. Choose **Inspect prompt context** on a response to see the included and omitted files for each prompt, tied to that turn's revision. A catalog entry is not a full source review. Retrieval keeps your chosen CLI, never silently truncates source/history, and still requires you to review and accept any changes. Individual oversized modules, dynamic source and long histories can still require a narrower scope or a new discussion.

![A project discussion with Claude as the session override, showing retrieved and omitted source modules](screenshots/prompt-context.png)


## Add or remove a connection

Select a card in any view and choose **Add relationship** in its inspector. Choose the source and destination, then enter English and Japanese labels. **Validate changes** shows the proposed KCL; **Create relationship** saves it. Source details lets advanced users choose the stable ID and KCL module.

Each relationship has a **Remove relationship** button. Review the source first, then confirm removal. The concepts remain in the project. Unsupported computed ownership requires source editing; removing the last event subscription of a handler is rejected. Save or discard source drafts and resolve an open proposal before using these forms.

![Japanese-first bilingual relationship creation on a touch screen](screenshots/relationship-create.png)


## Generate and review Rust/HARM code

After reviewing a specification, choose **Generate code from this specification** or open **Code**. Prepare the local container runtime once using the [code-generation guide](code-generation.md); the release archive includes its build files.

SysGraf asks your preferred assistant for tests and stubs, observes a valid failing-test phase, then requests implementation and reruns the original tests. Inspect the bilingual cases, source and **Execution evidence**, including any repair attempts. Review the exact artifact before downloading its TAR or JSON bundle. Generation and review do not change your KCL model, and closing the panel does not cancel the project-owned job.

The initial profile has fixed dependencies and explicit size limits. A green result verifies the recorded tests; it is not a production-readiness or clinical-validation certificate.

## Shared concepts across views

A scenario can reuse a screen, command or other concept from another use case. When you focus its use case, Map, Outline, Tree and Cards include those referenced concepts once; Swimlanes retains each occurrence. Ownership stays unchanged, and explicit context/search filters still apply. Tree groups reused concepts under their original owners.

![Shared concepts remain visible in Cards without changing ownership](screenshots/shared-usecase.png)

## Add a concept directly

In a populated project, choose **Add concept**. Select its DDD type and bounded context, then enter its English and Japanese name and description. The current intent is selected initially; choose **Shared concept** when it belongs to no single intent. Event handlers require a subscription event. **Validate changes** shows the source to review; **Create concept** saves it with a revision check and backup. Resolve source drafts and proposal previews first.

An empty project needs a bounded context from its assistant or KCL source before direct concept creation. The advanced fields control the stable ID and source module. Properties remain editable through **Edit card** after creation.

The last loaded project is cached in IndexedDB for offline viewing, including its KCL source. Older browser snapshots migrate automatically. If browser storage is unavailable or full, SysGraf reports that the model could not be cached; server files remain saved. Browser storage can be cleared or evicted, so keep server-side files and backups.

An offline status message stays visible above the model on desktop and touch screens. You can inspect the cached model and keep editing source drafts; reconnect to validate or save changes. The message clears after SysGraf reconnects successfully.

![Offline model on a narrow screen](screenshots/mobile-offline.png)

![Offline cache warning](screenshots/offline-cache-warning.png)

## Sketch a screen without editing KCL

Select a **UI view** concept, open **Edit card**, and choose **Create screen sketch**. Add text, field or action elements, enter English/Japanese labels and example values, and use **Move up**, **Move down** or **Remove element** to change the illustrated screen. Select **Validate changes**, review the proposed source, then **Save changes**.

To show a different screen state at one point in a flow, edit that scenario occurrence and create its sketch. This copies the inherited screen into an independent override. Removing all its elements intentionally shows an empty screen; restoring inheritance requires removing the optional sketch through source or the assistant. Sketches illustrate intended screens; their controls do not execute application behavior. Structural edits replace the selected sketch value, so review any authored expressions or comments inside it before saving.

![Bilingual screen-sketch editor with element types and ordering controls](screenshots/sketch-editor-desktop.png)

![Japanese-first screen-sketch editing on a narrow viewport](screenshots/sketch-editor-mobile.png)

## Remove an unused concept

Select a card, choose **Remove concept**, then **Review removal**. Review the exact source change before selecting **Remove concept** in the dialog. Canceling leaves the model unchanged; saved changes retain source history.

If the concept is still used, the dialog lists its relationships, owned concepts, scenarios or behavior cases. Resolve those references first. For coupled changes—for example, removing an event handler together with its required subscription—use the source editor to review the changes together. Computed or multiply declared concepts also require source editing.

Large reference reports show 50 paths per page with a total count. Use **Next references** and **Previous references** to inspect every blocker. If the saved model changes, reopen the dialog from the refreshed model before continuing.

![Bilingual concept-removal dialog showing blocking references](screenshots/concept-removal-blockers.png)
