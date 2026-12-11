# Generate code from a reviewed specification

The initial profile targets Rust/Axum/Maud/HTMX. A compiled profile interface supports future generators; Rust/HARM is the only installed production profile. External plugin installation and other production languages remain future work.

SysGraf can ask your preferred local assistant CLI to write acceptance tests, observe them failing against compilable stubs, then implement the specification and run the same tests again. The project retains both phases and their output. Your saved KCL model is unchanged.

## Prepare the local runtime

Download and extract a SysGraf archive from [Releases](https://github.com/gro-jp/sysgraf/releases). You need an authenticated Codex, AGY or Claude Code CLI and a running Docker or Podman environment. The archive includes the generator build context; generating and exporting code does not require Rust or Node.js on the host. Building the runtime downloads a pinned Rust base image and locked dependencies; subsequent generated-code execution uses an offline container with no host project mounts.

From the extracted SysGraf folder, prepare the image and start the app:

```sh
docker build --tag sysgraf-generator-rust-harm:1.100.1-v1 generators/rust-harm
./start.sh
```

For a source checkout, follow [Build from source](../README.md#build-from-source) and use `cargo run --bin sysgraf` instead of `./start.sh`.

The build context is the supplied `generators/rust-harm` directory. See [Docker's build reference](https://docs.docker.com/reference/cli/docker/image/build/) for the image-build command.

With Podman, use:

```sh
podman build --tag sysgraf-generator-rust-harm:1.100.1-v1 generators/rust-harm
SYSGRAF_GENERATOR_RUNTIME=podman ./start.sh
```

On macOS, Podman needs a running Linux virtual machine. If your configured machine is stopped, start it with `podman machine start`; see the [Podman machine reference](https://docs.podman.io/en/latest/markdown/podman-machine-start.1.html). SysGraf does not install or start container infrastructure automatically.

`SYSGRAF_GENERATOR_IMAGE` can select a differently named local image built from this profile. Incompatible image labels are rejected. Changing an image tag during a job does not change that job's resolved image ID.

## Generate and review

1. Open a project and save the model you want to implement.
2. Open **Specifications**, generate a specification, inspect its proposed requirements and source evidence, and mark the exact artifact reviewed.
3. Choose **Generate code from this specification**, or open **Code** and select a reviewed specification.
4. Select the installed **Generator**, then choose **Generate code**. The panel shows the current phase. Closing the panel does not cancel the job; reopen it to continue following progress.
5. Inspect the acceptance cases, their recorded failing/passing outcomes, and generated source files. Expand **Execution evidence** for compiler and test output.
6. Review the code and evidence, then download the TAR archive or JSON bundle. Downloading does not deploy or execute the code on your host.

The same case can pass while the job fails a later full test run; always inspect the overall status and evidence. A compiler error is not a valid failing-test phase. Interrupted jobs retain their last checkpoint and do not restart automatically. New generation creates a new job.

English, Japanese, English → Japanese and Japanese → English apply to generated summaries and case expectations. Source code and external compiler output retain their original text. Unsaved browser drafts, proposal previews and offline mode block new generation. Offline mode also blocks review and download.

## Use a download

Extract the TAR into a new directory. It contains the exact captured source, entry point, manifest, dependency lockfile, acceptance tests, bundled HTMX, scaffold license notices and bilingual startup instructions. `SYSGRAF-GENERATION.json` retains the reviewed specification and actual execution evidence. The JSON download carries equivalent files and evidence for automation.

A later SysGraf upgrade does not substitute new scaffold files into an old job's export. The review fingerprint binds the captured runnable files and test evidence. Published dependency versions and captured container image IDs remain inspectable.

## CLI, MCP and browser automation

`generation_profiles` lists installed generators without requiring a project. Generation jobs and artifacts remain project-scoped. Use `sgf tools` to inspect the full schemas. The native operations are `generation_start`, `generation_list`, `generation_get`, `generation_bundle`, `generation_review` and `generation_export`. They are also available through MCP and WebMCP.

```sh
sgf --project PROJECT_ID generation_list
sgf --project PROJECT_ID generation_start --json '{"specification":"SPECIFICATION_ID","artifact_hash":"REVIEWED_SPECIFICATION_HASH","generator":"rust-harm-v1"}'
sgf --project PROJECT_ID generation_bundle --json '{"id":"GENERATION_ID"}'
sgf --project PROJECT_ID generation_review --json '{"id":"GENERATION_ID","artifact_hash":"GENERATION_HASH"}'
sgf --project PROJECT_ID generation_export --json '{"id":"GENERATION_ID","artifact_hash":"GENERATION_HASH","format":"tar"}'
```

`generation_export` returns filename, MIME type, encoding and content. TAR content uses Base64; JSON uses UTF-8 text. Browser tools operate the real panel: `browser_generations_open`, `browser_generation_state`, `browser_generation_specification`, `browser_generation_generate`, `browser_generation_select`, `browser_generation_file`, `browser_generation_review`, `browser_generation_download` and `browser_generations_close`.

## Verified public example

The public task-lifecycle example produced six compilable acceptance tests that failed against stubs, then passed unchanged against the generated implementation. The full generated-project test run passed too. Browser checks exercised blank-title validation, literal rendering of markup-like titles, stable task IDs, moving a task to Done, reload and keyboard submission. The example fit a 390px viewport and had no violations in the automated WCAG 2/2.1 A/AA checks used for that run.

Review through the real Code panel and TAR export through `sgf` retained the exact tested files and execution evidence, including the acceptance-test hash. The source model revision remained unchanged. Generated code stayed in a resource-bounded offline container without host mounts; a loopback test bridge exposed only its local HTTP responses for browser checks. This verifies this bounded example, not arbitrary specifications or the private clinical model.

## Current limits

The Rust/HARM profile has a fixed dependency set and a 1 MiB generated-source limit. Provider prompts are limited to 2 MiB and fail explicitly rather than silently dropping requirements. Arbitrarily large specification-to-code generation, database/service-specific profiles and executable plugin installation are unfinished. Implementation compiler or test failures can trigger at most two repairs; acceptance-test files cannot change. Each attempted implementation and its execution output remain inspectable, including after the retry limit is reached. Before a valid red phase, compiler errors can trigger at most two repairs; all attempted plans and compiler results remain in the execution evidence. Timeouts and runtime failures are not retried, and acceptance tests become immutable once the valid red phase completes. The current task-app conformance fixture verifies the runner; it does not demonstrate full clinical-system generation or production readiness. Test coverage and semantic quality still require review.

Implementation contracts live in the [technical specification](technical-spec.md); the execution decision is recorded in [ADR 0029](adr/0029-test-first-code-generation.md).

Contributors can follow [Add a generator profile](generator-profiles.md) to implement and verify another compiled generator.
