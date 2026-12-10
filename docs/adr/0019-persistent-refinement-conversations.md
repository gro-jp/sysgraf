# ADR 0019: Persist refinement discussions inside each project

Status: accepted. Date: 2026-12-11.

## Problem

Scoped refinement originally kept proposal jobs in memory and displayed discussion only in the browser. Reloading lost the visible transcript; restarting lost pending proposals. Independent requests could not reliably refer to earlier decisions. A generated proposal must not be mistaken for an accepted model change in a follow-up.

## Decision

Persist project-owned conversations with stable IDs. Each turn records its request, language, selected scope, source revision, proposal job ID, response summary and outcome. Distinguish running, ready for review, answered without changes, failed, interrupted, applied and discarded. Require a pending proposal to be applied or discarded before another turn in that conversation.

Build each provider request from fresh scoped KCL and the conversation's discussion, with explicit outcomes. Historical source snapshots are evidence, not the current model. Keep provider calls ephemeral; SysGraf owns the durable context. Retain the complete transcript on disk, enforce the complete prompt budget, and fail explicitly instead of silently dropping history or required source.

Use atomic file publication under the project's refinement action lock. Recover a running turn without a live owner as interrupted; never replay generation or source writes automatically. Persist proposal artifacts separately from transcript metadata so reviewing old turns does not require sending all old source to the engine. Acceptance keeps the existing revision-checked model transaction boundary.

Expose conversation list, read, start/follow-up, proposal review, apply and discard through HTTP, `sgf`, MCP and WebMCP. The browser must restore transcript and review state from the project, show captured revisions, and use the same transitions as automation.

## Consequences

The model remains the authority for accepted architecture. Discarded proposals and failed requests remain visible evidence. Very long conversations can reach the provider context budget and require an explicitly new discussion; automatic summarization or retrieval of older turns is separate work.

Both generation paths retain completed proposals across restart. Persistent discussion is opt-in for scoped API clients and used by the browser; legacy calls without a discussion remain independent. Conversation and proposal operations finish their checkpoints after HTTP cancellation, preventing a disconnected Apply or Discard request from releasing its serialization boundary prematurely. This does not turn a filesystem commit and its outcome record into one crash-atomic transaction: uncertain commits are reported and revision checks still guard acceptance.
