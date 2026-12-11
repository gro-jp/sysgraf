# 0030 — Generator profiles separate stack rules from job orchestration

Status: accepted. Date: 2026-12-11.

## Context

P21 calls for later language and framework generators. The initial Rust/HARM implementation embedded Cargo commands, source paths, provider instructions, and test-output parsing in the shared job workflow. A second generator would have required changes throughout that workflow.

## Decision

Define a trusted application profile interface with a stable, versioned ID, bilingual metadata, source policy, fixed scaffold, authoring contract, runtime image requirements and commands, test-output adapter, and exported setup instructions. Register profiles in one catalog. Rust/HARM remains the only installed production profile.

The shared application retains project ownership, reviewed specification capture, bounded provider calls, source-path and size checks, scaffold ownership, immutable acceptance tests, container isolation, execution deadlines, inventory/result agreement, red/green phase checks, repair limits, revision preservation, review fingerprints, and historical export. A profile parses its runner's output into named observations; the application decides whether those observations satisfy the captured test plan. Profile commands run inside the existing isolated container, without shell interpolation or host project mounts.

New jobs capture their profile metadata, policies, authoring contract and setup instructions. Their review fingerprint includes this capture and their exact output files. Export uses captured data without requiring the profile to remain installed. Records from before profiles retain their existing fingerprint and export representation.

Profiles are compiled, trusted application extensions. Generated source and KCL models cannot register profiles or change execution policy. Runtime discovery exposes installed capabilities; it does not download or execute plugin installers. Changing an existing profile's incompatible contract requires a new profile ID.

## Alternatives and consequences

Keeping stack checks in each orchestration stage makes a nominal plugin interface ineffective. Allowing a profile to decide whether its own execution counts as success would permit bypassing the shared TDD rules. An unrestricted external executable plugin protocol would introduce a separate host-code execution boundary that this increment does not implement.

Contributors can add a profile and its prepared runtime without rewriting the shared job flow. External plugin installation, new production language profiles, arbitrary dependency resolution, and large-project generation remain separate work. The alternate test profile is a deterministic protocol fixture, not a working language generator; real Rust-container conformance remains required.
