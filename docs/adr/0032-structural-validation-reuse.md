# ADR 0032: Reuse validated revisions for structural edits

Status: accepted. Date: 2026-12-11.

## Context

Relationship and scenario commands compiled both the baseline and candidate under one worker deadline. A large workspace that loaded successfully could therefore time out during a structural preview. The server already caches validated models by project root, worker and exact source revision.

## Decision

Derive the exact permitted model effect on the server from that validated baseline. Keep source parsing, ownership checks and candidate compilation in the isolated worker, then compare the entire returned model on the server. Step removal sends only its derived incident transition IDs alongside source and command metadata. Public requests cannot supply the baseline or this incident list. Standalone worker commands keep their original full validation contract.

## Alternatives

Increasing the deadline would retain duplicate work. Sending the baseline through the worker would consume the source-input budget. Comparing a digest adds a protocol without improving full-model equality. Dropping the effect guard could silently accept unrelated computed changes.

## Consequences

Warm previews avoid baseline compilation. Cold or uncached requests still compile a baseline before the candidate. Worker limits, external decision checks, final publication validation, revision conflicts and backups remain. This supersedes the shared two-evaluation deadline consequence in ADRs 0027 and 0028; it does not introduce incremental compilation or promise arbitrary project capacity.
