# ADR 0027: Explicit relationship creation and removal

Status: accepted. Date: 2026-12-11.

## Context

People need to add and remove domain connections from a card without drawing connectors. Existing leaf edits do not express structural deletion, and reconstructing KCL from compiled JSON loses authored definitions and comments.

## Decision

Use explicit create/remove commands, exposed through the shared tool catalog and review dialog. Extend source-span editing for relationship declarations only. Require unambiguous literal ownership and validate the entire candidate against both the domain contract and the exact expected model effect. Keep the existing revision, backup and atomic publication boundary.

## Alternatives

Generic JSON patch would expose broader structural mutation without adequate ownership rules. Whole-model serialization would discard authored structure. Source-only editing remains the fallback for computed or ambiguous declarations.

## Consequences

Users can review source before changing connections and use the same operations from UI, CLI, MCP and WebMCP. Computed changes elsewhere are refused even when otherwise valid. Two compilations share the existing worker deadline. Concept and scenario-occurrence creation/deletion require separate work; empty source modules are retained after removal.

The shared two-evaluation deadline consequence is superseded by [ADR 0032](0032-structural-validation-reuse.md).
