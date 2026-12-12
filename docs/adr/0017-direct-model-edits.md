# ADR 0017: Direct model edits use authored KCL source locations

Status: accepted. Date: 2026-12-11.

## Problem

People need to adjust names, connections and scenario sequences directly. Reconstructing KCL from a compiled graph would discard definitions, expressions and comments. Repeated scenario occurrences also require their own edit targets rather than changing the shared node.

## Decision

Represent edits as model-key paths and replacement values. Locate their authored KCL declarations with parser AST spans, translate character columns to UTF-8 offsets, and replace the selected value range. Insert absent leaf keys only into an unambiguously owned literal map. Existing declarations take precedence over partial parent declarations. Ambiguous targets and computed parents require source editing.

Run parsing and candidate compilation in the bounded model-worker process. Apply the complete edit batch in memory, enforce the immutable KCL contract and semantic references, then reuse revision checking, backup and atomic module publication from ADR 0012. Preview returns exact replacement modules; UI save publishes that reviewed change set.

Use one accessible form for cards, relationships, scenario steps and transitions. Select relationships by node IDs and transitions by occurrence IDs. Preserve shared concepts when changing an occurrence. Require revalidation after form changes and retain input on failures. Resolve source drafts and visible proposals before direct UI edits, avoiding silent reconciliation of competing local changes.

Expose the same operations and forms through the shared automation catalog, including discoverable endpoint options. Keep the four language modes, keyboard focus restoration and native touch controls.

## Consequences

Source outside the selected range remains intact; replacing a whole object through the API replaces that object's representation. Unsupported source ownership fails explicitly. The worker still parses/compiles whole projects, so large-model performance requires later indexing/caching work. Occurrence descriptions use the same form; a missing optional description map may be inserted only into an unambiguous literal step declaration. Structural creation/deletion remain source/assistant workflows. Passing validation protects model consistency but does not prove the business model is correct.

Relationship creation/removal is extended by [ADR 0027](0027-relationship-commands.md).

Bounded-context names also use this form and source-path contract; IDs remain stable. See the [context-name contract](../technical-spec.md#bounded-context-name-editing).
