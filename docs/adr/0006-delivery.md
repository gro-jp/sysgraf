# ADR 0006: Tested PRs, main as truth, sequential releases

Status: accepted. Date: 2026-12-10.

## Decision

Use short-lived PR branches, test-first development, self-review and fixes, green required CI, squash merge, source-branch deletion, and a release after every merge. `main` is the sole long-lived branch. First-party licensing is MIT OR Apache-2.0.

Versions are a base-100 counter with three components (0–99), beginning at v0.0.1. They communicate order, not semantic compatibility. Release automation must fail rather than move tags or reuse versions.

## Alternatives and consequences

Gitflow and long-lived release branches add coordination and duplicate sources of truth for this project. SemVer communicates compatibility better but conflicts with the requested simple sequential scheme. Compatibility changes therefore need explicit release notes and migration instructions. All checks must pass before merge; green tests cannot prove the absence of untested defects.
