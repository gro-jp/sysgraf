# Changelog

Versions are sequential release numbers, not semantic-version compatibility promises. Each entry describes what users can do differently and what still needs work.

## v0.0.1 — 2026-12-10

### Added

- A local Rust architecture workspace with an intent-led clinical-platform example.
- Context and intent filtering, search, graph pan/zoom, element inspection, and an accessible outline.
- Modular CUE source editing, validation, draft recovery, revision checks, and local history backups.
- Local Codex CLI proposals with validated CUE, graph preview, explicit apply/discard, and change counts.
- English/Japanese interface and example labels, keyboard interaction, reduced-motion support, and offline model viewing.
- Downloadable local bundles, contributor and architecture docs, screenshots, test pipeline, and sequential-release automation.

- Bilingual meeting views: English/Japanese side-by-side cards in either order, with explicit missing-translation states.
- `sgf` CLI, stdio SysGraf MCP server, and progressive native WebMCP support share a validated feature catalog and an acknowledged browser control bridge.

### Known limitations

- This is a local preview; sysgraf.com hosting is planned and not deployed by this release.
- CUE composition is currently one package of flat files. Versioned packages, incremental validation, and very-large-model benchmarks are future work.
- Edit through CUE or Codex; visual element creation and persisted drag layout are not implemented.
- Chat changes one module at a time, sends the workspace to the CLI's provider, and has a 2 MB context limit.
- Windows packages and signed/notarized macOS applications are not yet available.
- Automated tests cover defined behavior; manual assistive-technology and linguistic review remain necessary.
