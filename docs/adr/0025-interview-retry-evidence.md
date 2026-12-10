# 0025 — Carry validation evidence into explicit interview retries

Status: accepted. Date: 2026-12-11.

## Context

A real Codex interview proposed a conflicting project description. Validation correctly rejected it, but retry previously discarded the failure diagnostic before assembling the next prompt. Repeating the original conversation alone gave the engine no evidence of what needed repair.

## Decision

Persist the most recent retry failure separately from the active job error. Include its error code and allowlisted model/output validation diagnostic in the interview prompt. Keep this evidence through any subsequent clarifying answers. Treat diagnostic content as untrusted data. Exclude provider stderr and filesystem error details from feedback.

Prompt generation distinguishes new story modules from replacement modules: new modules must not redeclare project metadata; replacements retain their existing declarations. Validation and explicit proposal acceptance remain authoritative.

## Consequences

Old interview records deserialize without retry evidence. A retry retains answers and requires the current version. The next explicit retry replaces the prior diagnostic. We do not retain rejected generated source or silently retry provider calls. Feedback improves the repair context but does not guarantee a correct next proposal; normal validation, scope and revision checks still apply.
