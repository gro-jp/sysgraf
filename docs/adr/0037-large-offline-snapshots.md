# ADR 0037: IndexedDB snapshots for large projects

Status: accepted. Date: 2026-12-12.

## Context

A local synthetic project with 1,000 use cases loaded and rendered correctly, but its saved browser snapshot exceeded localStorage capacity. The write failed silently and offline reload showed no model. The existing renderer benchmark bypasses compilation and does not exercise offline storage.

## Decision

Store the last loaded snapshot in IndexedDB, keyed by project ID. Keep interface preferences and source drafts in their existing browser storage. Serialize snapshot writes within a page, capture each requested value, and wait for transaction completion before acknowledging persistence. Publication and refresh callers await the cache outcome; failure produces a localized notification and does not invalidate a successful server save.

Read IndexedDB first. If unavailable or empty, use the existing project-scoped localStorage snapshot (including the historical demo fallback). Remove legacy entries only after a successful IndexedDB commit. Cache the new module in the service-worker shell. Do not cache or replay API mutations.

## Alternatives and consequences

Splitting JSON across localStorage keys would retain its aggregate quota and require a transaction protocol. Omitting source or concepts would weaken offline inspection. IndexedDB supports structured snapshots without either compromise.

Browser storage remains subject to quota, browser policy and eviction; this is convenience recovery, not a backup. Source files and revision history remain server-owned. This change does not migrate drafts, implement cross-tab collaboration, or establish a complete large-project performance guarantee.
