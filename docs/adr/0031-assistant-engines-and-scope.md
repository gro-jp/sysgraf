# 0031 — Explicit assistant engines and conversation scope

Status: accepted.

## Context

The owner wants Codex CLI, AGY CLI and Claude Code CLI selectable in application preferences, with a session-specific override in the Architecture Assistant. A conversation about the displayed authentication flow must clearly differ from a project-wide discussion. Navigation must not silently change an existing discussion's meaning.

## Decision

Use a closed catalog of engine IDs (`codex`, `agy`, `claude`) with app-owned invocation and response adapters. Resolve configured executables without shell interpolation. Persist the preferred engine at application scope; initially use Codex. A session selection overrides that preference without changing it. Capture the effective engine for each operation before starting its subprocesses, including retries and multi-batch work. Keep historical provider attribution; unavailable engines and failed calls surface errors rather than silently falling back.

SysGraf owns durable conversation history and scoped KCL context. Provider sessions are transport details, not the authority for model state. All adapters feed the same response, KCL, scope, revision and proposal validation. Do not allow generated content to register providers or change executable paths.

New contextual discussions derive their focus from the open scenario/use case, selected element or bounded context, falling back to the whole project when no narrower focus exists. Project-wide and contextual conversations have distinct headings, scope labels and visual treatments, with text and accessible announcements in addition to color. Show the actual included/omitted context. If source analysis requires a whole-project fallback, expose it before sending.

An existing conversation retains its recorded focus when the canvas changes. Show a mismatch notice with an explicit way to start a discussion about the current view. Scope changes must be visible before the next request; never widen editing permission merely because a new card was selected. Session engine changes apply to future requests and preserve earlier turn attribution.

## Consequences

Installed CLI behavior differs: Codex writes its structured result to a file, Claude wraps it in a result envelope, and AGY has its own envelope/stream protocol. Adapter tests and real installed-CLI checks must establish routing and failure handling. Installation does not prove authentication or available quota.

Preferences, engine discovery and session controls must also be exposed through CLI, MCP and WebMCP. English/Japanese labels, four content-language modes, keyboard/touch controls, reduced motion and reload persistence are part of acceptance. Hosted provider bridges and external executable/plugin registration remain separate work.
