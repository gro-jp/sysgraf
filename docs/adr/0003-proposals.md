# ADR 0003: Validated proposals through local Codex

Status: accepted as the first-build default, open to user refinement. Date: 2026-12-10.

## Context

Natural-language architecture changes must preserve source validity and remain understandable. Generated source can be incorrect or stale.

## Decision

Run the installed Codex CLI in an isolated, read-only, ephemeral invocation. Request a structured complete replacement for one module. Validate it with the same CUE and reference checks as manual changes. Show the proposed graph and change counts; require an explicit Apply action and revision match before saving.

## Alternatives and consequences

Automatic apply is quicker but hides architectural choices. Proposal-only export adds unnecessary manual steps. Preview-then-apply makes the change concrete and reversible through backups. Single-file proposals simplify initial atomic persistence but limit cross-module refactors. Provider credentials remain with Codex; prompts still reach the authenticated provider. A hosted website cannot assume access to a visitor's local CLI.
