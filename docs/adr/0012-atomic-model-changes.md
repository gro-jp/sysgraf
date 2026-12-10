# ADR 0012: Publish coordinated model changes with directory exchange

Status: accepted. Date: 2026-12-10.

## Problem

Moving a concept between modules can invalidate either file in isolation. Publishing a validated multi-module proposal through independent file renames also exposes intermediate, invalid states after interruption.

## Decision

Validate the complete candidate source map, retain the previous source in history, stage a complete sibling model directory, then exchange the staged directory with `models/` atomically. Keep the per-project write lock through publication and serialize application source reads with that lock. Preserve untouched source bytes and non-model files; never follow symlinks while copying or replacing staged files.

Use the safe Rustix `renameat_with` API. Linux provides `RENAME_EXCHANGE`; macOS provides swap renaming. Filesystem support is required. A failed exchange must leave the original directory in place, with no sequential-rename fallback. A directory-sync error after publication must explicitly report that the new model is already visible and durability is uncertain.

## Alternatives

A database transaction would change the inspectable authored-file contract. A symlink to versioned generations would require migrating ordinary model folders and introduce cleanup and external-editor behavior changes. A journal plus sequential renames could recover after restart but still expose partial generations before recovery. Directory exchange retains the ordinary directory interface and a single publication point.

## Consequences

Staging copies the model directory and requires temporary disk capacity. Interrupted processes can leave ignored `.sysgraf-stage-*` directories; these are not active models. Automatic cleanup is deferred. External writers and multiple servers targeting the same project remain unsupported. Process-exit tests cover publication boundaries, not every filesystem or power-loss scenario. Single-module saves retain their existing rename path.

## References

- [Rustix renameat_with](https://docs.rs/rustix/latest/rustix/fs/fn.renameat_with.html)
- [Linux renameat2 exchange semantics](https://man7.org/linux/man-pages/man2/renameat2.2.html)
- [Apple filesystem swap-renaming capability](https://developer.apple.com/documentation/foundation/urlresourcekey/volumesupportsswaprenamingkey)
