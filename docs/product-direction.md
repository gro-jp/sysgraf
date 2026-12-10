# Project-centered AI modeling

Status: accepted product direction from the owner; this document distinguishes the target from the shipped preview. The PRD owns acceptance criteria; ADRs own consequential choices. The v0.0.1 implementation is a local modeling foundation, not the complete workflow below.

## User journey

1. Create or open a project. Every story, interview, domain concept, model module, view, specification, generation run and test artifact belongs to that project.
2. Describe a user story in chat. Codex conducts a focused interview: exactly one question at a time, explicit options, one recommended option with a reason, and a free-text answer.
3. Review the resulting model. Codex generates KCL modules with stable IDs, reusable shared domain concepts, requirements, contracts and test expectations. SysGraf validates them before rendering.
4. Review the same model through swimlane, node, tree, card and tabular projections. Switching views does not duplicate or change domain semantics.
5. Refine through chat or direct UI editing of values, relationships and sequence. Manual diagram drawing is optional. Every edit follows the same validation/revision path.
6. Export reviewed specifications through the Codex engine, with source revision and traceability to stories and model elements.
7. Generate code from reviewed specifications, beginning with Rust/Axum/Maud/HTMX. Generation produces tests before implementation, runs the checks, and reports the evidence. Later generators are plugins with explicit capabilities.

## DDD ownership

Bounded contexts and their contracts are first-class. Shared concepts have one owning context and stable identity; use cases reference those concepts rather than duplicating them. Principals, user stories, commands, domain events, aggregates, entities, value objects, policies, domain/application services and external systems form the semantic model. Event handlers/listeners and cross-context interactions are explicit references.

A flow is an ordered/branching projection through those concepts, not a second source of truth. Its steps can reference a command, event, policy, UI action, service or external interaction. A swimlane groups responsibilities; grouping and layout are view preferences rather than implicit domain ownership.

## Required design artifacts

| Area | Required content |
|---|---|
| Requirements | User stories, assumptions, decisions, acceptance criteria, business invariants, unresolved questions |
| Data | Database tables/collections, fields/types, keys, relationships, indexes, constraints, ownership |
| UI | Screens/components, fields, controls, states, interactions, labels, accessibility and validation attributes |
| Messaging | Commands, event schemas, payloads, producers, handlers/listeners, delivery and failure expectations |
| APIs | Endpoints, methods, request/response schemas, auth expectations, errors, suggested GraphQL types/operations |
| Testing | Acceptance/unit/integration cases, fixtures, valid/invalid examples, boundary cases, expected outcomes |
| Traceability | Links from requirements to model concepts, contracts, tests, specifications and generation outputs |

Generated content is a proposal, not proof that the design is correct. Fixed schema constraints, reference validation and test gates remain app-owned and cannot be weakened by the model provider.

## Large projects

A project may contain hundreds or thousands of use cases. Organize reusable definitions by bounded context, with separate use-case/flow modules and view definitions. Build an indexed dependency graph so a change request includes its target, owning contracts, relevant tests and affected neighbors. Send a bounded context bundle plus a project summary to Codex; record what was included and omitted. Expand context deliberately when a requested change crosses ownership boundaries. Never silently truncate required source.

Do not serialize compiled JSON back into authored KCL. Preserve definitions, references, constraints and comments. Multi-file changes require validated, revision-checked atomic acceptance and an inspectable diff.

## Interaction requirements

English, Japanese, English→Japanese and Japanese→English remain supported. Interview options, recommendation reasons and generated model content follow the chosen language mode. All projections support keyboard navigation and touch input, with visible alternatives to drag-only gestures, adequate target sizes, responsive panels, and preserved context when switching views.

All shipped capabilities must also be discoverable through `sgf`, MCP and WebMCP. Generation progress, questions, proposals and export outputs are structured operations, not UI-only actions.

## Delivery sequence

Each increment is test-first, reviewed through a short-lived PR, merged only with green checks, and released sequentially. These are implementation stages, not promises that an earlier release includes later capabilities:

1. Project creation/opening, isolation, persistent guided story interviews and project-scoped automation.
2. Typed DDD/artifact contracts, use-case ownership, context selection and multi-file proposals.
3. Interchangeable swimlane/node/tree/card views and touch-friendly edits of values, connections and sequence.
4. Traceable specification export with preview and revision metadata.
5. Isolated test-first Rust/HARM generation and a generator-plugin contract.

The initial preview stays available while these capabilities are built; prototype shortcuts must not be described as completed scale support or completed code generation.
