# Automate SysGraf

The app, `sgf` CLI, SysGraf MCP server, and WebMCP share one tool catalog. Model operations use the same CUE validation, revision checks, and backups as the UI. Browser operations control an actual open tab and wait for its acknowledgement.

## Terminal

Release archives include `sgf` alongside `sysgraf`. From the extracted folder:

```sh
./sgf serve
```

In another terminal:

```sh
./sgf tools
./sgf workspace_get
./sgf browser_list
./sgf browser_locale --json '{"value":"en-ja"}'
./sgf browser_context --json '{"value":"identity"}'
./sgf browser_source_open --json '{"value":"identity.cue"}'
```

Put `sgf` on your PATH if you prefer running it without `./`. For a source checkout, use `cargo run --bin sgf -- tools`. `sgf serve` uses the current directory as the workspace unless `SYSGRAF_ROOT` is set. A copied CLI alone is a client, not a complete application bundle.

Every tool accepts `--json`, `--file path.json`, or `--stdin`. `sgf call TOOL` is an equivalent spelling. Output is JSON; failures are JSON on stderr and exit status 1. Help is `sgf help`. `--url http://127.0.0.1:3000` or `SYSGRAF_URL` selects a local server. External URLs, proxies and redirects are not supported.

Read `workspace_get` to obtain current source and revision. Send `{file, source, revision}` to `model_preview`, then `model_save` when ready. `model_save` also creates new modules; it preserves other source files. Do not generate authored CUE by round-tripping exported JSON: that loses comments, constraints and references.

## MCP clients

Run the local app, then configure your MCP client with an absolute binary path:

```json
{
  "mcpServers": {
    "sysgraf": {
      "command": "/absolute/path/to/sgf",
      "args": ["--url", "http://127.0.0.1:3000", "mcp"]
    }
  }
}
```

Client configuration formats differ; the process command is always `sgf mcp`. It speaks MCP over stdio; stdout contains protocol messages only. The Rust SDK handles current MCP and legacy initialization. Opening an MCP connection does not start the app or apply a proposal.

## Feature reference

`sgf tools` and GET `/api/tools` are the authoritative, machine-readable schemas. Call HTTP tools with POST `/api/tools/call` and `{name, arguments}`. Every named operation below is exposed to CLI, MCP and WebMCP.

| Capability | Tools | Arguments |
|---|---|---|
| Read/export all CUE and graph | `workspace_get`, `model_export` | None |
| Validate/save/create module | `model_preview`, `model_save` | `file`, `source`, `revision` |
| Generate proposal | `proposal_create` | Edit fields plus `prompt`, `locale` (`en` or `ja`) |
| Poll/apply/discard proposal | `proposal_get`, `proposal_apply`, `proposal_discard` | `id` |
| Read backups | `history_list`, `history_get` | None / `revision` |
| Find open tabs | `browser_list` | None |
| Inspect/reload view | `browser_state`, `browser_refresh` | Optional `client` |
| Language order | `browser_locale` | `value`: `en`, `ja`, `en-ja`, `ja-en` |
| Focus/filter | `browser_context`, `browser_intent`, `browser_search` | `value`: context ID (`all` supported), intent ID (empty clears), search text |
| Inspect element | `browser_select`, `browser_details_close` | Node ID in `value` / none |
| Map/outline, labels | `browser_view`, `browser_labels` | `value`: `graph`/`list`, or `true`/`false` as strings |
| Navigate canvas | `browser_fit`, `browser_zoom`, `browser_pan` | None / `value`: `in`/`out` / numeric `x`, `y` screen deltas |
| Source panel | `browser_source_open`, `browser_source_close` | Filename in `value` / none |
| Browser drafts | `browser_draft_get`, `browser_draft_set`, `browser_draft_discard` | `file`; setter also `source` |
| Validate/save draft | `browser_draft_validate`, `browser_draft_save` | `file` (defaults to selected file) |
| New unsaved module | `browser_module_create` | New `file`, optional `source` |
| Restore backup as draft | `browser_history_restore`, `browser_history_open` | `file`, `revision` / optional `file` |
| Assistant panel/input | `browser_chat_open`, `browser_chat_close`, `browser_chat_prompt` | None / none / prompt text in `value` (does not submit) |
| Preview/discard visible proposal | `browser_proposal_preview`, `browser_proposal_discard` | Job `id` / none |
| Export current draft/view | `browser_export` | Optional `file`; returns source and visible model without triggering a download |

`browser_control` is a convenience dispatcher with `action` equal to the suffix of any browser action above. All browser tools accept optional `client`. Specify it when multiple tabs are connected. Drafts and view state belong to that tab. `browser_refresh` deliberately reloads the saved model and clears its proposal preview; drafts remain. Discarding a preview does not delete its server job. `proposal_discard` changes the server job; use the browser action too when clearing a visible preview.

There is no arbitrary JavaScript execution, shell execution, background write replay, or automatic proposal acceptance. Local automation has the same editing authority as the local UI. Server-side model operations need no open tab; browser operations do. A timeout means the result is unknown: inspect state before retrying a write.

## WebMCP and browser access

When supported, SysGraf registers its tools with `document.modelContext`, with a compatibility fallback to `navigator.modelContext`. Native registration uses an AbortSignal for cleanup. Tool execution receives cancellation signals. Native availability depends on the browser and its feature settings; the app does not claim every browser supports WebMCP.

The local bridge works without native WebMCP. Browser-side integrations can also use the structured facade:

```js
window.sysgraf.tools
await window.sysgraf.call('browser_locale', {value: 'ja-en'})
await window.sysgraf.call('workspace_get')
window.sysgraf.client
window.sysgraf.native // true only after native registration succeeds
```

Each automation action shows a localized notification. Actions operate through the same product state and rendering functions as human interactions. HTTP origin/host checks also cover registration, polling and acknowledgements. Tabs expire after missed heartbeats; the bridge limits connected tabs and pending commands. Offline shell viewing remains available, but automation requires the running local server.
