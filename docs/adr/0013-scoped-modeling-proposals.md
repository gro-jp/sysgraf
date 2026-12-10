# ADR 0013: Explicit modeling scopes with source and semantic boundaries

Status: accepted. Date: 2026-12-10.

## Problem

Sending an entire project for every refinement becomes expensive and eventually exceeds the prompt limit. Selecting a file by text matching is unreliable: comments, descriptions, shared definitions and several use cases in one module make filenames an insufficient editing boundary.

## Decision

Represent the requested focus explicitly as a project, bounded context, intent, node or module. Parse KCL syntax in the isolated model worker to index literal declarations. Preserve the authored source; never reconstruct it from the compiled graph.

Build a manifest of editable modules, read-only context and omitted modules. Include neighboring concepts at the selected graph boundary and the project metadata/contract needed to interpret them. This is a boundary-neighborhood selection, not a claim to have analyzed every downstream behavioral consequence.

When dynamic KCL prevents reliable static selection, include the full source context and report that fallback. Do not silently widen editing permissions. If the selected concept's owner cannot be resolved, require an explicit broader scope. Do not silently truncate a required context bundle to fit a prompt limit.

Enforce both source permissions and semantic focus on a proposal. A shared source file can contain unrelated use cases, so writable-file checks alone cannot protect them. Validate the entire candidate model, then reject changes to unrelated concepts, links, boundaries or project metadata. Accepted multi-module changes use the atomic publication boundary from ADR 0012.

## Alternatives and consequences

Whole-project prompts are simple but do not provide useful scale or an explicit change boundary. Regex-based ownership is cheap but confuses data with declarations. Complete static analysis of arbitrary KCL would permit more precise selection, but must be proven before replacing the conservative fallback.

Some valid cross-context requests need a broader scope. Dynamic ownership can still require a whole-project context and exceed the current prompt budget. Future retrieval and richer KCL dependency analysis must preserve the same manifest and semantic checks. The source index is evidence about literal declarations, not a replacement for full model validation or a complete KCL dependency graph.
