# 0022 — Explicit DDD values, outside systems and event handlers

Status: accepted. Date: 2026-12-11.

## Context

The requested model distinguishes domain values, external systems and event handlers/listeners. Representing every one as an ordinary entity or service hides their roles and leaves subscriptions implicit.

## Decision

Add `value_object`, `external_system` and `event_handler` kinds. Use an existing event-to-handler model link as the subscription. Require at least one incoming domain event for each handler; allow multiple and cross-context subscriptions. Other dependencies and outputs remain ordinary model links. Preserve shared identity, context ownership, scenario occurrences and the existing revision/validation boundary.

Give each role localized labels and a distinct presentation across the existing views. Include subscription evidence when generating bounded handler specifications. Reuse the same graph relationships for scoped source retrieval and every automation interface.

## Alternatives and consequences

Keeping only string properties hides the relationship from validation and dependency selection. A separate `handles` array would duplicate graph connections and create synchronization work. Requiring an incoming event makes an incomplete handler proposal invalid until its subscription is modeled. Existing service nodes remain valid and are not rewritten automatically.

These roles do not imply runtime execution, immutability, event delivery guarantees or complete typed payload validation. Those require further contracts and implementation evidence. Value-object fields and API/event payload formats remain separate decisions.
