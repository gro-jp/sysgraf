# ADR 0039: Remove concepts without implicit cascades

Status: accepted. Date: 2026-12-13.

## Decision

Direct concept removal deletes one unreferenced concept after source review. Existing relationships, ownership references, scenario occurrences and behavior cases block removal and are identified to the user. Authored text that happens to contain the same identifier is not a semantic reference.

Automatic cascades could discard useful workflows or test evidence. Asking users to approve an arbitrary compiled-model rewrite would also lose authored KCL expressions and comments. We therefore use the existing source-preserving edit and exact-effect validation boundaries, with revision checks and history.

## Consequences

Users can remove isolated concepts through the UI and automation interfaces while preserving the rest of their model. Changes to coupled records still use the reviewed source/change-set workflow. For example, deleting an event handler and its required incoming subscription must happen together; removing the subscription first would violate the DDD contract. Explicit multi-record removal could be added later with its own review contract.

Computed or ambiguous source ownership remains a source-editing task. The command identifies structural references; it cannot infer dependencies hidden in arbitrary user-authored prose or external systems. See the [technical contract](../technical-spec.md#unreferenced-concept-removal) for interfaces and validation details.
