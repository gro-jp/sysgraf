# Project intent

SysGraf helps people explain and evolve a distributed software system by starting with **who wants to achieve what**.

Architecture is often scattered across API documents, event diagrams, database schemas, and whiteboards. SysGraf aims to connect those perspectives through one portable, validated model. The diagram is a view of that model, not the source of truth.

The core interaction should feel obvious: choose an intent, follow its consequences, inspect a detail, propose a change, and see what changes. Human and machine participants are both principals. Bounded contexts provide ownership and focus. Commands, events, services, APIs, aggregates, entities, policies, and screens describe the implementation consequences.

We prioritize understandable models, delightful interactions, accessibility, complete localization of supported interface languages, and ownership of user data. KCL source remains inspectable and editable outside the app. AI changes are proposals, validated and reviewable before adoption.

The local edition integrates with locally installed Codex, AGY or Claude Code CLIs. A future hosted experience at https://sysgraf.com should make exploration and quick specification generation approachable without pretending a website can directly execute a visitor's local CLI.

See the [PRD](docs/prd.md) for acceptance criteria, [technical specification](docs/technical-spec.md) for implementation contracts, and [ADRs](docs/adr/README.md) for decisions. Those documents own their respective details.
