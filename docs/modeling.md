# Modeling with CUE

The source is a set of `.cue` files in `models/`, all in `package architecture`. Files unify into one `model`. `schema.cue` describes the application contract; it is read-only in the UI and is also enforced by the server independently.

The first version supports file composition within one package. It does not yet load arbitrary nested CUE packages, remote imports, or registries. See [ADR 0002](adr/0002-cue-source.md) for the long-term module direction.

## Elements and relationships

A minimal new context can be saved as `billing.cue`:

```cue
package architecture

model: {
    contexts: billing: {en: "Billing", ja: "請求"}
    nodes: pay_invoice: {
        kind: "intent"
        name: {en: "Pay an invoice", ja: "請求書を支払う"}
        description: {en: "Settle an outstanding invoice.", ja: "未払いの請求を精算する。"}
        context: "billing"
        intent: "pay_invoice"
        x: 30
        y: 130
        properties: {}
    }
}
```

Allowed kinds: `principal`, `intent`, `command`, `event`, `service`, `aggregate`, `entity`, `api`, `view`, and `policy`. Each node has a stable map key, context, intent reference (or empty string), coordinates, localized name/description, and string-valued properties.

Relationships live under `model.links`, keyed by stable ID, with `from`, `to`, and localized `label`. Both endpoints must exist. The first version checks referential integrity, not a comprehensive DDD relationship grammar.

Locale maps require English and permit additional language tags. The UI currently supports English and Japanese and falls back to English for model labels. Schema field names and user-authored technical identifiers are not translated.

## Composition rules

Use a file per bounded context or cohesive subdomain. Give shared elements a single owner and reference their stable IDs elsewhere. CUE unification rejects incompatible duplicate values; it is not last-write-wins merging. Avoid copying the same owned element into multiple files.

The application edits one complete file at a time. It preserves all other files and validates the assembled model. CUE features such as definitions, references, and constraints survive because SysGraf persists original CUE text, not regenerated JSON. The initial seed happens to use JSON-compatible object syntax inside valid CUE.

## Scaling direction

The [technical specification](technical-spec.md#scale-up-design) defines planned context packages, dependency indexing, separate view layout, and focused validation. Do not assume that file modularity alone guarantees large-model performance. This release compiles the complete workspace and renders the selected view as DOM/SVG.
