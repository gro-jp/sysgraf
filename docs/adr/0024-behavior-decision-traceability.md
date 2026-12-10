# 0024 — Behavior cases reference recorded interview decisions

Status: accepted. Date: 2026-12-11.

## Context

A behavior expectation needs a traceable reason. Interview ADRs already preserve the question, every alternative, recommendation and actual answer. Copying those records into authored KCL would create a second authority for what the user chose.

## Decision

Add optional `decision_ids` to behavior cases. IDs refer to immutable answer positions in the same project's durable interview records. Validate shape and uniqueness in the model; resolve existence at the application boundary on every compilation result, including cache hits. Source-only KCL evaluation checks structure but cannot establish project evidence availability.

Give interview generation its recorded ADRs with exact IDs. Refinement receives evidence for linked cases in its semantic focus, and bounded specification batches carry linked decision records as dependencies. The case inspector opens the existing Decisions panel at the referenced record. Preserve IDs offline; require reconnection to load interview evidence.

## Alternatives and consequences

Embedding ADR copies in each case would allow source edits to rewrite historical answers. Unvalidated string links would silently leave broken evidence chains. Requiring a decision for every case would falsely attribute source-derived or manually authored expectations to an interview.

The source-file revision does not change when interviews gain answers; decision availability must therefore stay outside the compiled-model cache. Interview records are atomically replaced and answered positions are append-only through the application. Arbitrary external file edits are outside that immutability guarantee. Specification captures retain evidence and fingerprint it separately from source revisions.

Copying KCL with decision links into another project requires the associated interview records; a source-only export is not a full project backup. Links establish provenance, not logical entailment or test execution. Unselected alternatives remain evidence, not accepted requirements. Execution evidence and complete project import/export remain separate work.
