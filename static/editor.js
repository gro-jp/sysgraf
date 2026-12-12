import {draftChanges,clearSavedDrafts} from './changes.js';
import { translate } from "./i18n.js";
let ctx,
  initialized = false;
const $ = (s) => document.querySelector(s);
function editorChanged() {
  ctx.saveDraft(ctx.state.file, $("#kcl-editor").value);
  localize();
}
export function localize() {
  if (!ctx) return;
  translate($("#source-dialog"));
  const {state}=ctx;
  const deleted=Boolean(state.drafts[state.file]?.deleted);
  const protectedFile=['schema.k','sysgraf_contract.k'].includes(state.file);
  $('#delete-module').hidden=protectedFile||deleted;
  $('#restore-module').hidden=!deleted;
  $('#delete-module').textContent=ctx.t(Object.hasOwn(state.snapshot.files,state.file)?'delete_module':'discard_new_module');
  $('#kcl-editor').readOnly=protectedFile||deleted;
  $('#save-source').disabled=protectedFile||deleted||state.offline;
  $('#validate-source').disabled=protectedFile||deleted||state.offline;
  const pending=$('#pending-changes');pending.replaceChildren();
  for(const [file,draft] of Object.entries(state.drafts)){
    const item=document.createElement('li');
    item.textContent=`${file} · ${ctx.t(draft.deleted?'change_deleted':Object.hasOwn(state.snapshot.files,file)?'change_modified':'change_added')}`;
    pending.append(item);
  }
  $('#batch-actions').hidden=!pending.children.length;
  $('#save-changes').disabled=state.offline;
  $('#validate-changes').disabled=state.offline;
  $("#draft-state").textContent = ctx.t(
    ctx.state.file === "schema.k"
      ? "readonly"
      : ctx.state.drafts[ctx.state.file]
        ? "draft"
        : "clean",
  );
}
function loadFile() {
  const { state } = ctx;
  $("#kcl-editor").value = ctx.draft();
  $("#kcl-editor").readOnly = state.file === "schema.k";
  $("#save-source").disabled = state.file === "schema.k" || state.offline;
  $("#validate-source").disabled = state.file === "schema.k" || state.offline;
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
    $("#kcl-editor").addEventListener("input", editorChanged);
    $("#source-file").addEventListener("change", (e) => {
      ctx.state.file = e.target.value;
      loadFile();
    });
    $("#validate-source").addEventListener("click", () => perform(false));
    $("#save-source").addEventListener("click", () => perform(true));
    $("#history").addEventListener("click", showHistory);
    $('#validate-changes').addEventListener('click',()=>runBatch(false).catch(showError));
    $('#save-changes').addEventListener('click',()=>runBatch(true).catch(showError));
    $('#delete-module').addEventListener('click',()=>markDeletion(true));
    $('#restore-module').addEventListener('click',()=>markDeletion(false));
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
  $("#kcl-editor").focus();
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
        ctx.storageSet("sysgraf.drafts", ctx.state.drafts);
      } catch {}
      await ctx.setSnapshot(data);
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
function showError(error){$('#validation-result').textContent=error.message;}
export function markDeletion(deleted,file=ctx.state.file) {
  const {state}=ctx;
  if(['schema.k','sysgraf_contract.k'].includes(file)||!Object.hasOwn({...state.snapshot.files,...state.drafts},file))throw new Error(ctx.t('filename'));
  if(deleted&&!Object.hasOwn(state.snapshot.files,file)){
    delete state.drafts[file];
    if(state.file===file)state.file=Object.keys(state.snapshot.files).find(name=>name!=='schema.k')||'workspace.k';
  }else{
    const previous=state.drafts[file]||{source:state.snapshot.files[file],revision:state.snapshot.revision};
    state.drafts[file]={...previous,deleted};
    if(!deleted&&previous.source===state.snapshot.files[file])delete state.drafts[file];
  }
  ctx.storageSet('sysgraf.drafts',state.drafts);open(ctx);
}
export async function runBatch(save) {
  let edit;
  try{edit=draftChanges(ctx.state.drafts,ctx.state.snapshot.revision);}
  catch(error){throw new Error(ctx.t(error.message));}
  const sent=structuredClone(ctx.state.drafts);
  $('#validation-result').textContent=ctx.t('working');
  try{
    const result=await ctx.api(save?'/api/changes/save':'/api/changes/preview',edit);
    if(save){
      clearSavedDrafts(ctx.state.drafts,sent);
      ctx.storageSet('sysgraf.drafts',ctx.state.drafts);
      await ctx.setSnapshot(result);open(ctx);
      $('#validation-result').textContent=ctx.t('changes_saved');
      ctx.toast(ctx.t('changes_saved'));
    }else{
      ctx.preview(result.model,{id:null});
      $('#validation-result').textContent=ctx.t('valid')+' '+ctx.t('source_preview_note');
    }
    return result;
  }catch(error){showError(error);throw error;}
}
export function newModule({ state, t, toast, saveDraft, openSource }) {
  const dialog = $("#small-dialog");
  $("#small-title").textContent = t("new_module");
  $("#small-label").textContent = t("module_name");
  $("#small-label").hidden = false;
  $("#small-input").hidden = false;
  $("#small-input").value = "";
  $("#small-input").required = true;
  $("#small-input").pattern = "[a-zA-Z0-9][a-zA-Z0-9_-]*\\.k";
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
    saveDraft(file, "model: Project {}\n");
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
