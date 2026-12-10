# 0026 — Index Unicode source positions in the pinned KCL dependency

Status: accepted. Date: 2026-12-11.

## Context

Profiling a synthetic bilingual project located substantial cost in source parsing. The pinned KCL source-position cache retains only the last lookup, so backward queries rescan earlier multibyte characters. A focused regression also demonstrated an incorrect character position when advancing from the start of a multibyte character. Imported source maps share the defect.

## Decision

Patch only the small `rustc_span` dependency through Cargo, preserving its upstream notices and provenance. Build cumulative UTF-8 extra-byte counts once for ordinary and imported source files; answer each position query with binary search. Keep the original invalid-boundary assertion. Run the dependency's regression tests explicitly alongside SysGraf's integration tests.

## Alternatives and consequences

Escaping Japanese into ASCII changes the authoring experience and does not address arbitrary source-position correctness. Increasing the worker deadline does not repair the faulty cache. Skipping independent validation would weaken the model boundary. A narrowly documented dependency patch permits the correction while retaining the pinned evaluator and all existing validation stages.

The index consumes additional bounded memory per source file. Vendoring introduces maintenance work: compare this patch with upstream when updating KCL and remove it when equivalent behavior is included upstream. See the separate patch record for exact provenance and modified files. Performance results must compare identical compiled models, and compilation improvements do not certify browser scalability.
