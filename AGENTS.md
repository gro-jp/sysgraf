# Working on SysGraf

## Product and stack

Read `intent.md`, `docs/prd.md`, and the relevant technical spec/ADR before changing behavior. Rust stable is pinned in `rust-toolchain.toml`; use Axum, Maud, HTMX and vanilla ES modules with dynamic imports. Never add React or JSX. KCL is authored source; generated JSON is interchange. Keep user content separate from interface translations.

## Test-first development

For every new behavior or regression fix, first write the smallest meaningful failing test, observe its failure, implement, and run the relevant suite. Rust tests cover model validation, references, persistence, revisions, API boundaries and subprocess outcomes. JS unit tests cover pure graph logic and localization contracts. Playwright covers DOM interactions, accessibility, responsive layout, persistence across reload, offline behavior and the full proposal workflow. Never replace a meaningful test with a weaker assertion to make CI green.

The initial scaffolding predates the test-first instruction; do not claim it was developed with TDD. Subsequent work must follow red/green/refactor. Record known test gaps honestly. Passing checks prove tested behavior, not absence of all possible defects.

Run `./scripts/check.sh` before proposing a merge. Keep screenshots current when appearance changes. All supported UI languages must have matching translation keys, including accessible labels, empty/error states and notifications. Respect reduced motion and keyboard use. Test unsafe content through text rendering rather than HTML interpolation.

## Git workflow

`main` is the single source of truth. Use one short-lived branch per change. Push all changes through a PR; self-review the final diff, fix findings, and wait for every required check to pass. Never merge red or pending checks. Squash merge and delete the source branch. No long-running development or release branches.

Every merge is followed by a release from that exact `main` commit. Versions are a sequential base-100 counter: `v0.0.1` through `v0.0.99`, then `v0.1.0`; all components are 0–99. This is not semantic versioning. Never reuse or move a published tag. See `docs/releases.md`.

Update `CHANGELOG.md` with user-visible outcomes and limitations, not commit noise. Update the PRD only for changed product requirements, specs for changed implementation contracts, and ADRs for consequential decisions. Avoid duplicating the same content in those documents.

## Boundaries

Bind the local app to loopback. Validate Host/Origin on the API. Do not add shell interpolation for KCL or Codex. AI output must pass the same validation as manual source. Preserve revision-conflict checks and backups. Do not log prompt contents or credentials. Do not send Slack/email messages as part of this workflow.

Use MIT OR Apache-2.0 for first-party code and retain third-party notices. Release bundles must carry both licenses and KCL/HTMX notices. Do not include local `.sysgraf` history, personal models, browser drafts, credentials, generated test reports, or `.tools` binaries in Git.

## GitHub account scope

Use `gro-jp` credentials explicitly for this repository's push, PR, settings, and release operations. Do not change the user's global/default GitHub account. Repository-local commit identity is allowed; other repositories and accounts must remain unaffected.
