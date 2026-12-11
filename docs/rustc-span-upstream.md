# Local source-position patch

Source: `compiler_base/3rdparty/rustc_span` in [kcl-lang/kcl at ebd6893bc8bdb00fe367f010320db01c01238746](https://github.com/kcl-lang/kcl/tree/ebd6893bc8bdb00fe367f010320db01c01238746/compiler_base/3rdparty/rustc_span), package version 0.1.2. Existing copyright and license notices remain in `src/LICENSE` and the source headers.

Local differences:

- Specify the upstream workspace edition (2024) directly so this small crate can be patched independently.
- Replace the single-position UTF-8 character cache with cumulative extra-byte counts and binary search. Populate the index for both ordinary and imported source files.
- Index cumulative display widths of non-narrow characters for ordinary/imported files; replace per-query range scans with prefix differences after binary search. Tabs keep the upstream fixed width of four; zero-width and wide characters retain their existing semantics. The index adds one `usize` per non-narrow character plus its initial zero.
- Add tests for display columns against a linear oracle across normal, cloned and imported sources, including reverse queries, tabs, combining marks, emoji, line boundaries and empty files.
- Add tests for forward/backward Unicode positions, line/column locations, imported maps, ASCII/empty/cloned sources, and rejection of positions inside a multibyte character.

The original cache skips a multibyte character when advancing from its starting byte position, and rescans earlier characters when a query moves backwards. The local tests reproduced the incorrect character position before this patch. This patch changes position lookup only; it does not alter KCL evaluation, source import restrictions or SysGraf's independent contract validation.

Reassess this patch when upgrading the pinned KCL revision. Run the crate tests and SysGraf's native KCL/direct-edit tests before removing it. Performance measurements must compare equivalent compiled models; this file does not claim an end-to-end scale guarantee.
