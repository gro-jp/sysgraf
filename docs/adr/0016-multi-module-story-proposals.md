# ADR 0016: Story interviews share atomic multi-module proposals

Status: accepted. Date: 2026-12-11.

## Problem

A story may need reusable context definitions, commands, events and workflows in separate modules. A single generated module encourages duplication and cannot replace existing declarations cleanly. Interview source review also wrote provider output into browser drafts.

## Decision

Use explicit change sets for story proposals: complete replacement source or explicit null deletion per unique writable filename. Missing source is invalid. Reuse the atomic validation/revision/publication boundary from ADR 0012.

Retrieve context before proposing changes as in ADR 0015. Expose editable owners separately from read-only dependencies. Check source permissions and the full compiled semantic result; a shared writable file does not grant permission to alter unrelated concepts or project metadata.

Persist changes and original source for read-only review. Preserve browser drafts during review and acceptance. Keep legacy single-file interview records readable/applicable without rewriting them. Share the existing review dialog and expose story review through the common browser automation catalog.

## Consequences

Multi-module stories use the same acceptance guarantees as refinement. Explicit deletion is inspectable before acceptance, and incomplete candidates never publish a subset. Local drafts may become stale after acceptance and require reconciliation; silently dropping them is not acceptable. Large-project compilation and richer typed design artifacts remain separate work.
