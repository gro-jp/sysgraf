# ADR 0035: Retrieve source for large project discussions

Status: accepted. Date: 2026-12-12.

## Problem

A project-wide refinement previously failed before contacting the selected CLI whenever its complete source prompt exceeded 2 MB. Focused discussions already select a smaller neighborhood, and interviews already retrieve context. A global review needs an honest way to start without pretending every source module has been read.

## Decision

When the full project prompt exceeds the budget, start from the fixed schema, reference catalog, source-ownership index, decision evidence and an explicit omitted-file manifest. The assistant can request complete modules through structured replies. Each subsequent prompt contains all source retrieved so far and the complete discussion history. Do not truncate either. Keep the captured engine throughout the turn.

Record each dispatched prompt's source manifest in the durable proposal artifact before invoking the provider. Existing modules become editable only after retrieval. Full candidate compilation and original project-scope checks still apply; semantic comparisons additionally protect declarations and project metadata owned by unread modules, including against overrides in newly created files.

Module retrieval fits project-wide permission: a module can contain several bounded contexts or shared declarations. It does not infer a complete dependency closure. Dynamic ownership continues to require full source and an explicit budget failure. Focused discussions retain their existing source and semantic boundaries.

## Alternatives and consequences

Silent truncation can hide constraints and is rejected. Raising the limit only postpones the problem and increases every call's cost. Reusing interview context selection literally would impose its story-specific metadata and editing restrictions on project reviews.

Retrieval is cumulative and limited to eight responses per turn. Catalogs, decision evidence, a single large module, combined history or dynamic source can still exceed the budget. This enables bounded discussions within larger projects; it is not arbitrary-scale analysis. Read manifests prove what was dispatched, not that the assistant understood it. Source remains unchanged until explicit proposal acceptance.
