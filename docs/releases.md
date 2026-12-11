# Releases

`main` is the sole long-lived source of truth. Each change follows a short-lived branch → PR → self-review/fixes → all checks green → squash merge → branch deletion → release.

## Version sequence

Versions are a three-digit base-100 counter, formatted `vA.B.C`, each component 0–99 without leading zeroes. Examples: `v0.0.1`, `v0.0.2`, `v0.0.99`, `v0.1.0`, `v0.99.99`, `v1.0.0`. They are not semantic compatibility promises. The sequence stops at `v99.99.99`.

Before merging a PR, fetch tags and run `python3 scripts/release_version.py`. Set the corresponding package version in `Cargo.toml`/`Cargo.lock` and add that version's practical changelog entry. If another PR merged first, update your version before merging.

## Automated delivery

CI runs Rust format/lint/tests, JS and release-counter tests, documentation checks, browser/accessibility scenarios, real-container generated-code red/green conformance, and package builds/smoke tests for Linux x86-64, macOS ARM64, and macOS Intel. The aggregate `Merge gate` requires all prerequisite jobs to succeed.

After merge, main CI repeats the checks, builds release archives, computes SHA-256 checksums, verifies the next version against Cargo and CHANGELOG, and creates a GitHub release at that exact merged SHA. Release notes are extracted from the changelog. No long-lived release branch or direct main version commit is necessary.

Enable branch protection requiring `Merge gate`, and auto-delete merged branches. Self-review is required by project policy; this owner-driven workflow does not require another human's approval when the owner has authorized self-merge.

## Failure recovery

If release creation fails before publishing, inspect the failed step and rerun only after correcting the underlying issue through a PR when code changes are necessary. Never move a published tag. If the exact tag already exists for the same commit with complete assets, treat publication as complete; do not create an extra release for a workflow retry. A failed main build must not publish.

## Packaging

Archives contain the server, `sgf` CLI, native `sgf-model` worker, static interface, seed models, documentation, the Rust/HARM generator image build context, launchers, licenses and dependency notices. Personal `.sysgraf` state and credentials are excluded. Binaries are currently unsigned/not notarized; release notes and installation docs state this. The hosted sysgraf.com service has a separate deployment lifecycle and is not deployed by this workflow.
