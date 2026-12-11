# Third-party notices

First-party SysGraf code is MIT OR Apache-2.0. Dependencies retain their own terms.

- **HTMX 2.0.11**: bundled in `static/vendor/htmx.min.js`; BSD 2-Clause license, retained in `static/vendor/HTMX-LICENSE`. Source: https://github.com/bigskysoftware/htmx.
- **KCL 0.13.4 Rust core**: compiled into the isolated `sgf-model` worker; Apache License 2.0, retained in `docs/KCL-LICENSE`. Source: https://github.com/kcl-lang/kcl. The compiler commit is pinned in Cargo.toml; release archives include dependency license notices.
- **Rust dependencies**: exact versions are recorded in `Cargo.lock`; release bundles include dependency license metadata generated from Cargo package metadata. Source/library licenses remain applicable.
- **Playwright and axe-core** are development/test dependencies recorded in `package-lock.json` and are not bundled in the application archives.

The application uses system fonts and makes no third-party font requests.

## Patched KCL source-position dependency

`vendor/rustc_span` retains the upstream Rust/KCL notices under MIT OR Apache-2.0. The source revision, local modifications and maintenance instructions are recorded in [the patch record](docs/rustc-span-upstream.md). Release dependency-license collection includes its original `src/LICENSE`.

## Patched KCL semantic compiler

`vendor/kcl-sema` retains KCL's Apache-2.0 license in its `LICENSE` file. The pinned source, ownership changes and maintenance checks are documented in [the semantic compiler patch record](docs/kcl-sema-upstream.md). Release dependency-license collection includes this license.
