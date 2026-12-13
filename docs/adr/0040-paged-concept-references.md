# ADR 0040: Page concept references outside error diagnostics

Status: accepted. Date: 2026-12-13.

## Decision

Keep removal errors small and machine-readable, and provide a separate revision-checked read operation for the complete reference report. The dialog pages that report instead of treating error text as its data source.

A model with hundreds of references exceeded the operation queue's diagnostic limit. Byte truncation made its JSON detail invalid, leaving the dialog without its reference list. Raising the general error limit would leave both error payloads and the DOM growing with the project. Returning only a sample without a complete-report operation would hide relevant blockers.

## Consequences

Error detail remains a JSON array of complete paths, but it is a bounded diagnostic sample rather than a completeness contract. Agents use the discoverable reference operation to enumerate every path. Each page uses the captured model revision so edits cannot silently mix reference lists from different models. UI pages keep the reference list bounded and expose the same navigation through browser automation.

The generic operation diagnostic bound and the prohibition on implicit cascades remain. This addresses reference-report size; it does not claim complete large-project performance acceptance. Input/output contracts belong in the [technical specification](../technical-spec.md#unreferenced-concept-removal).
