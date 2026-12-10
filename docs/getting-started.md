# Your first model in five minutes

Follow [installation](installation.md), then open http://127.0.0.1:3000. The example is a fictional clinical platform; no real patient data is included.

## 1. Follow an intent

Choose **Identity & access**. Follow **Patient → Sign in securely → Authentication API → Authenticate patient**. The remaining elements show the owning service, emitted event, session, and destination screen.

Select a card to read its explanation, inspect its properties, and follow related elements. Select **Appointments** to explore a second bounded context. Click an intent in the sidebar to focus on that journey.

![The identity context](screenshots/workspace.png)

## 2. Find your way around

- Search by name, ID, type, or description. Press `/` to focus search on desktop.
- Drag empty canvas space to pan; use a trackpad to pan, or Ctrl/Cmd + scroll to zoom.
- Use the zoom buttons or **Fit to view** to recover the whole diagram.
- Focus the canvas and use arrow keys to pan, `+` / `−` to zoom, `0` to fit.
- Use Tab and Enter to select cards. **Outline** presents the same model in a readable table.
- Choose **日本語** to switch the interface and example model labels to Japanese.

## 3. Make a small source change

Open **CUE source** and choose `identity.cue`. Change an English description. Select **Validate & preview**. Invalid CUE produces a diagnostic and leaves the saved model unchanged.

Select **Save module** to keep a valid change. The server writes the file to `models/` and records the previous workspace under `.sysgraf/history/`. **Revision history** loads a previous module into the editor as a draft, so you can inspect and save it to restore that module.

Browser drafts are retained locally across reloads. They are not backups across devices or browsers. Export a module or back up the workspace folder for portability.

## 4. Propose an architecture change

If Codex CLI is installed and authenticated, open **Ask Codex**:

> Add passkeys to the sign-in flow, including credential storage and verification.

The assistant receives the current CUE files, including the selected module's draft. It proposes a replacement for that module, preserving the other files. SysGraf validates the result and highlights added and changed nodes, with counts for removed nodes and link changes. Review the proposed CUE if needed, then **Apply proposal** or **Discard**.

![The local Codex architecture assistant](screenshots/assistant.png)

The CLI uses its authenticated provider; prompts and model context may leave your computer. No Codex account is needed for ordinary source editing.

## 5. Create your own module

Select **New module**, use a filename such as `billing.cue`, and add context, nodes, and relationships using the [modeling guide](modeling.md). Save to create the file. Stable IDs connect elements across files.

For this release, authoring is through CUE and Codex. Drag-to-create elements, direct property editing, auto-layout persistence, and full schema/code generation are not implemented yet.
