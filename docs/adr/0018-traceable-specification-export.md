# ADR 0018: Specification drafts retain captured inputs and explicit references

Status: proposed. Date: 2026-12-11.

## Problem

A specification generated from a growing project must identify the model revision and interview decisions it describes. Sending the entire workspace for every generation call wastes context, while accepting unchecked prose can hide missing use cases or invented references. Generation must not overwrite authored KCL or imply that proposed tests have executed.

## Decision

Capture the saved KCL files, compiled model and complete recorded interview decisions together under the project write lock. Bind the capture to its project, source revision and a fingerprint covering the compiled model and decisions. Retain this capture with the output; application metadata is never supplied by the provider.

Partition the semantic records into deterministic bounded batches. Each context, concept, relationship, scenario and decision is required in exactly one batch. Include referenced concepts, their intents and bounded contexts as dependencies. Keep scenario occurrences and transitions intact. Reject an individual record whose dependency closure exceeds the prompt budget rather than truncating it. Archive raw KCL with the result; these semantic batches do not transmit raw KCL or claim to extract arbitrary native KCL constraints.

Run local Codex sequentially with a strict bilingual response schema. Validate each result for known references and coverage of every required record. Distinguish source-based sections from proposed additions. Assign globally unique section IDs after validation. Publish no partial completed artifact if a provider call or validation fails. These checks establish structural traceability, not semantic correctness of generated prose.

Store jobs within their project, publish durable records atomically, and expose lightweight status responses separately from complete source bundles. A persisted generating job with no live runtime owner is interrupted. Ready output remains unreviewed. Source editing after capture does not rewrite the captured artifact.

Expose generation, listing, status and bundle retrieval through the shared automation catalog as well as project-scoped HTTP endpoints. Record review against a fingerprint of the captured input identity and validated output. Export self-contained Markdown or a complete JSON bundle with explicit review status. Escape provider prose and isolate source evidence as code; source citations resolve inside the Markdown document. The bilingual panel uses the same review/export operations as automation.

## Consequences

Exports can be inspected against the exact inputs seen by the generator, including all interview alternatives and actual choices. Failed jobs retain their captured inputs without changing the model. Large projects with many separate records can use multiple calls; one oversized scenario or record currently fails explicitly. There is no guarantee that coverage checks detect false prose, and generated behavior specifications are not executable test results.

Typed contract extraction, semantic cross-batch reconciliation and resumable partial batches remain subsequent work. Source coverage alone does not complete the broader requirement for fully typed design artifacts.
