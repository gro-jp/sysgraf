# 0023 — Structured behavior expectations in the domain model

Status: accepted. Date: 2026-12-11.

## Context

Interview decisions and prose specifications retain useful evidence, but a future test generator also needs inspectable conditions, triggers and expected outcomes. String properties cannot express these consistently or preserve their dependencies during scoped refinement.

## Decision

Add project-owned `behaviors` to KCL. Each case has a stable ID, owning context and intent, referenced concepts and optional scenarios, an acceptance/unit/integration level, bilingual text, Given conditions, one When trigger and Then outcomes. `proposed` and `accepted` describe agreement with the expectation. Neither is an execution result.

Validate ownership, references, duplicate references and nonempty conditions/outcomes through the common model path. Include case identities in compact interview catalogs, retrieve their source when the owning context is selected, and retain referenced concepts/scenarios in specification batches. Render related cases in the concept/intent inspector using the selected language order. Use existing source/edit operations and shared browser automation.

## Alternatives and consequences

Keeping cases only in exported prose makes model-level validation and scoped dependencies unavailable. Storing execution status with authored expectations would conflate a design claim with evidence from a particular generated artifact and test run. Execution evidence will belong to generation runs instead.

These cases do not yet define typed fixtures, payload schemas or executable test code. The payload-contract choice remains separate. Interview decisions stay in their existing project records; specification exports capture those decisions alongside cases, but direct case-to-decision IDs and automated traceability between them are not yet implemented. Existing projects default to an empty case map and are not rewritten.

Direct case-to-decision links are now covered by [ADR 0024](0024-behavior-decision-traceability.md).
