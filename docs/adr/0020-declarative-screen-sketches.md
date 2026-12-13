# ADR 0020: Declarative sketches belong to screens and their occurrences

Status: accepted. Date: 2026-12-11.

## Problem

A screen name and description do not show the information a person sees before sending a command or after a read model changes. Copying domain nodes for these states loses the shared identity of the screen. Embedding arbitrary HTML or executing generated components would turn model review into application execution.

## Decision

Attach an optional declarative sketch to a UI view concept, with an optional complete override on a scenario occurrence referencing that view. A sketch contains a bilingual title and an ordered list of uniquely identified text, field and action illustrations. These are model values rendered with text nodes; they cannot contain executable behavior. Empty override elements intentionally represent an empty screen rather than inheriting controls.

Swimlanes show compact previews and the inspector shows complete authored content. The same source contract is used by local Codex, source edits, CLI, MCP, exports and browser rendering. Existing models do not receive sketches or source rewrites automatically.

## Alternatives and consequences

Image-only sketches hide structured text from localization and specification generation. Live HTML/components add execution and accessibility risks to model review. A separate mutable layout store would split authored evidence across formats.

This contract describes illustrative presentation, not validation rules, typed payload contracts, actual UI behavior or generated application code. It does not decide the pending data-contract format. The first version supports up to 32 elements; tables, navigation containers and richer layout primitives remain future work. The initial implementation authored new sketches through KCL or assistant proposals. The direct editor now creates sketches and occurrence overrides and changes element structure under the same source-review and validation contract. Structural edits replace only the selected sketch value; the direct editor also removes the optional sketch under source review. Removing an occurrence override restores inheritance, while removing a shared sketch preserves independent overrides. A pending removal can be undone without discarding other unsaved form changes.
