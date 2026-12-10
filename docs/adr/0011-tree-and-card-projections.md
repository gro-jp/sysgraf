# 0011 — Tree and card projections

Status: accepted. Date: 2026-12-10.

## Context

The same project needs both an ownership-oriented hierarchy and a responsive card overview. Neither should create a second model or reinterpret domain relationships as ownership.

## Decision

Group Tree elements by their owning bounded context, then their intent reference. Intent nodes head their own group even when their intent reference is empty. Elements without an intent appear under Shared elements. Cross-context intent references retain the element's actual owner; group labels can come from concepts excluded by the current filter, but excluded concepts are not added as members.

Use native `details`/`summary` disclosures and semantic lists, preserving browser keyboard behavior instead of introducing a custom ARIA tree interaction model. Group identifiers are serialized context/intent tuples, so arbitrary stable IDs cannot collide. Collapse preferences are project-local browser state. Searching expands matching groups; selecting an element reveals its ancestors.

Cards uses a responsive grid of the same bilingual node cards. The existing inspector remains the place to follow graph relationships. Both views share source revision, filters, proposal diffs and selection with Map, Outline and Swimlanes. Neither projection mutates authored KCL coordinates.

Expose group discovery in browser state and expansion through the shared automation catalog. Cache the projection module with the offline shell. Keep the skip link directed at the active presentation.

## Consequences

Tree means ownership and intent membership, not call nesting or execution sequence. Cards does not imply ordering. Both use ordinary DOM rendering; viewport virtualization and measured large-project performance remain separate work.
