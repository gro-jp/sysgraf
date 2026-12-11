# Installation

## Download and launch

Download a platform archive from [GitHub Releases](https://github.com/gro-jp/sysgraf/releases/latest). Available automated release targets are macOS Apple Silicon, macOS Intel, and Linux x86-64. Extract the complete archive into a writable folder; do not launch from inside an archive viewer.

**macOS:** double-click `Start SysGraf.command`. The builds are not yet signed or notarized. If macOS blocks the application, review the downloaded source/release and use the OS's **Privacy & Security → Open Anyway** flow for trusted downloads. Do not disable Gatekeeper globally. You can also open Terminal in the extracted folder and run `./start.sh`.

**Linux:** run `./start.sh` in the extracted folder. The package targets a recent glibc-based distribution. If your system is incompatible, use the source build below.

The launcher opens http://127.0.0.1:3000 and keeps a terminal running. Press **Ctrl+C** in that terminal to stop the server. The example remains in `models/`; your new projects, their source, interviews and history live under `.sysgraf/projects/`. When upgrading, back up **both `models/` and the complete hidden `.sysgraf/` directory**; replace program files separately. Browser drafts are separate local browser storage.

Windows support and signed desktop installers are planned, not available in this release.

### Existing v0.0.1 models

v0.0.2 changes authored source from CUE to KCL. Renaming `.cue` files is insufficient: schema instances, comments, interpolation and merge operators differ. Keep the original application and a complete backup until converted `.k` modules produce the same compiled JSON model. Historical interview transcripts and revision backups should retain their original source language. An automatic end-user migration command is not yet included.

## Build from source

Requirements: Git and Rust via rustup. The repository's `rust-toolchain.toml` selects Rust 1.100.1. Ensure `$HOME/.cargo/bin` precedes other Rust installations on `PATH`.

```sh
git clone https://github.com/gro-jp/sysgraf.git
cd sysgraf
./scripts/setup.sh
cargo run
```

`setup.sh` builds all three Rust binaries, including the native KCL 0.13.4 worker. No Go installation or separate KCL CLI is required. Node.js is needed only to run browser tests, not to build or run the application.

For large models, use an optimized build: `cargo build --release --bins --locked`, then `./target/release/sysgraf`. The debug KCL parser is substantially slower on large source files; downloaded release archives are already optimized.

## Optional assistant CLIs

Install and authenticate [Codex CLI](https://developers.openai.com/codex/cli/), [AGY CLI](https://antigravity.google/docs/cli/using/), or [Claude Code CLI](https://code.claude.com/docs/en/overview). Select it in SysGraf **Preferences**. Restart SysGraf after changing your shell's PATH. A discussion can override the preferred engine without changing your CLI account.

SysGraf invokes `codex exec` in an isolated temporary directory with a read-only sandbox, ephemeral execution, a structured response schema, and no user configuration loaded. Existing authentication remains available. An explicit model can be selected with `SYSGRAF_CODEX_MODEL`; the default is the CLI's default. The CLI/model provider must be able to handle the current workspace context.

## Configuration

| Environment variable | Default | Purpose |
|---|---|---|
| `PORT` | `3000` | Local HTTP port |
| `SYSGRAF_ROOT` | Current directory | Folder containing `models` and `static` |
| `SYSGRAF_MODEL_WORKER` | `sgf-model` beside the server binary | Native KCL worker executable |
| `SYSGRAF_CODEX` | `codex` on PATH | Codex executable |
| `SYSGRAF_AGY` | `agy` on PATH | AGY executable |
| `SYSGRAF_CLAUDE` | `claude` on PATH | Claude Code executable |
| `SYSGRAF_CODEX_MODEL` | CLI default | Optional model override |

Example: `PORT=3100 cargo run`, then visit http://127.0.0.1:3100. The server binds only to 127.0.0.1.

## Troubleshooting

- **Port already in use:** stop the existing server or choose another `PORT`.
- **Workspace validation failed:** read the reported KCL error; fix the source or restore your backup. Ensure `sgf-model` is beside the server binary.
- **Codex not found:** check `codex --version` in the same shell used to launch SysGraf.
- **Conflicting revision:** another tab or process changed the files. Reload to get the current model; review your preserved draft against it before saving.
- **Offline:** cached model viewing and browser drafts work; validation, saving, and assistant calls require the local server.
- **New version appears stale:** the service worker checks the network for the shell. Reload while the server is online; if needed, clear this site's service worker/cache in browser settings.


### Assistant executable paths

Preferences choose an engine, not an arbitrary executable. The server resolves `codex`, `agy` and `claude` from PATH unless `SYSGRAF_CODEX`, `SYSGRAF_AGY` or `SYSGRAF_CLAUDE` supplies an absolute executable path. Restart the server after changing these environment variables. Authenticate each CLI separately using its own instructions; SysGraf does not change your global account or CLI settings.
