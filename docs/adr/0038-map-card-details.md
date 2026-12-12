# 0038 — Viewport-dependent map card details

Status: accepted. Date: 2026-12-12.

## Context

The 6,000-concept renderer repeatedly exceeded its existing eight-second paint budget. Browser traces identified layout and paint as major costs. Full card interiors create many offscreen DOM descendants even when the user sees only a small part of the map.

## Decision

Keep every concept as a positioned, named, keyboard-operable button and retain every connector. Defer only card interiors outside the viewport margin in large maps. Populate details when panning, zooming or focusing brings a card into view; always retain selected and focused details. Use model geometry rather than reading each card's DOM bounds.

## Alternatives and consequences

Removing offscreen buttons would require a separate accessible navigation model and alter automation discovery. CSS containment experiments did not reliably meet the existing budget. Rendering all interiors remains appropriate for small maps and the other projections.

The approach reduces descendant layout work while preserving concept discovery and source semantics. It still creates all button shells and connectors and scans their geometry during navigation, so it does not promise unlimited scale. Browser find cannot match deferred interior text; application search uses the complete model. Accessible names retain localized text even while interiors are deferred. Automated accessibility checks supplement, rather than replace, manual assistive-technology review.
