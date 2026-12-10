# Installation

## Download and launch

Download a platform archive from [GitHub Releases](https://github.com/gro-jp/sysgraf/releases/latest). Available automated release targets are macOS Apple Silicon, macOS Intel, and Linux x86-64. Extract the complete archive into a writable folder; do not launch from inside an archive viewer.

**macOS:** double-click `Start SysGraf.command`. The builds are not yet signed or notarized. If macOS blocks the application, review the downloaded source/release and use the OS's **Privacy & Security → Open Anyway** flow for trusted downloads. Do not disable Gatekeeper globally. You can also open Terminal in the extracted folder and run `./start.sh`.

**Linux:** run `./start.sh` in the extracted folder. The package targets a recent glibc-based distribution. If your system is incompatible, use the source build below.

The launcher opens http://127.0.0.1:3000 and keeps a terminal running. Press **Ctrl+C** in that terminal to stop the server. The example remains in `models/`; your new projects, their source, interviews and history live under `.sysgraf/projects/`. When upgrading, back up **both `models/` and the complete hidden `.sysgraf/` directory**; replace program files separately. Browser drafts are separate local browser storage.

Windows support and signed desktop installers are planned, not available in this release.

## Build from source

Requirements: Git, Rust via rustup, and Go 1.26 or later. The repository's `rust-toolchain.toml` selects Rust 1.100.1. Ensure `$HOME/.cargo/bin` precedes other Rust installations on `PATH`.

```sh
git clone https://github.com/gro-jp/sysgraf.git
cd sysgraf
./scripts/setup.sh
cargo run
```

`setup.sh` installs CUE 0.18.0 into the repository's `.tools` directory. Node.js is needed only to run browser tests, not to build or run the application.

## Optional Codex CLI

Install the CLI using the [official instructions](https://developers.openai.com/codex/cli/), then run `codex login` and confirm `codex login status`. Restart SysGraf after changing your shell's PATH.

SysGraf invokes `codex exec` in an isolated temporary directory with a read-only sandbox, ephemeral execution, a structured response schema, and no user configuration loaded. Existing authentication remains available. An explicit model can be selected with `SYSGRAF_CODEX_MODEL`; the default is the CLI's default. The CLI/model provider must be able to handle the current workspace context.

## Configuration

| Environment variable | Default | Purpose |
|---|---|---|
| `PORT` | `3000` | Local HTTP port |
| `SYSGRAF_ROOT` | Current directory | Folder containing `models` and `static` |
| `SYSGRAF_CUE` | `.tools/cue`, then `cue` on PATH | CUE executable |
| `SYSGRAF_CODEX` | `codex` on PATH | Codex executable |
| `SYSGRAF_CODEX_MODEL` | CLI default | Optional model override |

Example: `PORT=3100 cargo run`, then visit http://127.0.0.1:3100. The server binds only to 127.0.0.1.

## Troubleshooting

- **Port already in use:** stop the existing server or choose another `PORT`.
- **Workspace validation failed:** run `.tools/cue export models/*.cue -e model`; fix the reported CUE or restore your backup.
- **Codex not found:** check `codex --version` in the same shell used to launch SysGraf.
- **Conflicting revision:** another tab or process changed the files. Reload to get the current model; review your preserved draft against it before saving.
- **Offline:** cached model viewing and browser drafts work; validation, saving, and Codex require the local server.
- **New version appears stale:** the service worker checks the network for the shell. Reload while the server is online; if needed, clear this site's service worker/cache in browser settings.
