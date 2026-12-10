# 0010 — Event-modeling swimlanes

Status: accepted. Date: 2026-12-10.

## Context

The owner requested a view inspired by Adam Dymitruk's event-modeling workflows: element types on the vertical axis and time on the horizontal axis. Existing authored graph coordinates must remain useful in the node view.

## Decision

Add a Swimlanes projection of the same filtered model and revision. Rows group actors, UI, commands, events, read models and other DDD element types. Horizontal steps follow directed information-flow dependencies; they represent logical sequence, not measured elapsed time. UI screens retain the existing `view` kind; `read_model` explicitly describes a query projection.

Compute strongly connected components with iterative graph traversal, then rank their acyclic dependency graph. A loop's members share a step and keep return links. Separate vertical slots prevent same-row collisions. Disconnected elements remain visible. Preserve authored coordinates, domain context, selection and use-case filters; persist view preference per project.

Use native horizontal/vertical scrolling with sticky type and step labels for touch and keyboard use. Reuse the same bilingual card and relationship rendering as the map. Expose the view through the common browser/CLI/MCP/WebMCP catalog and cache its modules for offline viewing.

## Consequences

This projection exposes existing information flow without inventing timestamps. It does not yet model repeated occurrences of one command/view as separate scenario steps; explicit scenario occurrences and manual sequence edits remain future work. UI cards identify screens rather than claiming generated interactive wireframes.

The displayed read-only KCL contract comes from the application version, matching what the compiler enforces. Stored project schema copies are not rewritten during reads. New model kinds therefore remain discoverable after an application upgrade.

## Reference

[Event Modeling: What is it?](https://eventmodeling.org/posts/what-is-event-modeling/) describes UI, commands, events and read models in an information-flow timeline.

Authored repeated occurrences are now covered by [ADR 0014](0014-authored-scenario-occurrences.md); this dependency projection remains available alongside them.
