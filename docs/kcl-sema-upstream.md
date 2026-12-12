# Local KCL semantic compiler patch

Source: `crates/sema` in [kcl-lang/kcl at ebd6893bc8bdb00fe367f010320db01c01238746](https://github.com/kcl-lang/kcl/tree/ebd6893bc8bdb00fe367f010320db01c01238746/crates/sema), package 0.13.4. The upstream Apache-2.0 license is retained in `vendor/kcl-sema/LICENSE`. Other source and fixtures remain upstream code.

## Local differences

- Resolve upstream workspace version/edition and dependency references explicitly to the same pinned commit; expose repository/license metadata for packaging. Add the crate as a workspace member so its original library tests and local regression tests run through the root lockfile. The application remains the default workspace member; the existing source-position crate is also an explicit member so its standalone format command still works.
- In `src/pre_process/config.rs`, recursively normalize owned config entries by moving them through the original ordered buckets. Retained nodes, including nested configs and schema configs, are reused instead of repeatedly deep-cloned. The initial collection of entries across modules still clones as upstream does.
- Filter redundant statements in place while retaining original order and allocations.
- Keep the original borrowed normalization function under `cfg(test)` as a semantic oracle. Tests compare full AST values, including node IDs/source locations, for duplicate keys, override/union/insertion operations, unpacking and nested schemas. Allocation-retention assertions reproduce the prior unnecessary copying without machine-dependent timing thresholds. Existing upstream merge/override tests remain enabled.

The private prototype's allocation-retention tests failed against the original implementation before these changes; all 66 semantic library tests then passed. App contract, scope, worker and direct-edit tests also passed against the candidate. Whole-worker comparisons included accepted models, rejected types/syntax, bilingual diagnostic positions, modular merges/conflicts and immutable contract enforcement. This is test evidence, not a proof that every program is equivalent.

## Borrowed union traversal

Subtype checks now borrow the ordered members of a union instead of allocating a copied vector before each traversal. The internal borrowed accessor retains the original invalid-type diagnostic; the public owned accessor remains unchanged. Member order, short-circuit evaluation, recursive flags and subtype rules are unchanged.

The allocation regression failed against the original repository implementation before this change. Its allocator counts only the current test thread and verifies that the upstream oracle still allocates. A second test compares 1,800 combinations of unions, literals, primitives, lists and dictionaries under both `check_left_any` modes against the retained original function. The oracle is test-only. Full-worker comparisons against the published baseline matched 25 accepted/rejected cases, including Unicode diagnostics, restricted imports, immutable-contract checks and a thousand-use-case model. Two local runs of that large fixture showed approximately 10–16% lower worker time; these are fixture-specific observations, not universal performance or capacity guarantees.

## Maintenance

Run `cargo test -p kcl-sema --lib --locked` and `./scripts/check.sh`. CI includes both patched dependency library suites and formatting of the modified file. Clippy uses `--no-deps` to keep its strict warning gate on SysGraf targets, matching the scope before this upstream crate became a local workspace member. Preserve the upstream license in release dependency notices. Reassess the patch when changing the pinned compiler revision, and compare source positions and rejected programs as well as successful output before removing it.

The patches change config AST ownership and union traversal allocation. Type-union/subtyping rules, source import restrictions, immutable-contract validation and revision checks are untouched. Measurements showed lower cold compilation time on some synthetic fixtures, but do not establish reliable capacity for arbitrary projects. Whole-project compilation, input limits and the existing 30-second worker deadline remain.
