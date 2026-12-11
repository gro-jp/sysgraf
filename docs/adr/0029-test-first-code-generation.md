# 0029 — Test-first code generation

Status: accepted. Date: 2026-12-11.

## Context

P21 requires generated Rust/HARM code with observed failing tests before implementation, reviewable execution evidence, and a boundary for future generators. A provider's claim that tests passed is insufficient. Compiling generated Rust on the user's host would also execute untrusted compiler inputs and test code with access to local work.

## Decision

Use a reviewed specification artifact as an immutable generation input, retaining its project, source revision, artifact hash and review timestamp. Capture it under the project lock. An unreviewed artifact or a mismatched hash cannot start generation. Specification review remains separate from generated-code review. Generated jobs capture the complete runnable file set, including the app-owned scaffold, and bind it into the code-review fingerprint. Historical downloads use that captured set rather than current application templates.

Separate provider output into a test plan with compilable stubs and a subsequent implementation. SysGraf owns the dependency manifest, lockfile, entry point and HTMX asset. Provider paths and aggregate source sizes are validated before packaging. Implementation output cannot replace acceptance tests or the app-owned build files.

Execute each phase in a fresh container, using one resolved image ID throughout the job. The prepared Rust/HARM image pins the toolchain and dependency lockfile. Runtime containers have no network, host mounts or forwarded host credentials, run as a non-root user, and have bounded resources, writable temporary storage and execution time. These controls reduce exposure; they are not an absolute isolation guarantee. The isolated `/work` temporary filesystem explicitly permits execution for Rust compiler macros and test binaries; `/tmp` remains non-executable. Containers require a separately installed compatible runtime.

Compile before running tests. Compare the discovered acceptance-test inventory against the plan, then require observed assertion failures for the red phase and all named cases passing for green. Compiler failures, missing or ignored cases, timeouts and truncated output are failures of generation, not valid red evidence. Clear the generated package's build cache before each phase so the prepared image's warm-up binaries cannot masquerade as generated tests. Preserve dependency caches only. Record cleanup failures as failures too.

Before the valid red phase, allow at most two compiler-feedback repairs for completed compiler failures with successful cleanup. Preserve every plan and execution record before the next provider call, bind those records into review fingerprints, and require unchanged case names, specification references and expectations. Generated source still requires semantic review: unchanged case metadata alone cannot prove unchanged assertion meaning. Once valid red evidence exists, keep acceptance-test bytes immutable through implementation and export. Permit at most two implementation repairs for completed compiler or test failures, retaining all source/evidence and patching the previous implementation rather than discarding its unchanged modules. Runtime, inventory, timeout, truncated-output and cleanup failures stop the job.

## Consequences and remaining work

The initial prepared profile has a fixed dependency set. This does not yet cover arbitrary storage engines, external services or every specification. Capability negotiation and the generator extension boundary must make such limits explicit rather than silently omitting requirements.

The fixed profile implements isolated execution, reviewed inputs, durable jobs, bounded repairs and exact-file review/export through the bilingual UI and shared automation catalog. Capability negotiation and the generator extension interface remain unfinished. A public task example has completed real-Codex generation, independent red/green execution, browser interaction checks and exact-file CLI export. The synthetic task-app conformance test demonstrates red/green execution only; it does not certify generated applications, clinical behavior or complete test coverage. The merge gate includes a separate real-container conformance job so this test cannot be silently skipped by the ordinary unit suite.
