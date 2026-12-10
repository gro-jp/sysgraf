# ADR 0019: Persist refinement discussions inside each project

Status: proposed; implementation in progress. Date: 2026-12-11.

## Problem

Scoped refinement currently keeps proposal jobs in memory and displays discussion only in the browser. Reloading loses the visible transcript; restarting loses pending proposals. Independent requests cannot reliably refer to earlier decisions. A generated proposal must not be mistaken for an accepted model change in a follow-up.

## Decision

Persist project-owned conversations with stable IDs. Each turn records its request, language, selected scope, source revision, proposal job ID, response summary and outcome. Distinguish running, ready for review, answered without changes, failed, interrupted, applied and discarded. Require a pending proposal to be applied or discarded before another turn in that conversation.

Build each provider request from fresh scoped KCL and the conversation's discussion, with explicit outcomes. Historical source snapshots are evidence, not the current model. Keep provider calls ephemeral; SysGraf owns the durable context. Retain the complete transcript on disk, enforce the complete prompt budget, and fail explicitly instead of silently dropping history or required source.

Use atomic file publication under the project's write lock. Recover a running turn without a live owner as interrupted; never replay generation or source writes automatically. Persist proposal artifacts separately from transcript metadata so reviewing old turns does not require sending all old source to the engine. Acceptance keeps the existing revision-checked model transaction boundary.

Expose conversation list, read, start/follow-up, proposal review, apply and discard through HTTP, `sgf`, MCP and WebMCP. The browser must restore transcript and review state from the project, show captured revisions, and use the same transitions as automation.

## Consequences

The model remains the authority for accepted architecture. Discarded proposals and failed requests remain visible evidence. Very long conversations can reach the provider context budget and require an explicitly new discussion; automatic summarization or retrieval of older turns is separate work.

The transcript storage/state-machine foundation and durable proposal artifacts are implemented first. Both existing generation paths retain completed proposals across restart, and orphaned running jobs become interrupted failures without replay. Conversation API integration, provider context assembly, browser restoration and end-to-end verification are required before this decision is marked accepted or the feature is released.
