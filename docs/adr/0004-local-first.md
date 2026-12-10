# ADR 0004: Local files and a deliberately limited offline shell

Status: accepted. Date: 2026-12-10.

## Decision

Keep CUE on disk, version backups beside the workspace, and drafts in browser storage. Bind to loopback. Cache the static shell and last loaded model for offline viewing. Do not replay offline writes automatically.

## Rationale and alternatives

A database could support collaborative updates but adds deployment and migration overhead before collaboration is in scope. Files are inspectable, portable, and compatible with Git. A fully offline browser CUE/Codex runtime is substantially different work. Cached API writes would risk replaying stale architecture changes; explicit reconnect and revision checks are clearer.

## Consequences

The first release supports one local server and owner. External file writers and multi-process concurrency are not transactional. Backups need user-managed retention. Browser drafts are convenience recovery, not a durable cross-device backup.
