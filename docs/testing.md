# Testing and regression gates

Run `./scripts/check.sh` after `./scripts/setup.sh`, `npm ci`, and `npx playwright install chromium`. Browser tests use an isolated copy of the seed workspace and deterministic Codex, AGY and Claude protocol fixtures; they do not mutate your personal model or need provider credentials.

The check script and CI use four Rust test threads to avoid oversubscribing native KCL subprocesses. Existing test assertions and process/poll deadlines remain unchanged. The new routing test observes jobs for their configured provider deadline rather than imposing a separate ten-second host-scheduling limit. Running the suite at unrestricted machine concurrency may exceed short fixture polling budgets; this is not a large-project throughput test.

Optional authenticated adapter check (synthetic content only):

```sh
cargo test --test assistant_providers installed_engines_return_structured_results_through_the_app_adapter -- --ignored
```

It calls all three installed CLIs and requires their existing authentication. Set `SYSGRAF_CODEX`, `SYSGRAF_AGY` and `SYSGRAF_CLAUDE` when they are not on PATH. Normal CI never invokes paid/authenticated providers.

## Test-first workflow

Write and run a failing test, implement the behavior, then refactor with checks green. Initial scaffolding was written before the owner requested TDD; subsequent interaction work and regression fixes follow test-first development. Do not retroactively claim otherwise.

## Coverage matrix

| Concern | Automated evidence |
|---|---|
| Scenario search | JS matching/normalization/source-preservation tests; thousand-scenario browser fixture, current-selection preservation, keyboard type-ahead, four language modes, touch, axe, offline reload and actual CLI/MCP/native WebMCP execution. This fixture tests navigation, not whole-project compilation latency. |
| Bounded-context name editing | Rust native preview/save preserves IDs, references, comments and other translations; stale-save rejection; Playwright source review/reload, four language modes, touch, axe, focus return and literal labels |
| Bounded-context creation | Rust preview/save, stale revision, duplicate/invalid input, source preservation, computed-effect and queued catalog tests; JS operation routing; Playwright empty-project creation, reload, concept handoff, four language modes, touch, axe and literal labels |
| Background model operations | Rust queue/project/conflict/cancellation tests; CLI/MCP polling transport tests; JS routing/polling tests; Playwright cached-model, cancellation and touch/accessibility checks |
| Assistant preferences, stale updates, per-session routing, immutable turn attribution, CLI envelopes and bounded subprocesses | Rust unit/API/subprocess tests; optional installed-CLI check |
| Context inference, pinned discussions, session overrides, preferences, reload, touch layout and language modes | JS unit tests and Playwright with all three CLI protocol fixtures |
| Assistant automation selection | CLI, both MCP versions, native WebMCP and fallback select a session engine distinct from the application preference, submit a scoped refinement through the UI, verify fixture response/persisted engine attribution, preserve the preference and source, then reopen the same discussion after reload. Existing behavior characterization; no live-provider authentication claim. |
| Specification capture, bounded dependencies, source coverage, provider failures, project isolation, durable jobs, review fingerprints and safe documents | Rust unit/API tests, subprocess fixtures, bilingual Markdown evidence checks |
| Specification generation/review/download, historical source, draft protection and browser controls | Playwright with fixture Codex; English/Japanese touch and axe checks |
| Authored-field edits, optional occurrence descriptions, source preservation and ambiguous/computed ownership | Rust source-edit tests; Playwright preview/save, bilingual touch/axe, automation, shared-concept isolation and empty-description fallback |
| Literal app constructors, focused ownership, dynamic/custom fallback and typed sketch edits | Rust source-index/source-edit tests and a compiled public KCL example; Codex subprocess fixtures assert shared authoring guidance |
| Structural edit baseline reuse and exact effects | Counted-worker API tests, computed-side-effect and external-source regressions, candidate/standalone subprocess distinction; existing relationship/scenario ownership, self-loop, save and history tests |
| KCL contract, kinds, malformed input, semantic references | Rust unit/contract tests with the native KCL worker; prepared-program execution, built-in aliases and native diagnostic equivalence |
| Revision protection, preview isolation, atomic replacement, backups, history | Rust API/persistence tests and Playwright save/reload/history |
| Coordinated edits, deletion, symlink preservation, process-exit boundaries, publication/sync failures | Rust transaction/API tests; Playwright draft review, stale conflicts, restore/history; three-platform packaged CLI smoke |
| Path traversal, Host, Origin, cross-site requests, response headers | Rust boundary tests |
| Codex structured response, failures, timeout, invalid generated KCL, job acceptance | Rust subprocess tests with controlled executables |
| Generated graph preview, apply/discard and persisted links | Playwright against fixture Codex through the actual server |
| Context/intent/search, visible-scope heading, shared scenario membership, diffs, module ownership | JS unit tests; Playwright switches reused cross-context concepts through every view, preserves selection/ownership, and reloads bilingual Cards offline |
| Translation parity, fallback, interpolation, accessible names | JS unit tests and Japanese browser checks |
| Keyboard, dialogs, mobile layout, contrast | Playwright and axe WCAG A/AA checks |
| Draft recovery, export, service-worker exclusions, offline reload, and slow-start readiness | Playwright; held startup response and mutation observation reject transient source-action enablement; persistent offline status at touch width in all four language modes, axe, overflow and successful reconnect |
| Swimlane relationship label spacing | JS spacing invariants; Playwright checks complete labels against same-row and different-row card bounds in dependency/authored timelines, four language modes and desktop/mobile widths; source revision remains unchanged |
| Bilingual ordering, missing translations, wider card layout | JS unit tests and Playwright meeting/mobile/axe checks |
| Shared tool catalog, argument validation, loopback client, CLI JSON/errors | Rust integration tests |
| Current and legacy MCP stdio discovery and failures | Real `sgf mcp` subprocess protocol tests |
| Seven browser action aliases | Playwright exercises removal review, combined draft preview, decisions, generation selection/closing, specification input selection and pagination through CLI, both MCP versions, native WebMCP and fallback; asserts actual DOM/state, focus and saved-model preservation. Existing behavior characterization with synthetic provider/runtime fixtures, not historical TDD or real compiler coverage. |
| Browser bridge acknowledgements, missing/ambiguous/stale tabs | Rust bridge tests and Playwright actual view controls |
| Native WebMCP registration and execution adapter | Browser registration/execution tests; native Chromium verification |
| Project isolation, route parameters and shared runtime ownership | Rust project tests and Playwright separate drafts/source |
| Interview question contract, persistence, retry/interruption and stale acceptance | Rust tests with fixture Codex and real KCL |
| Interview/decision automation lifecycle | CLI, both MCP protocols, native WebMCP and fallback preserve every alternative and the actual nonrecommended answer, export JSON/bilingual Markdown ADRs, review before applying, and retain behavior-to-decision links after reload. Synthetic fixtures characterize existing behavior. |
| ADR projections, complete alternatives, actual/free-text choices, stable IDs and bilingual export | Rust unit tests and Playwright decision review/download |
| Story interview, reload, explicit acceptance, bilingual touch choices | Playwright and axe |
| Catalog-first interview, context expansion/repetition/errors, source manifests, semantic boundaries and >2 MB unrelated source | Rust unit and subprocess integration tests |
| Entry-screen automation, tab cleanup and reconnect initialization | Playwright browser-agent and offline tests |
| Sequential versions and rollover | Python unit tests |
| Documentation links and packaged startup | CI documentation validation and platform package smoke tests |

CI generates Rust coverage as an artifact and retains Playwright reports/traces. Coverage is evidence to inspect; this first release does not claim 100% line/branch coverage. OS failure paths, process startup, visual quality, assistive-technology behavior, and provider nondeterminism need additional validation. The real authenticated Codex path is smoke-tested locally, separately from deterministic CI.

## Merge rule

`Merge gate` requires every quality, browser, and platform packaging job to succeed. No failed or skipped prerequisite is acceptable. The release job runs only after a successful main build. A green pipeline establishes the listed checks, not a mathematical guarantee of no regressions.

## Manual review

Before a UI release: inspect the screenshot at desktop and narrow widths, navigate with a keyboard, use a screen reader, check browser zoom/reduced motion, review translations, and try a real Codex request. Record any unverified areas rather than replacing them with a blanket accessibility claim.

Swimlane projection tests cover type grouping, branches, strongly connected loops, empty/disconnected models, non-overlapping bilingual geometry and a 10,000-element deep flow. Browser tests cover view/selection persistence, touch dimensions, bilingual cards, automation, read-model data previews, visible self-links, accessibility and offline reload. The deep-flow unit test validates layout algorithms, not complete browser performance at that scale.

Tree/card tests cover ownership and cross-context intent references, shared elements, stable group IDs, filtered labels, selection/revision preservation, keyboard disclosures, automation, per-project collapse state, four language modes, narrow layouts, empty results and offline reload. Skip-link tests verify focus in every presentation. These checks do not establish large-project browser performance or manual screen-reader certification.

Scoped refinement tests cover literal ownership versus comments, dynamic fallback, neighboring context, missing targets, immutable contracts, changes outside the semantic focus, draft deletion, full candidate compilation and atomic multi-file acceptance. Browser tests exercise scope manifests, read-only before/after review, newer-draft preservation, all four language modes, accessibility and automation discovery. A packaged CLI smoke test invokes the isolated index worker through `scope_preview`. No-change responses preserve the engine explanation without becoming applicable proposals. These tests do not establish complete dependency analysis, incremental compilation or clinical-project coverage.

Large-project discussion regressions first reproduced rejection before provider execution and then exercised catalog-only answers, explicit complete-module retrieval, draft preservation and acceptance. Failure-path tests cover unread-file writes, invalid/duplicate/already-included reads, prompt and round limits, and durable checkpoint failure before another provider call. Additional unit checks characterize protection of unread declarations/metadata and dynamic ownership. Playwright first failed on the missing context-inspection control, then verifies persisted prompt manifests, keyboard operation, all four language modes, narrow layout and axe. A synthetic oversized comment module tests the prompt boundary; it is not a representative performance benchmark or proof of complete review of a large system.

Scenario tests cover additive legacy-model compilation, repeated concept references, invalid intent/node/transition references and IDs, order bounds, parallel positions, return edges, sparse step numbers, filtering without shortcut edges, source immutability, scoped ownership and shared-concept permissions. Browser tests cover repeated cards versus one map concept, selection/persistence, bilingual touch controls, keyboard, automation, accessibility and offline reload. These are logical workflow projections, not execution or scheduling tests.

Multi-module interview tests cover creation, replacement, explicit deletion, captured originals, atomic acceptance, preserved unrelated source, legacy single-file review, and browser draft preservation. The concurrent-job rejection fixture uses an explicit release signal rather than relying on a subprocess sleep duration.


Persistent discussion tests cover exact requests and outcomes, stale/corrupt transcript protection, project isolation, archived proposals from both generation paths, restart reconciliation, interrupted reservation, combined source/history limits, fresh-source follow-ups, no-change answers, racing acceptance/discard, and accepted actions surviving HTTP cancellation. Browser tests cover reload, source review, discard/follow-up/apply, switching discussions, literal markup rendering, four language modes, touch transcript space, keyboard-scroll accessibility, and the shared browser tool catalog. Simulated restart tests replace in-memory registries while retaining files; they are not power-loss fault injection. Deterministic provider fixtures do not establish real-provider modeling quality.

## Screen sketches

KCL contract tests cover optional sketches, bilingual ordered elements, occurrence overrides, element count limits and rejection of executable/unknown fields. Semantic tests reject non-view owners and duplicate element IDs for concepts and occurrences. Projection tests cover inheritance, explicit empty overrides, source immutability and lane bounds. Playwright covers literal markup, noninteractive illustrations, complete inspector content, language ordering, 390px overflow, axe checks, reload/offline preservation and the public task example. The contract test fixture initially had an indentation error; after correcting it, the recorded baseline failed specifically on absent `sketch` schema members before the passing implementation was restored.

Sketch-edit tests cover exact source preservation within literal lists, insertion of missing example values, rejection of computed/ambiguous positions and invalid indices, and a complete 128-field bilingual sketch edit. Tool-contract tests enforce the same 256-edit bound. Playwright covers shared and occurrence-specific edits, Japanese-first labels, touch accessibility, source review without mutation, independent occurrence preservation, reload and materializing an omitted example map.

## Validated model cache

Rust tests observe a failing pass-through cache before implementation, then cover shared concurrent initialization, independent returned values, project/worker/revision keys, LRU eviction, oversized results, failed compilation and cancelled initialization. An integration test counts real native-worker calls and changes source on disk, checking invalid edits cannot return an older valid model. KCL contract tests first reproduced a JSON file-writing call in a temporary directory, then verify rejection of direct, aliased and indirect serialization writers while preserving pure conversion functions. Large private-fixture timing reports remain local and are not CI performance thresholds.

## Explicit DDD roles

Contract tests reject the new kinds before their schema addition. Semantic tests cover missing, reversed and non-event subscriptions, multiple subscribers, cross-context inputs, dangling references and unchanged ordinary services. A scoped-source test verifies event modules remain read-only dependencies. A bounded specification test first fails because a handler batch lacks its subscription link, then verifies the event/link closure. JS tests cover lane order, flow ranks, scenario/filter-dependent legend entries and all language labels; Playwright covers all five views, four language modes, touch, axe, offline storage, automation and refusing removal of the last subscription without changing saved source, and keeping the legend aligned with filtered/scenario roles. The first KCL fixture had an indentation error; the corrected baseline failed on the three absent kind alternatives before implementation.

## Behavior expectations

Rust tests first fail on the absent KCL member and missing semantic checks, then cover ownership, references, duplicate references, empty conditions/outcomes and disallowed execution statuses. Dependency-batch tests retain referenced concepts/scenarios. Scope tests first expose omitted case modules and a behavior-only-module extension restriction; fixes preserve unrelated cases and reject intent reassignment. Catalog tests verify identities are discoverable without sending omitted conditions. JS tests cover concept/intent association and behavior-only proposal counts. Playwright covers bilingual ordering, literal unsafe content, touch/axe checks, automation and offline UI access. The initial offline harness incorrectly waited for the server-backed automation bridge; the corrected check uses visible controls offline.

A cross-context regression test confirms related case ownership cannot grant permission to create domain nodes in another context. A mutation run removing behavior dependency closure makes the bounded-batch test fail. Browser checks also exercise targeted edits, rejected dangling references, captured specification evidence, and aligned bilingual section rows.

Decision traceability tests cover canonical IDs, duplicates, missing answers, project isolation, record removal after a model-cache hit, scoped evidence selection and bounded specification dependencies. A CLI-provider fixture checks that interview and full-source prompts contain actual recorded decisions. Playwright follows a case link to a non-recommended choice, verifies alternatives and specification evidence, exercises keyboard access, Japanese-first presentation, touch width, invalid-edit persistence and offline ID retention. These checks do not prove semantic agreement between an expectation and its cited answer.

Rust decision-export tests also exercise shared automation dispatch, empty-project defaults, complete JSON records, single-decision filtering, all four Markdown language modes, and distinct selected/recommended labels. They reject invalid locale/format requests, missing or cross-project decision IDs and corrupt interview records while checking that saved bytes remain unchanged. A temporary mutation removing the ID filter makes the export test fail; restoring production code passes. These are additional characterization tests for existing behavior, not a claim that the original export implementation was developed test-first or that all coverage gaps are closed.

### KCL merge ownership regression

Local checks and CI explicitly run all 66 `kcl-sema` library tests, including the original merge/override fixtures. New allocation-retention assertions failed before removing recursive subtree copies and retained-statement copies. A test-only copy of the upstream normalizer compares complete AST values for duplicates, override/union/insertion, unpacking, nested schemas and source metadata. These deterministic assertions avoid timing thresholds in CI. Worker, contract, scope and source-edit tests cover application integration; release packaging tests retain the vendored compiler license. The [patch record](kcl-sema-upstream.md) describes the boundary and maintenance requirements.

### Unicode source-position regression

The patched `rustc_span` crate has seven focused tests, run explicitly by local checks and CI. Forward lookup from a multibyte start and the imported-source equivalent were observed failing before the patch. Tests also cover mixed UTF-8 widths in forward/reverse order, line/column results, empty/ASCII/cloned sources and rejection of byte positions inside a character. Existing native KCL and source-edit suites validate integration. Synthetic timing observations are separate from correctness assertions and do not establish end-to-end large-project performance.

Outline relationship unit tests cover inbound/outbound, parallel and self-links, empty/isolated concepts, prototype-like IDs and unchanged source data. A 6,000-edge fixture checks endpoint access counts rather than a machine-dependent wall-clock threshold. The browser suite remains responsible for rendered text, navigation and source/proposal updates.

The large-map Playwright test injects a fictional 6,000-concept/6,000-link snapshot, waits for browser automation readiness and two animation frames, and enforces an 8-second rendering budget. The first local run failed at 18.4 seconds before removing the permanent compositor hint; the corrected run passed. It also verifies card/link counts, intent filtering, keyboard selection, zoom and unchanged saved revision. The snapshot deliberately bypasses KCL compilation, so this is a renderer regression test, not proof of large-project startup or storage performance. Timing is annotated in the browser report; failures require investigation, not silently relaxed thresholds.


Relationship command tests cover source preservation, literal interpolation, inline/multiline/dotted deletion, ambiguous/computed ownership, duplicate IDs, invalid endpoints, protected modules, event-handler subscriptions and unrelated computed effects. API tests exercise previews, history, stale revisions and tool dispatch. Browser tests cover explicit source review, creation/removal, reload, literal unsafe labels, four language modes, keyboard focus, touch/axe checks, native tool refresh, CLI preview and stale-save input retention. The initial core tests failed on the missing module export; API and browser tests failed on missing routes/tools/controls before implementation. Additional boundary tests extend coverage after implementation. The computed-effect fixture initially used an invalid KCL self-reference; the corrected fixture uses a derived schema and edits its literal map.

A removal-dialog regression test first reproduced stale English summary text after changing to Japanese, then verifies Japanese and bilingual order without saving. An initial full local run hit five existing interview/cancellation timeouts at default 16-thread concurrency; validation was rerun with `RUST_TEST_THREADS=2`, retaining all assertions and application deadlines.

CI exposed a test synchronization race: immediately after clicking Add relationship, the state query returned `open: false` and a null target before the dynamic import completed. The test now waits for the visible dialog and asserts the open state, target kind and generated identifier before exercising the unchanged save/reload/removal assertions.


Scenario structure tests cover reused concepts, explicit ordering, transitions, incident removal, self-loops, empty/dotted maps, ambiguous/computed ownership, invalid targets and exact model effects. API tests cover preview, native tool parity, history and stale revisions. Browser tests cover reviewed create/remove operations, reload, empty-scenario recovery, input invalidation, stale-save input retention, unsafe literal text, four language modes, keyboard and touch/accessibility. Initial API/browser tests failed on absent routes/controls before implementation; whole-number tool-validation tests also failed before integer support was added. Additional boundary tests extend coverage after implementation. The computed-effect test fixture was corrected from an invalid self-reference to a derived schema with a verified valid baseline. These tests do not certify arbitrary generated workflows or complete manual assistive-technology coverage.


Timeline scrolling has a browser regression check at 390px and desktop widths in all four language modes. The test first failed because native scrolling placed a card beneath the sticky time header; a public-example probe also measured 90px of lane-label overlap. It now checks card bounds and actual hit testing after scrolling and keyboard Tab navigation, checks focus at both responsive widths, and verifies the source revision is unchanged. This does not replace manual testing on physical touch devices.

### Code generation

Contract tests cover allowed paths, immutable acceptance tests, bilingual expectations, section coverage, compilation versus assertion failures, test inventory, missing/ignored cases, timeouts and truncated output. Runtime protocol fixtures check isolation flags, regular-file archives, cleanup and image pinning when a tag changes. The dedicated CI container job compiles a synthetic task app, observes three failing acceptance tests against stubs, and observes those same three passing against implementation. Clearing only the generated package cache prevents the prepared image's warm-up binary from masquerading as a new test run.

Project-job tests cover reviewed inputs, stale fingerprints, busy rejection, source provenance, project isolation, persistence, interrupted checkpoints without replay, rejected output, required/idempotent review, exports and unchanged KCL. Upgrade regressions protect captured scaffold bytes and review fingerprints. Compiler and implementation repair tests cover recovery, three-attempt exhaustion, preserved case expectations, retained unchanged modules, immutable acceptance bytes/hashes, complete attempt history and non-retryable runtime outcomes. Shared-tool tests cover discovery, validation, annotations and project-scoped dispatch.

Missing contracts, routes, fields, controls and actions were observed failing before implementation. Real-provider failures led to red/green regressions for the supplied scaffold/crate contract and bounded compiler/implementation repair. The ES-module prompt contract likewise failed before correction. Additional failure-path and DOM evidence coverage was added afterward; do not claim those later checks preceded their implementation.

Playwright covers source/evidence inspection, review/download, reload, all four language modes, touch/axe checks, literal unsafe provider text, drafts, runtime errors, offline write blocking and the specification-to-code handoff. Rejected output and repair attempts render as literal text. These repeatable browser checks use deterministic provider/runtime fixtures; they do not establish real-provider semantic quality.

A public task example also completed real-Codex generation: six acceptance cases failed against compiled stubs, then passed unchanged, followed by a successful full generated-project test run. A separate offline container served that exact code through a loopback HTTP bridge for browser checks of blank titles, markup escaping, stable identity, To do/Done movement, reload, keyboard submission, 390px layout and automated WCAG 2/2.1 A/AA checks (no violations). Review through the Code panel and export through `sgf` retained all 13 captured files/evidence and the model revision. This bounded result is not clinical validation or proof for arbitrary generated programs, plugin support or large-project code batching.

Release-package tests verify exact generator build-context files, licenses and exclusion of developer caches/local history. The extracted macOS Intel package was also exercised through its native CLI, KCL worker and MCP initialization, and re-exported a copied public reviewed artifact byte-for-byte without changing its source revision. The real runtime conformance job remains an explicit merge-gate dependency; the ordinary Rust suite intentionally skips that environment-dependent test.

#### Local harness limits

Concurrent local runs have exceeded existing interview polling and cancellation-worker startup budgets. The unchanged tests passed in isolation and subsequent suites; their deadlines and behavioral assertions were not relaxed. `RUST_TEST_THREADS=4 ./scripts/check.sh` limits independent harness concurrency on resource-constrained machines while retaining each test's explicit concurrency checks. Do not overlap Playwright runs using the default output/report directories: one such overlap deleted another run's trace artifacts and invalidated that run.

Generator profile tests cover catalog metadata and duplicate IDs, alternate source policies/scaffolds, container command routing, runner-output parsing, shared inventory/phase enforcement and a complete alternate fixture job through review/export. The alternate driver is a protocol fixture, not evidence of a production language implementation. Browser coverage exercises explicit profile selection, submitted IDs, project-local reload persistence, literal bilingual descriptions, and removal without implicit fallback.

### Isolated browser harness readiness

The harness requires its own server's ready message before probing the selected port. A Python regression test starts an unrelated HTTP server and verifies that a failed disposable server cannot send browser tests to that existing listener. Large-model timings remain separate from CI correctness checks; the existing renderer budget is not relaxed by background validation.

The background-operation registry tests also verify actual task cancellation and slot release, panic-to-failure conversion, oversized-result rejection and UTF-8-safe diagnostic limits. The graph viewport regression checks measurement before card insertion and fitting after resize. The existing 6,000-concept render budget remains unchanged; these correctness checks do not substitute for that performance gate.

Mobile heading regression coverage uses a long public-example scenario in all four language modes at 390 × 844. It checks full-width heading geometry, 44-pixel action heights, in-bounds controls, diagram start within the first screen, unchanged full title text and axe checks. This does not establish visibility for arbitrarily long authored text or replace physical-device and screen-reader review.

Mobile operation-notice coverage verifies that a single completed notice fits within 56 pixels while retaining its full status and 44-pixel dismissal control in all four language modes. Existing cancellation and modal-focus checks cover active notices. This size target does not apply to arbitrarily long error messages or multiple notices.

Repeated-load regression coverage first observes two completed notices where one is expected, then checks replacement, focus recovery, all four mobile language modes, touch targets, accessibility, browser-state removal and continued server-result access. Pure JS tests preserve active, failed, cancelled and non-load notices and verify that selection does not mutate records. The replacement applies to successful model loads only; it does not promise that arbitrary collections of errors or saves occupy one row.

## Direct concept creation

Concept API tests exercise preview isolation, atomic source publication, backups, stale revisions, duplicate IDs, invalid references/paths, event-handler subscription requirements, incident-link restrictions, schema-default sketch examples, computed metadata side effects, shared tool dispatch and queued execution. Playwright covers immediate WebMCP refresh across five views, reload, bilingual form review, browser-agent form controls, all four language modes, mobile overflow, axe checks and focus restoration. JS tests verify operation routing preserves exact arguments. Tests first observed absent API/catalog entries, absent browser refresh and absent form controls before their implementations. Additional input-boundary checks extend coverage after the initial implementation. Concept deletion and context creation are not implemented by these commands.

## Large offline snapshots

A synthetic private 1,000-use-case KCL project first reproduced a missing snapshot and empty offline reload. The public browser regression uses a smaller model with a source file exceeding localStorage capacity; it removes network interception before going offline and checks complete source recovery and project isolation. Its initial fixture-context expectation was corrected before observing the intended offline failure. Pure cache tests first failed on the absent module, then cover legacy migration, failed storage, captured write ordering and IndexedDB priority. A follow-up regression first observed the cache-failure toast disappearing after another action; the persistent status now survives those actions and clears after storage recovers. Additional browser checks cover real legacy migration, unavailable IndexedDB, all four language modes, mobile overflow and axe while the online model remains usable. The large fixture's timing measurements are single-machine observations, not performance acceptance criteria.

## Union traversal allocation regression

The semantic compiler library suite includes a thread-local allocation regression and an upstream subtype oracle. The allocation test was observed failing before integration, then checks both union directions without timing thresholds. The differential test covers 1,800 combinations, including nested lists/dictionaries, empty unions and both `any` modes. Private full-worker comparisons additionally check accepted model equality and normalized rejected diagnostics; the large-model fixtures remain outside Git. Local performance observations do not replace workload acceptance targets or the full application gate.

## Large-map card details

Pure viewport geometry and accessible-name tests first failed on missing exports; the browser regression first observed all 300 card interiors rendered instead of fewer than 100. Tests cover transformed bounds, overscan, four locale modes, missing translations, literal unsafe text, pan, distant focus/selection, mobile resizing and axe. The 6,000-concept renderer test retains its eight-second paint budget and exact concept/connector counts, and checks offscreen accessibility-tree discovery before filtering. These synthetic renderer tests exclude KCL compilation and do not establish end-to-end large-project latency or manual assistive-technology certification.

## Batched authored-field parsing

A parser-call regression test first observed twelve parses for four sequential edits across three modules, then verifies six after request-local reuse. It checks exact source preservation and Japanese insertion/replacement after shifted offsets. The source-edit suite also covers computed ownership, ambiguous declarations, literal escaping and a complete bilingual sketch batch. Final candidate evaluation and semantic validation still run on the whole project. Private timing measurements are evidence for their fixture only, not CI latency guarantees.

## Localized accessible names and assistant copy

Language-selector regression tests assert the computed accessible name in all four locale modes before and after reload. Japanese modes first failed because a fixed English ARIA label overrode the translated associated label. Shared assistant-copy unit coverage also includes the offline reconnection message; provider dispatch remains covered by the assistant engine tests.

## Captured generation evidence

Three prompt regressions first failed when planning/implementation omitted original decision and behavior records. They now check exact alternatives and actual-choice preservation, proposed case status, captured revision, legacy empty collections, raw-source exclusion and explicit context-limit failure for oversized answers. Repair paths compose these same bounded prompts. These checks establish provider-input preservation, not semantic correctness of generated code.

## Sketch structure editing

JS tests exercise immutable ordered edits, stable IDs, bilingual content preservation, invalid moves, duplicate IDs and the 32-element limit. Playwright covers explicit creation, type/label edits, keyboard reordering, candidate invalidation, element removal, inherited-to-independent occurrence overrides, intentional empty overrides, unchanged shared concepts and unrelated flows, safe literal markup, reload, four language modes and mobile axe checks. The new browser test first failed on the missing create control. Its preservation assertion uses the compiled pre-edit snapshot so schema defaults are included. Existing source-edit tests continue to cover validation, ambiguous ownership and revision boundaries. Manual assistive-technology and physical-touch review remain outstanding.

## Model-worker coverage

Unit/API fixtures locate `sgf-model` beside the active Cargo profile's test artifacts, including custom target directories and instrumented coverage builds. They do not fall back to an ordinary `target/debug` worker. Build binaries before running library-only tests (`cargo build --bins --locked`); the full check script already does this. `cargo llvm-cov --all-targets` builds the instrumented executable as part of the test targets.

A regression relocates the test executable and worker to a separate target tree, checks both core fixtures and loads a model through that worker. It first failed because the fixtures selected the repository's ordinary debug worker. Path tests also cover Cargo's `deps` and `build/.../out` layouts and custom profiles. This corrects subprocess attribution in Rust coverage; it does not include browser execution or generated applications in that report, or establish complete test coverage.

## Source-authoring transport parity

The source-authoring browser test runs 95 checks across CLI, both supported MCP protocol paths, native Chromium WebMCP and fallback. Each path creates an isolated project, previews two dependent modules without saving, publishes them together, reloads, cancels a deletion, deletes a module, restores its historical source as a draft, exports that draft and explicitly saves it. Persisted source and actual graph nodes are checked. A concurrent write then forces a stale-save rejection while preserving both the external change and the browser draft. Original project source files remain unchanged.

This characterizes existing behavior, not retrospective test-first implementation. It uses the real KCL worker and actual adapter/browser execution without calling an AI provider. Other tests cover localization, touch and accessibility; this check does not establish complete feature parity or physical-device acceptance.

## Sketch creation through automation

Rust catalog validation and a browser regression first failed because nonempty sketches were rejected as invalid arguments. The catalog now publishes the supported sketch fields. The browser check creates a screen through CLI, both MCP protocols, native WebMCP and fallback, verifies preview isolation, KCL default values, source preservation, rendered literal text, reload and stale-save rejection. Duplicate element identifiers must still fail model validation without changing source. This uses isolated synthetic projects and the real KCL worker; no provider call is required and it does not establish complete automation coverage.

## Growing literal modules

An API regression first reproduced `context_owner` when creating a context in an existing empty literal model declaration. Creation now adds absent context/concept/relationship maps without replacing computed collections. Source tests preserve comments and Unicode, prefer existing literal maps and reject ambiguous/computed parents and unsupported paths. API tests cover preview isolation, atomic handler subscriptions, relationship creation, exact model effects, unrelated source and revision conflicts. A five-transport browser regression grows one module, checks actual graph nodes, source preservation and reload. This extends literal authoring; computed or ambiguous declarations still require source editing.

Automation notification regressions first reproduce noisy reads and premature acknowledgements. JS tests cover native/facade read calls, generic bridge action classification, delayed success, API/browser rejection and wrong-tab targeting. Playwright covers native WebMCP, the browser facade and real bridge polling in all four locales, narrow layouts, accessible status notices and unchanged saved models.

## Unreferenced concept removal

Core tests first failed on the absent removal module, then exposed the source editor's relationship/scenario-only allowlist. They cover every semantic reference category, missing IDs, literal source/comment preservation and ambiguous ownership. Additional negative coverage checks that deleting a node cannot change computed project metadata. API tests first failed on missing routes/catalog entries, then verify isolated preview, history, stale revisions, reference diagnostics and queued dispatch. A separate regression first reproduced creation-oriented ownership guidance during removal.

Browser regressions first failed on the absent form action and stale native/facade projections. They exercise four language modes, literal unsafe labels, exact source review, cancellation, touch/axe checks, focus recovery, reload, blockers and concurrent-write preservation. CLI and both supported MCP protocols exercise the actual removal transports and browser bridge. The invalid-validation assertion explicitly expects the existing automation rejection contract before checking visible diagnostics. Source changes are tested with synthetic projects and real KCL workers; no assistant is called. Referenced-concept cascades and physical-device acceptance remain outside this increment.

Reference-pagination regressions first reproduced malformed JSON at the queue's 64 KiB diagnostic limit using 800 relationships. A separate API test first failed on the absent report route, and browser tests first failed on missing pagination controls. Core/API tests cover valid bounded samples, Unicode, complete sorted enumeration, missing IDs, bounds, stale revisions and no source/history mutation. Additional HTTP boundary tests exercise computed metadata side effects, nonzero/malformed worker output, unavailable workers and timeouts; those confirm existing guards rather than claiming the original code was written after these tests. Browser coverage exercises localized range counts, exact text rendering, keyboard focus, touch/accessibility, revision conflicts and the actual CLI/MCP/native/fallback adapters.

Screen-sketch removal tests cover reviewed optional-field deletion, unchanged source before acceptance, stale revision rejection, shared/occurrence independence, mixed Unicode edits, strict removal payloads and restoration of inherited sketches. Pending-removal UI checks preserve unsaved values when removal is undone, exercise keyboard and touch controls in all four language modes, and check accessibility. CLI, both MCP protocols, native WebMCP and fallback tests verify preview is read-only and save removes only the selected shared sketch.

### Unread background results

Rust regression tests preserve unread success/failure results under other-project traffic, reject admission when all records are protected, and verify scoped terminal retrieval permits reuse. Boundary tests distinguish active polls and metadata listings from result retrieval, cover the five-minute completion-age boundary, and reclaim expired unread results without increasing the record limit. The browser regression delays retrieval of a completed save while another project performs repeated reads, then retrieves the original result and confirms the saved model/revision without resubmitting the save. The initial Rust and browser tests failed against the prior eviction behavior; expiry tests initially failed on the missing retention metadata. Transport failure after selecting a terminal response and server restarts remain explicit recovery limits.
