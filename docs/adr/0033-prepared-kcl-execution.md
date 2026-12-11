# ADR 0033: Execute the KCL trees checked by the safety scan

Status: accepted. Date: 2026-12-11.

## Context

Model evaluation first parses every module to check imports and serialization uses. Calling the source-based KCL runner then parses those same modules again. Profiling large models shows substantial work in both parsing stages.

## Decision

Transfer the checked syntax trees into KCL's prepared-program executor, preserving the ordered main-package file list. Preserve the legacy source-runner path after the same guards when a program mentions the historical allowlist entry `strings`, which the pinned library does not provide; this keeps unresolved-import diagnostics unchanged. Keep semantic resolution and evaluation in the existing isolated worker. Retain independent JSON validation against the immutable app schema and all subsequent semantic and persistence checks.

## Alternatives

Removing the safety scan could allow host-file or plugin access. Loading source before checking imports would move filesystem/package resolution ahead of the boundary. Retaining duplicate parsing wastes work. Replacing the evaluator or translating authored KCL would require a separate compatibility decision.

## Consequences

The compiler reuses the exact trees examined by the guards. This uses the pinned native API and needs regression checks for built-ins, modular composition and diagnostics. It does not add package imports, incremental compilation or larger resource limits. Whole-project semantic work can still exceed the deadline.
