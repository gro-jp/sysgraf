# 0009 — KCL replaces CUE as model source

Status: accepted direction; migration in progress. Date: 2026-12-10.
Supersedes [0002 — CUE as authored source](0002-cue-source.md).

## Context

The project owner changed the language requirement to KCL. SysGraf still needs modular authored models, fixed app-owned domain constraints, reliable source preservation, and a Rust-based local distribution.

## Decision

Use KCL `.k` modules as canonical model source. Pin the Rust compiler/evaluator core to a reviewed release commit. Evaluate in a separate local worker process so timeout, failures and evaluator state do not affect the Axum server. This uses the Rust core directly; it does not require the Go-based KCL CLI on the user's computer.

Keep authored source distinct from the rendered JSON projection. Validate generated or edited models against an immutable app contract. Preserve the same revision, proposal-review, history and automation boundaries.

Project model evaluation permits the supported pure standard-library imports. Host-file access, plugins and networking are outside the modeling contract. An AST walker checks imports recursively, including conditional and nested statements, before evaluation. Package-aware model imports can be expanded deliberately alongside the dependency/context index.

## Migration

Back up original CUE source, local history and interview records privately. Compare compiled model snapshots before and after migration. Keep interview questions, alternatives, decisions and stable identifiers. A legacy source conversion may materialize language-specific expressions; record that transformation and retain the original authored source rather than claiming a lossless language translation.

The public example, source editor, Codex prompts, tool descriptions, exports, packaging, CI and documentation migrate together. Historical release notes remain historical; they are not rewritten to claim earlier releases used KCL.

## Consequences

The native evaluator adds Rust dependencies and build cost, while removing the runtime CUE/Go installation requirement. KCL merge and override semantics require explicit tests; CUE syntax and constraint behavior cannot be carried over by renaming files.

This choice alone does not solve large-project indexing, incremental validation, diagram virtualization or minimal AI context selection. Those remain separate implementation work.

## References

- [KCL component architecture](https://www.kcl-lang.io/docs/community/contribute/architecture)
- [KCL Rust API](https://www.kcl-lang.io/docs/reference/xlang-api/rust-api)
- [KCL language tour](https://www.kcl-lang.io/docs/reference/lang/tour)
