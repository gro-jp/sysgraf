# ADR 0014: Authored scenario occurrences reference shared concepts

Status: accepted. Date: 2026-12-10.

## Problem

A dependency graph does not identify a particular execution of a workflow. A UI screen can appear before and after a command, and a retry can revisit the same command. Duplicating domain nodes to draw these positions breaks shared ownership; condensing graph cycles alone hides their temporal occurrences.

## Decision

Add project-owned `scenarios` to the app-owned KCL contract. Each scenario belongs to an existing intent and contains stable step IDs referencing existing domain node IDs. A positive integer `order` defines logical sequence; equal values mean parallel positions. Explicit transitions reference step IDs. Return edges are valid. A step may carry bilingual contextual description while reusing the concept's name, type and data.

Keep the dependency timeline from ADR 0010 as a separate selectable projection. Authored scenarios use type lanes and ordered columns, compressing gaps between step numbers without changing the authored values. Cards retain their shared concept identity; selecting either occurrence inspects that concept in every view. Scenario selection is a project-scoped view preference, not a model write.

Validate intent, concept, occurrence and transition references before every save or proposal acceptance. Scoped proposals own scenarios by intent/context or their explicit source module. Referencing a shared concept supplies read-only context and does not grant permission to mutate that concept. Preserve authored KCL instead of reconstructing source from diagram coordinates.

## Alternatives and consequences

Cloning a node for each appearance creates false domain identities. Deriving every workflow from dependency ranks cannot distinguish repeated occurrences. Keeping scenario data only in browser layout would make it unavailable to exports, tests and other clients.

The additive scenario map defaults to empty, so existing KCL compiles without source migration. The app-owned displayed contract changes with the application version. Map, Outline, Tree and Cards continue to show domain concepts; Swimlanes can show occurrences. Logical order is not elapsed time or a scheduling guarantee. Visual sequence editing and generated interactive wireframes remain separate work.

## Projection clarification — 2026-12-11

Selecting a scenario focuses its use case. Map, Outline, Tree, Cards and the dependency timeline must include the unique concepts that use case references through its scenarios, even when a concept has a different original intent. Apply explicit context/search filters afterward and retain original ownership in Tree. Do not copy concepts or rewrite their intent to make them visible.
