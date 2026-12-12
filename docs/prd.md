# Product requirements

Status: active product requirements; the broader project-workbench scope below remains in progress. The [changelog](../CHANGELOG.md) records delivered increments and their limits. Product purpose lives in [`intent.md`](../intent.md). This document owns user needs and acceptance criteria, not implementation choices.

## Users and problems

Software architects and developers need to explain intent, events, APIs, and data without reconciling disconnected diagrams. Collaborators need approachable navigation and plain descriptions. Contributors need transparent, testable source and releases.

## First-release scope

| ID | Requirement | Acceptance criterion |
|---|---|---|
| P01 | One inspectable model | KCL files reproduce the graph, labels, properties, and links. |
| P02 | Focus without losing context | Users can select a context or intent and search its elements. |
| P03 | Understand relationships | Every visible element can be inspected and its connections followed; an outline supplies a non-spatial presentation. |
| P04 | Edit safely | Invalid source never replaces the saved model; accepted edits have backups and reject stale revisions. |
| P05 | AI-assisted change | A request plus current KCL produces a validated proposal, inspectable before explicit acceptance. Failures remain visible and do not mutate the model. |
| P06 | Accessible interaction | Core flows work with a keyboard, visible focus, semantic labels, reduced motion, and automated WCAG A/AA checks. Manual assistive-technology review remains necessary. |
| P07 | Localized interface | English and Japanese cover UI labels, error summaries, accessible names, and notifications. Model content uses locale maps with English fallback. Raw external tool diagnostics retain their original language. |
| P08 | Useful offline behavior | The previously loaded model and drafts remain viewable; server-dependent operations clearly require reconnection. |
| P09 | Easy trial | Downloadable local archives, startup script, example model, installation instructions, and screenshots. |
| P11 | Bilingual meetings | Each graph card shows English and Japanese side by side in either order; language choice persists and missing translations are explicit. |
| P12 | Complete automation access | CLI, MCP and WebMCP expose every current product capability; browser actions acknowledge real execution and unavailable tabs fail clearly. |
| P10 | Trustworthy evolution | Test-first changes, passing CI before merge, practical changelog, short-lived PR branches, and sequential releases. |

## Deliberate first-release limits

The source editor and AI proposal flow are the authoring interfaces. Visual element creation, edge drawing, persisted drag layout, multi-user collaboration, a hosted AI bridge, Windows packages, and code generation are out of scope for the first preview. Typed API/data schemas and full DDD relationship grammar are future work; first-release properties are string maps.

Very large-scale performance is a goal, not a completed acceptance claim. The current implementation compiles the entire workspace, supports same-package KCL files, and places a 2 MB limit on chat context. The scale-up design is in the technical specification.

## Future outcomes

Define benchmark targets with representative model sizes before claiming large-scale support. Evolve toward versioned context packages, dependency-aware validation, indexed neighborhoods, separate saved views/layout, contract projections, and browser-based quick specification generation at sysgraf.com.

## Verification ownership

The [test matrix](testing.md) maps criteria to test suites. Tests must fail before a regression fix or new implementation is added. Green CI is a merge prerequisite, not a proof that every possible regression is impossible.

## Project-workbench requirements

The [product direction](product-direction.md) defines the full workflow and artifact categories. The following supersede the preview's former exclusions of visual mutation and code generation; they are new work, not existing v0.0.1 capabilities.

| ID | Requirement | Acceptance criterion |
|---|---|---|
| P13 | Project-first entry | The first screen creates/opens projects; model data, interviews and outputs are isolated between projects. |
| P14 | Guided story interview | Codex asks one question at a time, lists answer options and one explained recommendation, accepts free text, and preserves answers on reload. Each answer retains all alternatives and the actual choice as a traceable ADR for future behavior specs/tests. |
| P15 | Shared DDD model | Contexts own reusable concepts; use cases reference them with validated stable IDs. |
| P16 | Complete design artifacts | Generated KCL captures the requirements, data/UI/API/event contracts, handlers, tests and examples listed in the product direction. |
| P17 | Multiple projections | Swimlane, node, tree and card views render the same model/revision and preserve selection and use-case focus when switched. |
| P18 | Efficient refinement | Context selection includes required dependencies and records its scope; changes preserve unrelated source and expose affected artifacts. |
| P19 | Direct, accessible edits | Values, relationships and sequence can be changed through touch and keyboard controls without mandatory node drawing or drag gestures. |
| P20 | Specification export | Exported specs identify their source revision and link requirements, concepts, contracts and tests. |
| P21 | Test-first code generation | Rust/HARM generation produces tests, observes failure, implements, runs checks and exposes its results before outputs are accepted; generators have a plugin boundary. |
| P22 | Large-project navigation | Project/use-case navigation and dependency selection support agreed benchmark fixtures with hundreds/thousands of use cases; performance claims require measured targets. |
| P23 | Selectable local assistant engines | Preferences select Codex, AGY or Claude CLI; an assistant session can override the preference, sends to the chosen engine, retains attribution after reload, and reports failures without silent fallback. |
| P24 | Visible conversation scope | New discussions infer the open flow/context; project-wide and focused chats are visually and accessibly distinct. Existing discussions preserve their scope during navigation and show when it differs from the current view. |

Map, Outline, Swimlanes, Tree and Cards implement the current-model projection portion of P17 with shared selection, filters, bilingual content and automation. Authored scenario occurrences allow repeated concepts at explicit logical steps. Direct forms edit card text/properties, relationship endpoints/labels, occurrence order/referenced concepts/descriptions, and transition endpoints/labels. Direct forms also create/remove domain relationships, scenario occurrences and scenario connections with source review. Removing an occurrence preserves its shared concept. Direct concept creation now offers existing bounded contexts, DDD kinds, bilingual text, intent ownership and atomic event subscriptions with source review. Bounded contexts can also be created through a bilingual reviewed form, including in empty projects. Existing context names can be edited through the same review form without changing their stable IDs. Unreferenced concepts can be removed through reviewed source changes with explicit reference diagnostics. Removing referenced concepts as one guided operation and richer artifact editing remain incomplete.

P21 now includes reviewed-specification code generation for the fixed Rust/HARM profile, observed red/green execution, bounded repairs, persistent evidence and exact-file review/export. A compiled generator profile boundary now separates stack contracts from shared job controls. Other production profiles, external plugin installation, arbitrary dependency selection and large-project code batching remain incomplete; this increment does not close P21 or the broader workbench requirements.
