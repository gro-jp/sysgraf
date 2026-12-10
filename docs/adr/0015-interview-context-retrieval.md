# ADR 0015: Catalog-first source retrieval for story interviews

Status: accepted. Date: 2026-12-10.

## Problem

A new story previously sent every project module to Codex before the first question. A sufficiently large project exhausted the prompt budget even when the story involved one bounded context. Scoped refinement did not solve initial interview context.

## Decision

Start interviews with the fixed schema and a compact catalog of reusable concepts and scenarios. Allow structured, internal requests for bounded-context source. Reuse the authored-source index and dependency neighborhood from ADR 0013; report dynamic full-source fallback and never truncate source silently.

Persist requested contexts and revision-bound retrieval manifests separately from user answers. Only user answers produce decision ADRs. Keep the one-question interview contract and every alternative/recommendation intact. Context retrieval has bounded provider calls and rejects non-expanding requests.

Validate the full candidate and its semantic boundary. A new story module cannot silently change project metadata or change/reference existing concepts whose contexts were not requested. Reading a neighboring source module does not automatically expand the declared context set. Existing source remains authored KCL.

## Alternatives and consequences

Whole-project prompts prevent useful interviews on large models. Asking users to pick files before explaining a story adds friction and relies on knowledge of source layout. Retrieval lets the modeling engine ask for relevant ownership boundaries while keeping its source selection inspectable.

The catalog still grows with the project and is subject to the prompt budget. Compilation and source indexing remain whole-project operations. Each context expansion adds provider latency. Multi-module story proposals, incremental compilation and richer retrieval remain separate work; this decision does not claim they are finished.
