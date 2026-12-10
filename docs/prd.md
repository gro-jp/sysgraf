# Product requirements

Status: first local preview. Product purpose lives in [`intent.md`](../intent.md). This document owns user needs and acceptance criteria, not implementation choices.

## Users and problems

Software architects and developers need to explain intent, events, APIs, and data without reconciling disconnected diagrams. Collaborators need approachable navigation and plain descriptions. Contributors need transparent, testable source and releases.

## First-release scope

| ID | Requirement | Acceptance criterion |
|---|---|---|
| P01 | One inspectable model | CUE files reproduce the graph, labels, properties, and links. |
| P02 | Focus without losing context | Users can select a context or intent and search its elements. |
| P03 | Understand relationships | Every visible element can be inspected and its connections followed; an outline supplies a non-spatial presentation. |
| P04 | Edit safely | Invalid source never replaces the saved model; accepted edits have backups and reject stale revisions. |
| P05 | AI-assisted change | A request plus current CUE produces a validated proposal, inspectable before explicit acceptance. Failures remain visible and do not mutate the model. |
| P06 | Accessible interaction | Core flows work with a keyboard, visible focus, semantic labels, reduced motion, and automated WCAG A/AA checks. Manual assistive-technology review remains necessary. |
| P07 | Localized interface | English and Japanese cover UI labels, error summaries, accessible names, and notifications. Model content uses locale maps with English fallback. Raw external tool diagnostics retain their original language. |
| P08 | Useful offline behavior | The previously loaded model and drafts remain viewable; server-dependent operations clearly require reconnection. |
| P09 | Easy trial | Downloadable local archives, startup script, example model, installation instructions, and screenshots. |
| P11 | Bilingual meetings | Each graph card shows English and Japanese side by side in either order; language choice persists and missing translations are explicit. |
| P12 | Complete automation access | CLI, MCP and WebMCP expose every current product capability; browser actions acknowledge real execution and unavailable tabs fail clearly. |
| P10 | Trustworthy evolution | Test-first changes, passing CI before merge, practical changelog, short-lived PR branches, and sequential releases. |

## Deliberate first-release limits

The source editor and AI proposal flow are the authoring interfaces. Visual element creation, edge drawing, persisted drag layout, multi-user collaboration, a hosted AI bridge, Windows packages, and code generation are out of scope for the first preview. Typed API/data schemas and full DDD relationship grammar are future work; first-release properties are string maps.

Very large-scale performance is a goal, not a completed acceptance claim. The current implementation compiles the entire workspace, supports same-package CUE files, and places a 2 MB limit on chat context. The scale-up design is in the technical specification.

## Future outcomes

Define benchmark targets with representative model sizes before claiming large-scale support. Evolve toward versioned context packages, dependency-aware validation, indexed neighborhoods, separate saved views/layout, contract projections, and browser-based quick specification generation at sysgraf.com.

## Verification ownership

The [test matrix](testing.md) maps criteria to test suites. Tests must fail before a regression fix or new implementation is added. Green CI is a merge prerequisite, not a proof that every possible regression is impossible.
