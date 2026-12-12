# ADR 0036: Atomic concept creation

Status: accepted. Date: 2026-12-12.

## Context

Direct editing can change existing cards and connections, but adding a domain concept still requires source editing or an assistant proposal. Event handlers cannot be created alone because the DDD contract requires an incoming event subscription.

## Decision

Add an explicit concept-creation command with optional incident relationships. Reuse literal source-span editing, the validated baseline cache, isolated compilation, exact expected-model comparison, and revision-checked publication with backups. The complete candidate must add exactly the requested concept and incident relationships; existing IDs and unrelated changes are rejected. Validate event-handler subscriptions in the same candidate.

Expose the command through HTTP, the shared CLI/MCP catalog, queued model operations, and the browser review dialog. The dialog offers the existing DDD kinds, bounded contexts, intents, bilingual text and an event subscription. It inherits the current intent. Advanced source fields retain stable-ID and module control. New contexts, concept deletion, and richer artifact editing remain separate work.

## Consequences

Manual creation follows the same reference and DDD rules as assistant output. Users review the exact source before saving. Computed or ambiguous source ownership remains an explicit error rather than triggering whole-model serialization. An empty project needs a bounded context from its assistant or source workflow before this form can add a concept. Existing properties can be edited after creation; the native command accepts a complete node and multiple incident links.

Follow-up: bounded-context creation now uses the same candidate/publication boundary; see the [bounded-context contract](../technical-spec.md#bounded-context-creation). The original concept-creation decision remains unchanged.
