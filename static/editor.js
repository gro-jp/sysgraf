import { translate } from "./i18n.js";
let ctx,
  initialized = false;
const $ = (s) => document.querySelector(s);
function editorChanged() {
  ctx.saveDraft(ctx.state.file, $("#cue-editor").value);
  localize();
}
export function localize() {
  if (!ctx) return;
  translate($("#source-dialog"));
  $("#draft-state").textContent = ctx.t(
    ctx.state.file === "schema.cue"
      ? "readonly"
      : ctx.state.drafts[ctx.state.file]
        ? "draft"
        : "clean",
  );
}
function loadFile() {
  const { state } = ctx;
  $("#cue-editor").value = ctx.draft();
  $("#cue-editor").readOnly = state.file === "schema.cue";
  $("#save-source").disabled = state.file === "schema.cue" || state.offline;
  $("#validate-source").disabled = state.file === "schema.cue" || state.offline;
  $("#source-file").value = state.file;
  $("#validation-result").textContent = "";
  localize();
}
export function open(context) {
  ctx = context;
  if (!initialized) {
    initialized = true;
    $("#close-source").addEventListener("click", () =>
      $("#source-dialog").close(),
    );
    $("#cue-editor").addEventListener("input", editorChanged);
    $("#source-file").addEventListener("change", (e) => {
      ctx.state.file = e.target.value;
      loadFile();
    });
    $("#validate-source").addEventListener("click", () => perform(false));
    $("#save-source").addEventListener("click", () => perform(true));
    $("#history").addEventListener("click", showHistory);
  }
  const select = $("#source-file");
  select.replaceChildren();
  for (const file of Object.keys({
    ...ctx.state.snapshot.files,
    ...ctx.state.drafts,
  }).sort()) {
    const option = document.createElement("option");
    option.value = file;
    option.textContent = file;
    select.append(option);
  }
  loadFile();
  if (!$("#source-dialog").open) $("#source-dialog").showModal();
  $("#cue-editor").focus();
}
async function perform(save) {
  const buttons = [$("#validate-source"), $("#save-source")];
  buttons.forEach((b) => (b.disabled = true));
  $("#validation-result").textContent = ctx.t("working");
  try {
    const data = await ctx.api(save ? "/api/save" : "/api/preview", ctx.edit());
    if (save) {
      delete ctx.state.drafts[ctx.state.file];
      try {
        localStorage.setItem(
          "sysgraf.drafts",
          JSON.stringify(ctx.state.drafts),
        );
      } catch {}
      ctx.setSnapshot(data);
      $("#validation-result").textContent = ctx.t("saved");
      ctx.toast(ctx.t("saved"));
    } else {
      ctx.preview(data.model, { id: null });
      $("#validation-result").textContent =
        ctx.t("valid") + " " + ctx.t("source_preview_note");
    }
    localize();
  } catch (error) {
    $("#validation-result").textContent = error.message;
  } finally {
    buttons.forEach((b) => (b.disabled = false));
  }
}
export function newModule({ state, t, toast, saveDraft, openSource }) {
  const dialog = $("#small-dialog");
  $("#small-title").textContent = t("new_module");
  $("#small-label").textContent = t("module_name");
  $("#small-label").hidden = false;
  $("#small-input").hidden = false;
  $("#small-input").value = "";
  $("#small-input").required = true;
  $("#small-input").pattern = "[a-zA-Z0-9][a-zA-Z0-9_-]*\\.cue";
  $("#small-content").replaceChildren();
  $("#small-submit").hidden = false;
  $("#small-submit").textContent = t("create");
  $("#small-cancel").textContent = t("cancel");
  $("#small-cancel").onclick = () => dialog.close();
  $("#small-form").onsubmit = (e) => {
    e.preventDefault();
    const file = $("#small-input").value;
    if (state.snapshot.files[file] || state.drafts[file])
      return toast(t("module_exists"));
    saveDraft(file, "package architecture\n\nmodel: {}\n");
    dialog.close();
    toast(t("module_created"));
    openSource(file);
  };
  dialog.showModal();
  $("#small-input").focus();
}
export async function showHistory() {
  const dialog = $("#small-dialog");
  $("#small-title").textContent = ctx.t("history");
  $("#small-label").hidden = true;
  $("#small-input").hidden = true;
  $("#small-input").required = false;
  $("#small-submit").hidden = true;
  $("#small-cancel").textContent = ctx.t("cancel");
  $("#small-cancel").onclick = () => dialog.close();
  $("#small-content").replaceChildren();
  dialog.showModal();
  try {
    const result = await ctx.api("/api/history");
    if (!result.revisions.length)
      $("#small-content").textContent = ctx.t("history_empty");
    for (const revision of result.revisions) {
      const b = ctx.element(
        "button",
        "",
        `${ctx.t("restore_draft")} · ${revision.slice(0, 12)}`,
      );
      b.type = "button";
      b.addEventListener("click", async () => {
        try {
          const files = await ctx.api(`/api/history/${revision}`);
          if (!(ctx.state.file in files))
            return ctx.toast(ctx.t("no_file_history"));
          ctx.saveDraft(ctx.state.file, files[ctx.state.file]);
          loadFile();
          dialog.close();
          ctx.toast(ctx.t("history_loaded"));
        } catch (e) {
          ctx.toast(e.message);
        }
      });
      $("#small-content").append(b);
    }
  } catch (e) {
    $("#small-content").textContent = e.message;
  }
}
