# ADR 0034: Background model operations

Status: accepted; release remains subject to the normal test and review gates.

## Context

Whole-project KCL evaluation can exceed the existing 30-second request budget for thousands of use cases. Compiler optimizations have reduced duplicate work but have not made that budget reliable. An opaque, longer HTTP request gives users no operation identity or cancellation control.

## Decision

Run an explicit catalog of model reads, previews and saves through a bounded background queue. Reuse the existing handlers, immutable schema, semantic checks, source ownership checks, revision conflicts and atomic publication boundary. A queued operation uses a 240-second budget per isolated worker invocation; direct HTTP operations retain their 30-second budget. This is an interaction and resource-budget change, not incremental compilation.

The shared CLI/MCP client waits by polling the operation, returning the original result or error. The browser keeps its last validated model visible while loading, shows operation state, and polls without automatically resubmitting mutations. Explicit start/list/get/cancel tools remain available to automation clients.

Queued operations and running reads/previews can be cancelled. Once a save starts, it must finish through the existing publication boundary. Cancellation must abort the actual read task, including its kill-on-drop worker, rather than merely hide a status row.

## Bounds and recovery

The application shares two execution slots and eight retained records across projects. Access to each record is scoped to its project root. Completed records become eligible for eviction when a project-scoped get selects their terminal response, when cancellation returns its terminal response, or after five minutes without retrieval. Active records cannot be evicted. Metadata listing and queued/running polls do not acknowledge completion. If all eight records are active or fresh and unread, new work fails with `operation_busy` before execution. Results are limited to 32 MiB each. Failure diagnostics retain at most 64 KiB of UTF-8 text, with an ellipsis when shortened; status and error identity remain unchanged. These are serialized-data limits, not precise process-memory limits. Records live in memory and do not survive server restart. A missing record or lost response does not authorize resubmitting a save: inspect the current model and retained operations first. A result-size error can occur after a valid save has committed.

Only declared model operations may enter the queue. Nested operations, arbitrary commands, provider calls and nested project overrides are rejected. Start requests use the target tool's existing argument validation. The 16 MiB worker-input boundary remains unchanged.

## Alternatives and consequences

Longer synchronous requests would leave UI and transport recovery unresolved. Requiring an immediate package-format migration would prevent existing authored projects from benefiting. Bounded-context compilation and dependency-aware invalidation remain necessary scaling work; this queue does not replace them or establish arbitrary model capacity. Large-project claims require measured end-to-end loading, edits and persistence in addition to compiler success.

## Result retention refinement

Concurrent project traffic exposed a race: a completed save or read could disappear before its original caller polled, even though that caller retained the correct operation ID. Protect unread terminal results while retaining the existing eight-record bound. A five-minute expiry measured from completion prevents disconnected callers from occupying all slots indefinitely; eligible records are removed only when a new operation needs space. Returning a terminal response permits reuse of its slot but is not a guarantee of network delivery. No automatic save resubmission follows a missing result. Increasing the record count alone would only postpone the same race.
