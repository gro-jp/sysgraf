# ADR 0007: One operation catalog for CLI, MCP, and WebMCP

Status: accepted for the first local release.

## Context

Architects need to automate every available product capability from a terminal or an agent, including controlling the open diagram. Independent implementations would drift in validation, concurrency, and coverage.

## Decision

Use a shared server-owned catalog of named tools and JSON input schemas. The `sgf` CLI and stdio MCP server call the same loopback HTTP dispatcher. Domain commands reuse the app's validation and persistence functions. Browser commands use an acknowledged local bridge to an explicitly identified tab. An absent browser is an error, not a successful no-op. Multiple tabs require a client ID.

Register this catalog with native WebMCP when the browser provides it. Keep the local bridge and an explicit JavaScript facade available when native WebMCP is unavailable. Browser control uses a finite set of product actions; it does not evaluate arbitrary scripts. Use the maintained Rust MCP SDK for protocol compatibility.

## Consequences

Model operations work without an open browser but require the local server. View state and browser drafts remain tab-specific. Native WebMCP availability depends on the browser. A local process with access to the loopback API has the same editing authority as the local UI. The app remains a local, single-user tool.
