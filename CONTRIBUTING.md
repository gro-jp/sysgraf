# Contributing

Start with [project intent](intent.md), the [PRD](docs/prd.md), and [AGENTS.md](AGENTS.md). For a significant design change, discuss its scope before implementation.

1. Create a short-lived branch from current `main`.
2. Write a failing test for the behavior or bug. Observe the failure, implement, and refactor with tests green.
3. Run `./scripts/check.sh`; inspect the browser, including keyboard flow and both supported locales.
4. Update the practical changelog, relevant docs, and screenshots when appropriate.
5. Open a PR explaining the user-visible problem, resulting behavior, tests, and limitations.
6. Self-review the final diff and fix findings. Wait for all required checks before squash merging.
7. Delete the source branch. Release automation publishes the next sequential version from merged `main`.

No long-lived feature or release branches. No React/JSX. Preserve source KCL rather than regenerating it from compiled JSON. Never weaken checks to get a green build. New dependencies should have a clear purpose and compatible licenses.

Contributions are submitted under MIT OR Apache-2.0. See [testing](docs/testing.md) and [releases](docs/releases.md) for the detailed workflows.
