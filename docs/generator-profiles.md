# Add a generator profile

SysGraf currently ships `rust-harm-v1`. The extension interface is compiled into the Rust application; there is no external plugin installer. A model or Codex response cannot register executable generator behavior.

Implement `GeneratorProfile` in `src/generator_profiles.rs` or a dedicated module, then register its `Arc` in `Registry::builtin()`. Start with failing contract tests. Use a new versioned profile ID when making incompatible changes, so an existing ID continues to describe the same generation contract.

| Method | Responsibility |
|---|---|
| `descriptor` | Stable ID, English/Japanese name and description, language, toolchain and framework metadata |
| `source_policy` | Acceptance-test path, required provider files, writable directory/extension pairs and reserved files |
| `scaffold` | Application-owned files, locked dependencies, entry point and appropriate license notices |
| `runtime_contract` | Prepared image and labels; argument vectors for preparation, reset, compilation, inventory, acceptance tests and full tests; compiler/test failure codes |
| `test_evidence` | Parse runner output into named inventory and passed/failed observations; reject malformed or incomplete output |
| `authoring_contract` | Provider instructions describing the profile's source and test conventions |
| `readme` | Captured bilingual setup/run instructions for the exported project |

Commands execute inside the managed container. The shared runtime controls image pinning, network isolation, resource limits, file import, output bounds, deadlines and cleanup. Do not introduce host mounts, host execution or shell interpolation to add a language.

The shared job workflow owns reviewed specification capture, provider calls, source validation, red/green verification, repair limits, immutable acceptance tests and review/export. The runner adapter supplies observations; it cannot declare a job accepted. Inventory must match the declared cases, and phase results must satisfy the shared verifier. Scaffold paths are protected automatically in addition to explicit reserved paths.

Add tests for valid and rejected source paths, scaffold overwrite attempts, malformed/duplicate/missing runner results, compiler failure versus behavioral failure, unchanged acceptance tests, repair limits, cleanup, captured provenance and review/export after the profile is no longer registered. Run a real prepared container as well as deterministic fixtures. The alternate fixture in `tests/generator_profiles.rs` demonstrates a different command/output protocol; it is not a production generator.

Catalog discovery is automatic through `generation_profiles`, including CLI, MCP and WebMCP. The Code panel uses that catalog and submits the selected ID. Browser automation uses `browser_generation_profile`; selection is retained per project. Historical artifacts export their captured files and instructions without looking up the currently installed profile.

See [code generation](code-generation.md) for the user workflow and [ADR 0030](adr/0030-generator-profiles.md) for the boundary and tradeoffs.
