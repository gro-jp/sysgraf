# Modeling with KCL

The source is a set of `.k` files in `models/`, each contributing to `model: Project {...}`. Files compose into one model. `schema.k` describes the application contract; it is read-only in the UI and is also enforced by the server independently.

The first version supports file composition within one package. It does not yet load arbitrary nested KCL packages, remote imports, or registries. See [ADR 0009](adr/0009-kcl-model-source.md) for the long-term module direction.

## Elements and relationships

A minimal new context can be saved as `billing.k`:

```kcl
model: Project {
    contexts: {billing: {en: "Billing", ja: "請求"}}
    nodes: {pay_invoice: DomainNode {
        kind: "intent"
        name: {en: "Pay an invoice", ja: "請求書を支払う"}
        description: {en: "Settle an outstanding invoice.", ja: "未払いの請求を精算する。"}
        context: "billing"
        intent: "pay_invoice"
        x: 30
        y: 130
        properties: {}
    }}
}
```

Allowed kinds: `principal`, `intent`, `command`, `event`, `service`, `aggregate`, `entity`, `api`, `view`, `read_model`, `policy`, `value_object`, `external_system`, and `event_handler`. Each node has a stable map key, context, intent reference (or empty string), coordinates, localized name/description, and string-valued properties.

Relationships live under `model.links`, keyed by stable ID, with `from`, `to`, and localized `label`. Both endpoints must exist. An `event_handler` must have at least one incoming link whose source is an `event`. The link records its subscription; multiple subscriptions and cross-context subscriptions are allowed. Other relationships still use referential checks rather than a comprehensive DDD grammar.

Locale maps require English and permit additional language tags. The UI currently supports English and Japanese and falls back to English for model labels. Schema field names and user-authored technical identifiers are not translated.

## Composition rules

Use a file per bounded context or cohesive subdomain. Give shared elements a single owner and reference their stable IDs elsewhere. Use colon union operators for shared `nodes`, `links`, and `contexts` maps. The equals operator can override prior definitions, so it must not replace a shared map. Avoid copying the same owned element into multiple files.

The application can validate and atomically save coordinated changes across several modules. It preserves unrelated source and checks the assembled model. KCL features such as definitions, references, and constraints survive because SysGraf persists original KCL text, not regenerated JSON. The seed uses explicit KCL schema instances and map union operators.

## Explicit records in large models

For complete new records, prefer the app's schema constructors: `DomainNode {...}`, `DomainLink {...}`, `Scenario {...}`, `ScenarioStep {...}`, `BehaviorCase {...}`, `UISketch {...}` and `SketchElement {...}`. Localized text may use `Text {...}`. See the runnable [explicit-record example](examples/explicit-records.k), which includes a screen sketch, scenario and behavior expectation. Save it as `workspace.k` in an empty project.

Explicit records can reduce type-inference work in large heterogeneous maps. SysGraf gives this guidance to Codex interviews, scoped refinements and whole-file proposals. Existing source remains valid and is not automatically rewritten. This is an authoring recommendation, not a guarantee that generated source follows it or that every large project fits the validation deadline.

Keep intentional partial augmentations as plain configs. For example, `model: Project {nodes: {screen: {description: {ja: "補足説明"}}}}` contributes a field to a record owned elsewhere; wrapping that fragment in `DomainNode` would require fields it does not own. Prefer editing the owning module when possible, and do not copy shared concepts to make an augmentation complete.

Literal, argument-free app constructors retain precise source ownership for focused context selection. Custom constructors, computed values and additional definitions still trigger the conservative full-context fallback. Direct sketch text edits preserve constructor syntax and surrounding authored source.

## Scaling direction

The [technical specification](technical-spec.md#scale-up-design) defines planned context packages, dependency indexing, separate view layout, and focused validation. Do not assume that file modularity alone guarantees large-model performance. This release compiles the complete workspace and renders the selected view as DOM/SVG.

## Event-modeling timelines

Choose **Swimlanes** to group elements by type vertically and follow logical flow steps left to right. Commands are blue, events orange, and read models green; UI cards identify screens. Branches and loop connections remain visible. Use horizontal/vertical scrolling to follow the timeline; switching views preserves the same model and selected element.

`view` represents a UI screen. `read_model` represents a query projection populated from events and used to inform a screen. See the [task-lifecycle example](examples/event-modeling.k): create an empty project, replace its editable `workspace.k` with that source, validate/save, and choose Swimlanes.

The horizontal axis shows dependency order, not elapsed duration. Loop members share a step. Authored scenarios can repeat the same concept at distinct steps; choose a scenario to use its explicit order. Generated interactive wireframes are not implemented yet. See [ADR 0010](adr/0010-event-modeling-projections.md).

### Follow a screen-to-event workflow

For a complete public example, create an empty project and save [task-scenario.k](examples/task-scenario.k) as its `workspace.k`. Choose **Swimlanes**, then the **Add and finish a task** scenario. Read left to right: the screen submits a command, a domain event records the result, the read model updates, and the screen appears again with its new state. These are repeated occurrences of shared concepts, not duplicated domain definitions.

Select a screen occurrence to inspect its full sketch. The card shows a compact preview; the inspector shows every element. Edit existing titles, labels and example values through the inspector, review the source change, then save. A shared sketch affects inheriting occurrences; an occurrence override changes only that point in the story. Sketches illustrate the intended interface and do not execute form actions.

## Tree and Cards

**Tree** groups elements by owning bounded context, then intent. **Shared elements** contains concepts without an intent assignment. Expand or collapse a group with its disclosure label, or use **Expand all** and **Collapse all**. Collapsed groups are remembered per project. Search opens matching groups; selecting an element through automation reveals its ancestors.

**Cards** presents the same filtered elements in a responsive grid. Both views use bilingual cards in the chosen language order. Select a card to inspect its properties and follow relationships. Switching presentations changes neither the KCL nor its revision. The tree is an ownership hierarchy, not an execution sequence; use Swimlanes for dependency order.

## Values, outside systems and event handlers

Use `value_object` for a domain value without an independent identity, `external_system` for a dependency outside the modeled application, and `event_handler` for a subscriber/listener that reacts to domain events. These are design roles: naming a value object does not execute immutability rules, and naming a handler does not establish delivery, ordering, retry or exactly-once guarantees. Typed fields and payload contracts remain separate work.

The [shipping example](examples/shipping-events.k) connects **Shipment requested → Arrange dispatch → Dispatch shipment → Carrier service**, with a Delivery address value object. Create an empty project, replace `workspace.k` with the example, validate and save. Choose all contexts to see the external carrier boundary. The new roles have distinct bilingual labels in Map, Swimlanes, Outline, Tree and Cards. Use the existing relationship editor or source/assistant workflow to change a subscription; removing the handler's last incoming domain event is rejected.

A scoped handler edit retrieves the subscribed event as read-only context without granting permission to edit it. Specification batches for handlers include their subscription links and source events, even when the project is split into smaller generation calls.

![Bilingual value object, external system and event handler cards with a legend of visible types](screenshots/ddd-roles.png)

## Behavior expectations

Add [task-behaviors.k](examples/task-behaviors.k) alongside [task-scenario.k](examples/task-scenario.k) in a new project. Select **Manage my tasks** or a referenced command, then open a case under **Behavior cases** in the inspector. English and Japanese follow the selected single/bilingual language mode. The cases remain viewable offline.

`model.behaviors` maps stable IDs to `BehaviorCase` records. Each case declares its owning `context` and `intent`, `nodes`, optional `scenarios`, `level` (`acceptance`, `unit`, `integration`), `status` (`proposed`, `accepted`), localized `name`/`description`, a nonempty `given` list, one localized `when`, and a nonempty `then` list. Referenced scenarios must share the owning intent; referenced concepts may cross context boundaries. Acceptance means agreement with the expectation, never a passing test result.

Author and refine cases with the source editor, Codex or shared source/edit tools. The inspector currently reads cases; dedicated case-edit forms and typed fixtures remain future work. Specification exports preserve cases as cited source records together with their owning context, intent, concepts and scenarios. Interview ADRs are captured separately in the same export; case-to-ADR identifiers are not yet modeled.

![Bilingual Given/When/Then behavior cases beside their domain concepts](screenshots/behaviors.png)

### Why does a behavior case exist?

Cases can list `decision_ids` from the project's recorded interview answers. Open a case and choose **Open decision** to inspect the exact question, all alternatives and the user's actual choice. The recommendation may differ from the selection. Codex receives stable IDs during interviews; you can also edit references through KCL or the shared model-edit tools. Source-derived cases may leave this list empty.

Links show provenance; review whether the expectation correctly follows the decision. They do not show that tests ran. Keep interview records with the project when backing it up: exporting KCL alone does not preserve this evidence. Specification exports include captured decisions. Offline views retain IDs; reconnect to open the records.

![A synthetic task example showing a selected choice that differs from the recommendation, in English and Japanese](screenshots/decision-evidence.png)

## Add or remove steps in a timeline

Choose a scenario, then **Add scenario step**. Select an existing concept, its logical time position and optional English/Japanese description. A screen can appear before and after an event without duplicating the screen concept. Equal positions represent parallel occurrences; they are not wall-clock timestamps.

Select an occurrence to **Add scenario connection** or remove it. Connections target occurrences in the selected scenario. Review the KCL changes before saving. Removing a step also removes its incident scenario connections; the shared concept and other flows remain. Remaining steps keep their positions, and SysGraf does not invent shortcut connections. You can also remove a single connection.

These controls support touch, keyboard and all four language modes. Empty scenarios can receive a first step. Source drafts, pending proposals and offline mode retain the existing edit guards. Computed or ambiguous declarations require the source editor or an assistant proposal.

![Japanese-first bilingual scenario connection form on a phone-width screen](screenshots/scenario-create-touch.png)

### Moving through a timeline

Use native scrolling or Tab between occurrence cards. When the browser brings a card into view, SysGraf reserves space for the sticky type labels and time header so they do not cover the focused card. Language order and the model's sequence remain unchanged.

![A focused Japanese-first bilingual timeline card beside its sticky lane label on a phone-width screen](screenshots/timeline-focus-touch.png)
