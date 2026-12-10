# ADR 0005: Accessible and localized interaction contracts

Status: accepted. Date: 2026-12-10.

## Decision

Provide a semantic outline alongside the spatial graph; make graph elements keyboard-operable buttons. Require visible focus, reduced-motion handling, localized accessible labels, and complete English/Japanese interface dictionaries. Keep model content in locale maps with an explicit English fallback.

## Rationale and consequences

A purely visual canvas excludes users and makes automated interaction brittle. Semantic DOM/SVG is practical for the first scale, though virtualization will require maintaining equivalent accessibility. Automated axe checks catch specific classes of defects; manual screen-reader, zoom, keyboard, and translation review are still needed. Raw compiler diagnostics are preserved rather than inaccurately machine-translated.
