# ADR 0002: CUE as authored source

Status: accepted for the initial format; package-scale implementation is staged. Date: 2026-12-10.

## Context

Large systems need ownership boundaries, reusable contracts, modular composition, constraints, and predictable conflicts. JSON and YAML alone are serialization formats; they would require additional schema/composition conventions.

## Decision

Use CUE as the editable source, preserve authored text, and compile to a canonical JSON graph. Begin with same-package file composition. Evolve toward versioned bounded-context packages, separate semantic/view definitions, and dependency-aware validation.

## Alternatives

- JSON + JSON Schema: broad tooling, but cross-file composition and constraints require additional machinery.
- YAML + schemas: familiar, but includes/merge semantics are tool-specific.
- Jsonnet: powerful generation, but brings programmable evaluation and separate validation concerns.
- Structurizr DSL: established architecture-as-code, includes, and workspace extension; its modeling focus does not directly cover all intended intent/event/data semantics.
- Smithy: strong service/shape modeling and assembly, but service contracts are only one SysGraf perspective.

## Consequences

CUE unification rejects conflicting constraints rather than silently overriding ownership. Users gain reusable definitions but must learn the language and install or bundle its CLI. Source round-tripping cannot be implemented by serializing the compiled JSON: that loses CUE intent. CUE does not solve graph performance, indexing, or AI context selection by itself.

References: [CUE modules](https://cuelang.org/docs/reference/modules/), [unification](https://cuelang.org/docs/tour/basics/unification/), [Structurizr extension](https://docs.structurizr.com/dsl/cookbook/workspace-extension/), [Smithy model](https://smithy.io/2.0/spec/model.html).

Superseded by [ADR 0009 — KCL model source](0009-kcl-model-source.md). CUE describes the historical v0.0.1 implementation.
