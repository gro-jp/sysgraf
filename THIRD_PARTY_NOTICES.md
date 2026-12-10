# Third-party notices

First-party SysGraf code is MIT OR Apache-2.0. Dependencies retain their own terms.

- **HTMX 2.0.11**: bundled in `static/vendor/htmx.min.js`; BSD 2-Clause license, retained in `static/vendor/HTMX-LICENSE`. Source: https://github.com/bigskysoftware/htmx.
- **CUE 0.18.0**: bundled as a separate executable in release archives; Apache License 2.0, retained in `docs/CUE-LICENSE`. Source: https://github.com/cue-lang/cue. Its Go module dependencies are recorded by the CUE upstream release; the release packaging script includes generated dependency license notices.
- **Rust dependencies**: exact versions are recorded in `Cargo.lock`; release bundles include dependency license metadata generated from Cargo package metadata. Source/library licenses remain applicable.
- **Playwright and axe-core** are development/test dependencies recorded in `package-lock.json` and are not bundled in the application archives.

The application uses system fonts and makes no third-party font requests.
