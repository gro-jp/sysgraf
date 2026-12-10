# 0008 — Projects own persistent story interviews

Status: accepted. Date: 2026-12-10.

## Context

A domain model grows through many use cases. A global workspace and independent one-shot prompts do not preserve the decisions behind those use cases or separate unrelated projects.

## Decision

Make the project the ownership boundary for source, revisions, proposals, interview records and browser state. Keep the original example available as the `demo` project. Store projects locally with stable UUIDs, preserving the source/validation boundary (KCL per ADR 0009).

Persist structured interview records rather than relying on an opaque Codex conversation identifier. Each turn includes the story, prior questions/answers and current source. The app validates exactly one question, two to six options, and one explained recommendation. A free-text answer is equally valid. Generated source is a proposal requiring explicit acceptance and a current revision.

Each recorded answer also projects to an ADR with a stable ID, all alternatives and the actual selection. Deriving ADRs from the saved transcript avoids two competing sources of truth and includes older interviews without migration. Option tradeoffs remain attributed to the engine; a separate user rationale is not inferred. Behavior-test seeds remain explicitly pending specification.

All transports call these same operations. Browser registrations are scoped to their project; the project-entry screen also exposes automation.

## Alternatives

- One global model: simpler storage, but no project isolation or clear ownership.
- Codex session state alone: convenient continuations, but couples recovery and review to provider session behavior.
- Database-backed projects now: stronger indexing possibilities, but adds migration/deployment complexity before the domain contract stabilizes.

## Consequences

Interviews can resume after browser reload or explicit retry after server interruption. Records remain inspectable locally. Per-project locks and runtime maps avoid cross-project jobs and writes.

This is not the final large-project storage/indexing design. The first interview implementation sends the complete source and proposes one module. Dependency-selected context, typed use cases/artifacts and atomic multi-file changes require separate contracts and validation. Applying source and updating the interview record are separate filesystem writes; a crash between them requires inspecting saved source before retrying.
