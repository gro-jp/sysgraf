# ADR 0028: Scenario structure commands

Status: accepted. Date: 2026-12-11.

## Context

Event-modeling timelines repeat shared screens, commands and events at explicit positions. Users need to add or remove these occurrences without duplicating or deleting the underlying domain concepts.

## Decision

Extend explicit source-preserving commands to occurrence and transition creation/removal. Removing an occurrence removes its incident scenario transitions only. Preserve remaining order values and do not infer replacement connections. Require literal, unambiguous ownership and an exact whole-model effect check, then use the existing reviewed, revision-checked publication path.

## Alternatives

Deleting the shared concept could damage other flows. Automatically connecting predecessor/successor occurrences would invent behavior, particularly at branches and loops. Reconstructing a scenario from compiled JSON would discard authored KCL structure. Source editing remains available for computed declarations.

## Consequences

Repeated appearances remain references to one concept. A removal may leave gaps or disconnected occurrences for the author to resolve explicitly. Empty scenarios remain editable. Native tools and browser forms share validation, revision checks and backups; two evaluations still share the existing worker deadline.

The shared two-evaluation deadline consequence is superseded by [ADR 0032](0032-structural-validation-reuse.md).
