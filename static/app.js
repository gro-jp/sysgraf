import {browserSnapshotCache} from './snapshot-cache.js';
import {clearProposalDrafts} from './changes.js';
import {
  t,
  label,
  locale,
  setLocale,
  translate,
  primaryLocale,
} from "./i18n.js";
const $ = (s) => document.querySelector(s);
export const projectId = decodeURIComponent(location.pathname.match(/^\/projects\/([^/]+)$/)?.[1] || "demo");
export const apiPath = path => path.startsWith('/api/') ? `/api/projects/${encodeURIComponent(projectId)}/${path.slice(5)}` : path;
const storageKey = key => `sysgraf.project.${projectId}.${key.replace(/^sysgraf\./, '')}`;
const snapshotCache=browserSnapshotCache(projectId,()=>storageGet('sysgraf.snapshot'),()=>{localStorage.removeItem(storageKey('sysgraf.snapshot'));if(projectId==='demo')localStorage.removeItem('sysgraf.snapshot');});
export const state = {
  snapshot: null,
  model: null,
  context: "identity",
  intent: "",
  search: "",
  selected: null,
  file: "identity.k",
  proposal: null,
  drafts: {},
  offline: false,
  view: "graph",
  scenario: "",
};
export function storageGet(key, fallback = null) {
  try {
    return JSON.parse(localStorage.getItem(storageKey(key)) ?? (projectId === "demo" ? localStorage.getItem(key) : null)) ?? fallback;
  } catch {
    return fallback;
  }
}
export function storageSet(key, value) {
  try {
    localStorage.setItem(storageKey(key), JSON.stringify(value));
    return true;
  } catch {
    return false;
  }
}
const VIEWS = ["graph", "list", "swimlane", "tree", "cards"];
let graph,
  collections,
  swimlanes,
  scenarioControls,
  graphModule,
  projectionModule,

  behaviorModule,
  editor,
  modelEditor,
  interviews,
  decisions,
  specifications,
  generations,
  toastTimer,
  running = false;
let operations, operationPanel;
export function toast(message) {
  $("#toast").textContent = message;
  $("#toast").hidden = false;
  clearTimeout(toastTimer);
  toastTimer = setTimeout(() => ($("#toast").hidden = true), 6500);
}
export async function api(path, body) {
  const {operationFor}=await import('./operation-routes.js');
  const operation=operationFor(path,body);
  if(operation){
    operations ??= import('./operations.js').then(module=>operationPanel=module.create({
      call:(name,args)=>rawApi('/api/tools/call',{name,arguments:args}),t,toast,
    }));
    return (await operations).run(operation);
  }
  return rawApi(path,body);
}
async function rawApi(path, body) {
  let response;
  try {
    response = await fetch(apiPath(path), {
      method: body ? "POST" : "GET",
      headers: body ? { "Content-Type": "application/json" } : {},
      body: body ? JSON.stringify(body) : undefined,
    });
  } catch {
    throw new Error(t("network"));
  }
  let data;
  try {
    data = await response.json();
  } catch {
    throw new Error(t("failed"));
  }
  if (!response.ok) {
    const error = new Error(
      t(data.error || "failed") + (data.detail ? "\n\n" + data.detail : ""),
    );
    error.code = data.error;
    throw error;
  }
  return data;
}
export function draft(file = state.file) {
  return (
    state.drafts[file]?.source ??
    state.snapshot.files[file] ??
    "model: Project {}\n"
  );
}
export function edit(file = state.file) {
  return {
    file,
    source: draft(file),
    revision: state.drafts[file]?.revision ?? state.snapshot.revision,
  };
}
export function saveDraft(file, source) {
  if (source === state.snapshot.files[file]) delete state.drafts[file];
  else
    state.drafts[file] = {
      source,
      revision: state.drafts[file]?.revision ?? state.snapshot.revision,
    };
  storageSet("sysgraf.drafts", state.drafts);
}
export function setSnapshot(snapshot, { sourceReady = true } = {}) {
  if(!state.snapshot && Object.hasOwn(snapshot.model.scenarios||{},state.scenario)){state.context="all";state.intent=snapshot.model.scenarios[state.scenario].intent;}
  state.snapshot = snapshot;
  state.model = snapshot.model;
  if(state.selected&&!Object.hasOwn(snapshot.model.nodes,state.selected))state.selected=null;
  if(state.intent&&!Object.hasOwn(snapshot.model.nodes,state.intent))state.intent="";
  if(state.context !== 'all' && !Object.hasOwn(snapshot.model.contexts,state.context))state.context='all';
  if(!Object.hasOwn({...snapshot.files,...state.drafts},state.file))state.file=Object.keys(snapshot.files).find(file=>file!=='schema.k')||'workspace.k';
  state.proposal = null;
  render();
  $(".workspace").setAttribute("aria-busy", String(!sourceReady));
  for (const id of [
    "add-concept",
    "open-source",
    "export",
    "fit",
    "locale",
    "search",
    "new-module",
    "graph-tab",
    "list-tab",
    "swimlane-tab",
    "tree-tab",
    "cards-tab",
  ])
    $("#" + id).disabled = !sourceReady && ["open-source", "new-module", "export"].includes(id);
  return snapshotCache.save(snapshot).then(saved=>{$("#offline-cache-warning").hidden=saved;});
}
export async function openSource(file = state.file) {
  state.file = file;
  editor ??= await import("./editor.js");
  editor.open({
    state,
    api,
    t,
    label,
    toast,
    draft,
    edit,
    saveDraft,
    storageSet,
    setSnapshot,
    preview,
    render,
    element: graphModule.element,
  });
}
function navButton(text, active, action, extra = "", symbol = "◇") {
  const { element } = graphModule;
  const b = element("button", `nav-item ${active ? "active" : ""}`);
  b.type = "button";
  b.append(element("span", "nav-symbol", symbol), element("span", "", text));
  if (extra !== "") b.append(element("span", "count", extra));
  b.setAttribute("aria-pressed", String(active));
  b.addEventListener("click", action);
  return b;
}
function selectCreatedContext(id) {scenarioControls?.select('');changeContext(id);}
function changeContext(id) {
  state.context = id;
  state.intent = "";
  state.selected = null;
  if (id !== "all" && state.snapshot.files[`${id}.k`])
    state.file = `${id}.k`;
  render();
  fitView();
}
export function render() {
  assistantEngines?.localize();
  specifications?.localize();
  generations?.localize();
  if (!state.model) return;
  translate();
  scenarioControls.render();
  $("#locale").value = locale;
  $("#workspace-name").textContent = label(state.model.name);
  $("#project-name-label").textContent = label(state.model.name);
  $("#empty-project").hidden = Object.keys(state.model.nodes).length > 0;
  const heading = projectionModule.workspaceHeading(state.model, state);
  $("#context-title").textContent = heading.title
    ? label(heading.title)
    : t("all_contexts");
  $("#context-description").textContent = heading.description
    ? label(heading.description)
    : t("map_description");
  if(refinement)refinement.scopeCues();
  else $("#chat-context").textContent = t("context_included", { file: state.file });
  $("#revision").textContent = t("revision", {
    rev: state.snapshot.revision.slice(0, 7),
  });
  const contexts = $("#contexts");
  contexts.replaceChildren(
    navButton(
      t("all_contexts"),
      state.context === "all",
      () => changeContext("all"),
      Object.keys(state.model.nodes).length,
      "▧",
    ),
  );
  const addContext=navButton(t('add_context'),false,async()=>{modelEditor=await import('./model-editor.js');modelEditor.open({state,api,setSnapshot,toast,selectContext:selectCreatedContext},'','context_create');},'', '+');
  addContext.id='add-context';addContext.classList.add('create-context');addContext.removeAttribute('aria-pressed');addContext.querySelector('.nav-symbol').setAttribute('aria-hidden','true');contexts.append(addContext);
  if(Object.hasOwn(state.model.contexts,state.context)){
    const editContext=navButton(t('edit_context'),false,async()=>{modelEditor=await import('./model-editor.js');modelEditor.open({state,api,setSnapshot,toast},state.context,'context');},'', '✎');
    editContext.id='edit-context';editContext.classList.add('create-context');editContext.removeAttribute('aria-pressed');editContext.querySelector('.nav-symbol').setAttribute('aria-hidden','true');contexts.append(editContext);
  }
  for (const [id, name] of Object.entries(state.model.contexts))
    contexts.append(
      navButton(
        label(name),
        state.context === id,
        () => changeContext(id),
        Object.values(state.model.nodes).filter((n) => n.context === id).length,
        id === "identity" ? "◈" : "▦",
      ),
    );
  const intents = $("#intents");
  intents.replaceChildren();
  for (const [id, n] of Object.entries(state.model.nodes).filter(
    ([, n]) =>
      n.kind === "intent" &&
      (state.context === "all" || n.context === state.context),
  )) {
    const b = navButton(
      label(n.name),
      state.intent === id,
      () => {
        state.intent = state.intent === id ? "" : id;
        render();
        fitView();
      },
      "",
      "",
    );
    b.classList.add("intent-item");
    intents.append(b);
  }
  const files = $("#files");
  files.replaceChildren();
  for (const file of Object.keys({
    ...state.snapshot.files,
    ...state.drafts,
  }).sort()) {
    const b = navButton(
      file,
      state.file === file,
      () => openSource(file),
      "",
      "⌑",
    );
    b.classList.add("file-item");
    files.append(b);
  }
  const diff = state.proposal
    ? graphModule.diffModels(state.snapshot.model, state.model)
    : null;
  updateViewVisibility();
  const visible=graphModule.visibleNodes(state.model,{context:state.context,intent:state.intent,search:state.search});
  const kinds=projectionModule.legendKinds(state.model,visible,state.view==='swimlane'?state.scenario:'');
  const legend=$('#model-legend');
  legend.hidden=kinds.length===0;
  legend.replaceChildren(...kinds.map(kind=>{
    const item=graphModule.element('span','legend-item');item.setAttribute('role','listitem');
    item.append(graphModule.element('i',kind),graphModule.element('span','',t(kind)));
    return item;
  }));
  const ids=new Set(visible.map(([id])=>id));
  let count={nodes:visible.length,links:Object.values(state.model.links).filter(link=>ids.has(link.from)&&ids.has(link.to)).length};
  const filters={context:state.context,intent:state.intent,search:state.search};
  if(state.view==='graph')graph.render(state.model,filters,diff);else graph.clear();
  if(state.view==='swimlane')count=swimlanes.render(state.model,filters,diff,state.selected,state.scenario);else swimlanes.clear();
  if(['tree','cards'].includes(state.view))collections.render(state.view,state.model,filters,diff,state.selected);else collections.clear();
  if(state.view==='list')renderOutline();else $('#outline').replaceChildren();
  $("#model-count").textContent=t(state.view==='swimlane'&&state.scenario?"scenario_elements":"elements",{n:count.nodes,l:count.links});
  renderDetails();
  $("#proposal-banner").hidden = !state.proposal;
  if (diff) {
    $("#proposal-count").textContent =
      t(
        "proposal_changes",
        Object.fromEntries(
          Object.entries(diff.nodes).map(([k, v]) => [k, v.length]),
        ),
      ) +
      " · " +
      t(
        "link_changes",
        Object.fromEntries(
          Object.entries(diff.links).map(([k, v]) => [k, v.length]),
        ),
      );
    if(Object.values(diff.scenarios).some(ids=>ids.length))$('#proposal-count').textContent+=' · '+t('scenario_changes',Object.fromEntries(Object.entries(diff.scenarios).map(([key,ids])=>[key,ids.length])));
    if(Object.values(diff.behaviors).some(ids=>ids.length))$('#proposal-count').textContent+=' · '+t('behavior_changes',Object.fromEntries(Object.entries(diff.behaviors).map(([key,ids])=>[key,ids.length])));
    $("#apply-proposal").disabled = !state.proposal.id;
  }
  document.body.classList.toggle("offline", state.offline);
  $("#offline-status").hidden = !state.offline;
  if (state.offline) $("#connection").textContent = t("offline");
}
function updateViewVisibility() {
  document.body.classList.toggle('swimlane-active',state.view==='swimlane');
  $('#fit').textContent=t(state.view==='swimlane'?'timeline_start':'fit');
  $('#canvas').hidden=state.view!=='graph';
  $('#outline').hidden=state.view!=='list';
  $('#swimlanes').hidden=state.view!=='swimlane';
  $('#scenario-controls').hidden=state.view!=='swimlane';
  $('#tree').hidden=state.view!=='tree';
  $('#cards').hidden=state.view!=='cards';
  $('#tree-controls').hidden=state.view!=='tree';
  $('#skip-model').href={graph:'#canvas',list:'#outline',swimlane:'#swimlanes',tree:'#tree',cards:'#cards'}[state.view];
  $('#fit').hidden=!['graph','swimlane'].includes(state.view);
  $('#show-labels').closest('label').hidden=!['graph','swimlane'].includes(state.view);
  for(const mode of VIEWS) {
    const button=$(`#${mode}-tab`);
    button.classList.toggle('active',mode===state.view);
    button.setAttribute('aria-pressed',String(mode===state.view));
  }
}
function fitView() {
  if(state.view==='swimlane')swimlanes.reset();else graph.fit();
}
function renderOutline() {
  const { element } = graphModule;
  const root = $("#outline");
  root.replaceChildren();
  const table = element("table"),
    head = element("thead"),
    row = element("tr");
  for (const key of ["name", "kind", "description", "relationships"]) {
    const th = element("th", "", t(key));
    th.scope = "col";
    row.append(th);
  }
  head.append(row);
  table.append(head);
  const body = element("tbody");
  const relationships = projectionModule.relationshipIndex(state.model.links);
  for (const [id, n] of graphModule.visibleNodes(state.model, {
    context: state.context,
    intent: state.intent,
    search: state.search,
  })) {
    const tr = element("tr"),
      name = element("td"),
      b = element("button", "", label(n.name));
    b.addEventListener("click", () => select(id));
    name.append(b);
    const rel = (relationships.get(id) || [])
      .map(
        (l) =>
          `${label(l.label)} → ${label(state.model.nodes[l.from === id ? l.to : l.from]?.name)}`,
      )
      .join(" · ");
    tr.append(
      name,
      element("td", "", t(n.kind)),
      element("td", "", label(n.description)),
      element("td", "", rel),
    );
    body.append(tr);
  }
  table.append(body);
  root.append(table);
}
function select(id) {
  state.selected = id;
  graph.select(id);
  swimlanes.select(id);
  collections.select(id);
  renderDetails();
  refinement?.scopeCues();
  $("#detail-panel").classList.add("open");
}
function renderDetails() {
  document.body.classList.toggle("element-selected",Boolean(state.model.nodes[state.selected]));
  const { element } = graphModule;
  const root = $("#detail-content"),
    n = state.model.nodes[state.selected];
  if (!n) {
    if (state.selected) {
      state.selected = null;
    }
    root.replaceChildren();
    const empty = element("div", "detail-empty");
    empty.append(
      element("span", "empty-glyph", "⌘"),
      element("h3", "", t("see_connections")),
      element("p", "", t("select_element")),
    );
    root.append(empty);
    return;
  }
  root.replaceChildren();
  const body = element("div", "detail-body");
  body.append(
    element("span", `type-pill ${n.kind}`, t(n.kind)),
    element("h3", "", label(n.name)),
    element("p", "", label(n.description)),
  );
  const metadata = element("div", "detail-section"),
    dl = element("dl");
  for (const [key, value] of [
    ["context", label(state.model.contexts[n.context])],
    ["identifier", state.selected],
  ])
    dl.append(element("dt", "", t(key)), element("dd", "", value));
  metadata.append(dl);
  body.append(metadata);
  if(n.sketch){
    const section=element('div','detail-section');
    section.append(element('h4','',t('ui_sketch')),element('p','',t('sketch_help')),graphModule.createSketch(n.sketch));body.append(section);
  }
  const props = element("div", "detail-section");
  props.append(element("h4", "", t("properties")));
  const pd = element("dl");
  for (const [k, v] of Object.entries(n.properties || {}))
    pd.append(element("dt", "", k), element("dd", "", v));
  props.append(
    Object.keys(n.properties || {}).length
      ? pd
      : element("p", "", t("no_properties")),
  );
  body.append(props,behaviorModule.renderCases(state.model,state.selected,{offline:state.offline,openDecision:id=>control({action:'decision_open',value:id}).catch(error=>toast(error.message))}));
  const links = element("div", "detail-section");
  links.append(element("h4", "", t("relationships")));
  const add=element('button','text-button',t('add_relationship'));add.id='add-relationship';add.type='button';add.disabled=state.offline;
  add.addEventListener('click',async()=>{modelEditor=await import('./model-editor.js');modelEditor.open({state,api,setSnapshot,toast},state.selected,'link_create');});
  links.append(add);
  const relatedLinks=Object.entries(state.model.links).filter(([,l])=>l.from===state.selected||l.to===state.selected);
  for (const [linkId,l] of relatedLinks) {
    const outgoing = l.from === state.selected,
      other = outgoing ? l.to : l.from,
      b = element("button", "relationship-button");
    b.append(
      element(
        "small",
        "",
        `${t(outgoing ? "outgoing" : "incoming")} · ${label(l.label)}`,
      ),
      element("span", "", label(state.model.nodes[other]?.name)),
    );
    b.addEventListener("click", () => select(other));
    const row=element('div','relationship-item');
    const edit=element('button','text-button',t('edit_relationship'));
    edit.type='button';edit.dataset.editLink=linkId;edit.disabled=state.offline;
    edit.setAttribute('aria-label',`${t('edit_relationship')}: ${label(l.label)}`);
    edit.addEventListener('click',async()=>{modelEditor=await import('./model-editor.js');modelEditor.open({state,api,setSnapshot,toast},linkId,'link');});
    const remove=element('button','text-button',t('remove_relationship'));remove.type='button';remove.dataset.removeLink=linkId;remove.disabled=state.offline;
    remove.setAttribute('aria-label',`${t('remove_relationship')}: ${label(l.label)} · ${label(state.model.nodes[l.from]?.name)} → ${label(state.model.nodes[l.to]?.name)}`);
    remove.addEventListener('click',async()=>{modelEditor=await import('./model-editor.js');modelEditor.open({state,api,setSnapshot,toast},linkId,'link_remove');});
    row.append(b,edit,remove);links.append(row);
  }
  if (!relatedLinks.length)
    links.append(element("p", "", t("no_links")));
  body.append(links);
  const scenario=state.model.scenarios?.[state.scenario];
  if(scenario){
    const section=element('div','detail-section');
    section.append(element('h4','',t('scenario_steps')));
    for(const [stepId,step] of Object.entries(scenario.steps).filter(([,step])=>step.node===state.selected).sort((a,b)=>a[1].order-b[1].order)){
      const button=element('button','relationship-button',`${t('edit_step')} · ${step.order} · ${stepId}`);
      button.type='button';button.dataset.editStep=stepId;button.disabled=state.offline;
      button.addEventListener('click',async()=>{modelEditor=await import('./model-editor.js');modelEditor.open({state,api,setSnapshot,toast},stepId,'step',state.scenario);});
      const row=element('div','relationship-item');row.append(button);
      for(const [action,key,title] of [['step_remove','removeStep','remove_step'],['transition_create','addTransition','add_transition']]){
        const control=element('button','text-button',t(title));control.type='button';control.dataset[key]=stepId;control.disabled=state.offline;
        control.setAttribute('aria-label',`${t(title)}: ${step.order} · ${stepId}`);
        control.addEventListener('click',async()=>{modelEditor=await import('./model-editor.js');modelEditor.open({state,api,setSnapshot,toast},stepId,action,state.scenario);});row.append(control);
      }
      section.append(row);
      if(step.sketch){
        const preview=element('div','occurrence-sketch');preview.dataset.sketchOccurrence=stepId;
        preview.append(element('h5','',`${t('ui_sketch')} · ${step.order}`),graphModule.createSketch(step.sketch));section.append(preview);
      }
    }
    const occurrences=new Set(Object.entries(scenario.steps).filter(([,step])=>step.node===state.selected).map(([id])=>id));
    for(const [transitionId,transition] of Object.entries(scenario.transitions).filter(([,transition])=>occurrences.has(transition.from)||occurrences.has(transition.to))){
      const button=element('button','relationship-button',`${t('edit_transition')} · ${label(transition.label)} · ${transition.from} → ${transition.to}`);
      button.type='button';button.dataset.editTransition=transitionId;button.disabled=state.offline;
      button.addEventListener('click',async()=>{modelEditor=await import('./model-editor.js');modelEditor.open({state,api,setSnapshot,toast},transitionId,'transition',state.scenario);});
      const row=element('div','relationship-item');row.append(button);
      const remove=element('button','text-button',t('remove_transition'));remove.type='button';remove.dataset.removeTransition=transitionId;remove.disabled=state.offline;
      remove.setAttribute('aria-label',`${t('remove_transition')}: ${label(transition.label)} · ${transition.from} → ${transition.to}`);
      remove.addEventListener('click',async()=>{modelEditor=await import('./model-editor.js');modelEditor.open({state,api,setSnapshot,toast},transitionId,'transition_remove',state.scenario);});
      row.append(remove);section.append(row);
    }
    if(section.children.length>1)body.append(section);
  }
  const editCard = element('button','',t('edit_card'));
  editCard.type='button';editCard.id='edit-card';
  editCard.disabled=state.offline;
  editCard.addEventListener('click',async()=>{
    modelEditor=await import('./model-editor.js');
    modelEditor.open({state,api,setSnapshot,toast},state.selected);
  });
  body.append(editCard);
  const removeCard=element('button','',t('remove_concept'));removeCard.type='button';removeCard.id='remove-concept';removeCard.disabled=state.offline;
  removeCard.addEventListener('click',async()=>{modelEditor=await import('./model-editor.js');modelEditor.open({state,api,setSnapshot,toast},state.selected,'node_remove');});body.append(removeCard);
  const actions = element("div", "detail-section"),
    file = graphModule.moduleForNode(state.selected, state.snapshot.files);
  if (file) {
    const b = element("button", "", t("edit_source"));
    b.addEventListener("click", () => openSource(file));
    actions.append(b);
  }
  if (n.intent) {
    const b = element("button", "text-button", t("focus_intent"));
    b.addEventListener("click", () => {
      state.context = n.context;
      state.intent = n.intent;
      render();
      fitView();
    });
    actions.append(b);
  }
  body.append(actions);
  root.append(body);
}
export function preview(model, proposal) {
  state.model = model;
  state.proposal = proposal;
  render();
  fitView();
}
let refinement,refinementReady,assistantEngines,assistantEnginesReady;
async function ensureAssistantEngines(){
  assistantEnginesReady??=import('./assistant-engines.js').then(module=>assistantEngines=module.create({api,t,toast,storageGet,storageSet}));
  return assistantEnginesReady;
}
async function ensureRefinement(){
  const engines=await ensureAssistantEngines();
  refinementReady??=import('./refinement.js').then(module=>refinement=module.create({state,api,t,label,storageGet,storageSet,toast,preview,engines,busy:()=>running,active:()=>!interviews?.active,clearPreview,resume}));
  return refinementReady;
}
async function openChat(mode) {
  await(await ensureAssistantEngines()).load();
  if ((state.file === "schema.k" || state.file === "workspace.k") && state.snapshot.files["identity.k"])
    state.file =
      state.context === "scheduling" ? "scheduling.k" : "identity.k";
  $("#chat-context").textContent = t("context_included", { file: state.file });
  $("#chat-panel").hidden = false;
  $("#chat-panel").scrollTop=0;
  $("#assistant-engine").focus({preventScroll:true});
  if(mode!=='interview'&&!interviews?.active){try{await (await ensureRefinement()).open();}catch(error){$('#scope-manifest').textContent=error.message;}}
}
function closeChat() {
  $("#chat-panel").hidden = true;
  $("#open-chat").focus();
}
function message(text, kind = "") {
  const el = graphModule.element("div", `message ${kind}`, text);
  $("#chat-messages").append(el);
  el.scrollIntoView({ block: "nearest" });
  return el;
}
async function poll(id, bubble) {
  let job;
  try {
    do {
      await new Promise((resolve) => setTimeout(resolve, 1400));
      job = await api(`/api/jobs/${id}`);
    } while (job.status === "running");
    bubble.classList.remove("pending");
    if (job.status === "failed")
      throw new Error(t(job.summary) + (job.detail ? "\n\n" + job.detail : ""));
    if (job.status === "answered") {bubble.textContent=job.summary;return;}
    if (job.status !== "ready") throw new Error(t("not_ready"));
    bubble.textContent = job.summary;
    const b = graphModule.element("button", "text-button", t("review_proposed_source"));
    b.addEventListener("click", async () => (await ensureRefinement()).review(job));
    bubble.append(document.createElement("br"), b);
    preview(job.model, job);
    const diff = graphModule.diffModels(state.snapshot.model, job.model);
    if (diff.nodes.removed.length)
      bubble.append(
        graphModule.element(
          "p",
          "",
          t("removed_elements") +
            ": " +
            diff.nodes.removed
              .map((id) => label(state.snapshot.model.nodes[id].name))
              .join(", "),
        ),
      );
  } catch (error) {
    bubble.classList.remove("pending");
    bubble.classList.add("error");
    bubble.textContent = error.message;
  } finally {
    running = false;
    $("#send-chat").disabled = false;
    storageSet("sysgraf.job", null);
    if(job?.conversation){try{await refinement?.conversations.refresh();}catch(error){toast(error.message);}}
    refinement?.conversations.controls();
  }
}
function clearPreview(){state.model=state.snapshot.model;state.proposal=null;render();fitView();}
function resume(id){
  if(running)return;
  running=true;$("#send-chat").disabled=true;storageSet("sysgraf.job",id);
  poll(id,message(t("generating"),"pending"));
}
async function discardProposal(){
  if(state.proposal?.id&&state.proposal.kind!=="interview")await api(`/api/jobs/${state.proposal.id}/discard`,{});
  clearPreview();
  if(refinement&&!interviews?.active)await refinement.conversations.refresh();
  toast(t("discarded"));
}
async function sendChat(event) {
  event.preventDefault();
  if(interviews?.active)return interviews.send(event);
  if (running) return;
  if (state.offline) return toast(t("offline_write"));
  if (state.proposal) return toast(t("pending_proposal"));
  const prompt = $("#chat-input").value.trim();
  if (!prompt) return;
  running = true;
  refinement?.conversations.controls();
  $("#send-chat").disabled = true;
  $("#suggestions").hidden = true;
  message(prompt, "user");
  $("#chat-input").value = "";
  const bubble = message(t("generating"), "pending");
  try {
    const input=await (await ensureRefinement()).input();
    const result = await api("/api/proposals/scoped", {
      ...input,
      prompt,
      locale,
    });
    storageSet("sysgraf.job", result.id);
    await poll(result.id, bubble);
  } catch (error) {
    bubble.className = "message error";
    bubble.textContent = error.message;
    running = false;
    $("#send-chat").disabled = false;
  }
}
async function start() {
  let savedLocale;
  try {
    savedLocale = localStorage.getItem("sysgraf.locale");
  } catch {}
  setLocale(savedLocale || "en");
  translate();
  state.drafts = storageGet("sysgraf.drafts", {});
  const savedScenario=storageGet("sysgraf.scenario", "");
  state.scenario = typeof savedScenario==='string'?savedScenario:'';
  const savedView=storageGet("sysgraf.view","graph");
  state.view=VIEWS.includes(savedView)?savedView:'graph';
  graphModule = await import("./graph.js");
  projectionModule = await import("./projections.js");

  behaviorModule = await import("./behaviors.js");
  graph = graphModule.createGraph({ onSelect: select });
  const swimlaneModule=await import("./swimlanes.js");
  swimlanes=swimlaneModule.createSwimlanes({onSelect:select});
  scenarioControls=(await import("./scenarios.js")).create({state,t,label,storageSet,render,fitView});
  $('#scenario-add-step').addEventListener('click',async()=>{
    const scenario=state.model.scenarios?.[state.scenario];if(!scenario)return;
    const node=state.selected??Object.values(scenario.steps)[0]?.node??scenario.intent;
    modelEditor=await import('./model-editor.js');modelEditor.open({state,api,setSnapshot,toast},node,'step_create',state.scenario);
  });
  const collectionModule=await import("./collections.js");
  const closedGroups=storageGet("sysgraf.tree.closed",[]);
  collections=collectionModule.createCollections({onSelect:select,closed:Array.isArray(closedGroups)?closedGroups:[],onClosedChange:value=>storageSet("sysgraf.tree.closed",value)});
  $("#tree-expand").addEventListener("click",()=>collections.expand(true));
  $("#tree-collapse").addEventListener("click",()=>collections.expand(false));
  $("#locale").value = locale;
  $("#locale").addEventListener("change", (e) => {
    setLocale(e.target.value);
    $("#connection").setAttribute(
      "hx-get",
      `/fragments/status?lang=${primaryLocale()}`,
    );
    window.htmx?.process($("#connection"));
    window.htmx?.ajax("GET", `/fragments/status?lang=${primaryLocale()}`, {
      target: "#connection",
      swap: "innerHTML",
    });
    render();
    editor?.localize();
    modelEditor?.localize();
    interviews?.localize();
    decisions?.localize();
    specifications?.localize();
  generations?.localize();
    refinement?.localize();
    fitView();
  });
  $("#connection").setAttribute(
    "hx-get",
    `/fragments/status?lang=${primaryLocale()}`,
  );
  window.htmx?.process($("#connection"));
  $("#search").addEventListener("input", (e) => {
    state.search = e.target.value;
    render();
    fitView();
  });
  $('#add-concept').addEventListener('click',async()=>{modelEditor=await import('./model-editor.js');modelEditor.open({state,api,setSnapshot,toast},'','node_create');});
  $("#fit").addEventListener("click", () => fitView());
  $("#show-labels").addEventListener("change", () => render());
  for(const mode of VIEWS) $(`#${mode}-tab`).addEventListener('click',()=>{
    state.view=mode;storageSet('sysgraf.view',mode);render();fitView();
  });
  $("#close-details").addEventListener("click", () => {
    $("#detail-panel").classList.remove("open");
    state.selected = null;
    graph.select(null);
    swimlanes.select(null);
    collections.select(null);
    renderDetails();
  });
  $("#open-source").addEventListener("click", () => openSource());
  $("#open-preferences").addEventListener("click",()=>ensureAssistantEngines().then(instance=>instance.open()).catch(error=>toast(error.message)));
  $("#open-chat").addEventListener("click", openChat);
  $("#close-chat").addEventListener("click", closeChat);
  $("#chat-form").addEventListener("submit", sendChat);
  $("#suggestions").addEventListener("click", (e) => {
    const b = e.target.closest("[data-prompt]");
    if (!b) return;
    $("#chat-input").value = t(
      b.dataset.prompt === "webauthn" ? "suggest_webauthn" : "suggest_audit",
    );
    $("#chat-input").focus();
  });
  $('#refine-mode').addEventListener('click',async()=>{const selector=$('#assistant-engine');selector.disabled=true;try{await(await ensureRefinement()).open();}catch(error){$('#scope-manifest').textContent=error.message;}finally{selector.disabled=false;}});
  $("#discard-proposal").addEventListener("click", () => discardProposal().catch(error=>toast(error.message)));
  $("#apply-proposal").addEventListener("click", async () => {
    if (!state.proposal?.id) return;
    const b = $("#apply-proposal");
    b.disabled = true;
    try {
      const proposal=state.proposal;
      const file = proposal.file,
        s = await api(proposal.kind === "interview" ? `/api/interviews/${proposal.id}/apply` : `/api/jobs/${proposal.id}/accept`, {});
      if(proposal.kind!=='interview')clearProposalDrafts(state.drafts,proposal);
      storageSet("sysgraf.drafts", state.drafts);
      state.file = Object.hasOwn(s.files,file)?file:Object.keys(proposal.changes||{}).find(name=>Object.hasOwn(s.files,name))??"workspace.k";
      await setSnapshot(s);
      await interviews?.applied();
      if(proposal.conversation)await refinement?.conversations.refresh();
      fitView();
      toast(t("applied"));
    } catch (e) {
      toast(e.message);
      b.disabled = false;
    }
  });
  $("#export").addEventListener("click", () => {
    const blob = new Blob([draft()], { type: "text/plain;charset=utf-8" }),
      url = URL.createObjectURL(blob),
      a = document.createElement("a");
    a.href = url;
    a.download = state.file;
    a.click();
    setTimeout(() => URL.revokeObjectURL(url), 1000);
    toast(t("export_done"));
  });
  $("#new-module").addEventListener("click", async () => {
    editor ??= await import("./editor.js");
    editor.newModule({ state, t, toast, saveDraft, openSource });
  });
  document.addEventListener("keydown", (e) => {
    const editing = e.target.matches("input,textarea,select");
    if (e.key === "Escape" && !$("#chat-panel").hidden) closeChat();
    if (e.key === "/" && !editing && !$("dialog[open]")) {
      e.preventDefault();
      $("#search").focus();
    }
  });
  const cached = await snapshotCache.load();
  if(cached) {
    await setSnapshot(cached, { sourceReady: false });
  }
  try {
    await setSnapshot(await api("/api/workspace"));
  } catch (error) {
    const saved = await snapshotCache.load();
    if (saved) {
      state.offline = true;
      await setSnapshot(saved);
    }
    toast(error.message);
  }
  fitView();
  let connecting;
  const connectFeatures = () => {
    if (!state.snapshot || state.offline) return;
    connecting ??= (async () => {
      if (!interviews) {
        const module = await import("./interviews.js");
        interviews = await module.create({projectId,state,api,label,t,toast,storageGet,storageSet,preview,engines:await ensureAssistantEngines(),openChat,closeChat,saveDraft,openSource,reviewSource:async proposal=>(await ensureRefinement()).review(proposal)});
      }
      if (!generations) generations = (await import("./generations.js")).create({api,state,toast,storageGet,storageSet});
      if (!specifications) specifications = (await import("./specifications.js")).create({api,state,toast,openGeneration:id=>generations.open(id)});
      if (!decisions) decisions = (await import("./decisions.js")).create({api,toast});
      for (const id of ["open-chat", "new-story", "start-story", "open-decisions", "open-specifications", "open-generations"]) $("#" + id).disabled = false;
      const automation = await import("./automation.js");
      await automation.connect({control, viewState, api, apiPath, setSnapshot, toast, t});
    })().catch(error => {
      connecting = null;
      toast(error.message);
    });
    return connecting;
  };
  await connectFeatures();
  if ("serviceWorker" in navigator)
    navigator.serviceWorker.register("/sw.js").catch(() => {});
  window.addEventListener("offline", () => {
    state.offline = true;
    render();
  });
  window.addEventListener("online", async () => {
    try {
      const snap = await api("/api/workspace");
      state.offline = false;
      if (!state.proposal) await setSnapshot(snap);
      else render();
      await connectFeatures();
    } catch {}
  });
  const job = storageGet("sysgraf.job");
  if (job) {
    await openChat();
    resume(job);
  }
}
start().catch((e) => toast(e.message));

// Product actions shared by the local bridge and native WebMCP. No script evaluation.
export async function control(args) {
  if (!state.snapshot) throw new Error(t('working'));
  const {action,value,file=state.file}=args;
  const requireValue=(condition)=>{if(!condition)throw new Error(t('invalid_arguments'));};
  const saveDrafts=()=>storageSet('sysgraf.drafts',state.drafts);
  if(action.startsWith('card_edit_')||['context_create_open','context_edit_open','concept_create_open','concept_remove_open','concept_references_page','relationship_edit_open','relationship_create_open','relationship_remove_open','step_edit_open','transition_edit_open','step_create_open','step_remove_open','transition_create_open','transition_remove_open'].includes(action)) {
    if(action==='context_edit_open'){requireValue(Object.hasOwn(state.snapshot.model.contexts,value));changeContext(value);}
    if(['card_edit_open','concept_remove_open'].includes(action)){
      requireValue(Object.hasOwn(state.snapshot.model.nodes,value));select(value);
    }
    if(action==='relationship_create_open'){requireValue(Object.hasOwn(state.snapshot.model.nodes,value));select(value);}
    if(['relationship_edit_open','relationship_remove_open'].includes(action)){
      requireValue(Object.hasOwn(state.snapshot.model.links,value));select(state.snapshot.model.links[value].from);
    }
    if(['step_edit_open','transition_edit_open','step_create_open','step_remove_open','transition_create_open','transition_remove_open'].includes(action)){
      const scenario=state.snapshot.model.scenarios?.[args.id];requireValue(Boolean(scenario));
      let node;
      if(action==='step_create_open'){requireValue(Object.hasOwn(state.snapshot.model.nodes,value));node=value;}
      else{
        const stepAction=action.startsWith('step')||action==='transition_create_open';
        const collection=stepAction?'steps':'transitions';requireValue(Object.hasOwn(scenario[collection],value));
        node=scenario.steps[stepAction?value:scenario.transitions[value].from].node;
      }
      scenarioControls.select(args.id);select(node);
    }
    modelEditor=await import('./model-editor.js');
    return modelEditor.control({state,api,setSnapshot,toast,selectContext:selectCreatedContext},action,args);
  }
  switch(action) {
    case 'state': break;
    case 'project_open': {
      const data=await api('/api/projects');requireValue(data.projects.some(project=>project.id===value));
      return {navigate:`/projects/${encodeURIComponent(value)}`};
    }
    case 'generations_open': requireValue(Boolean(generations));await generations.open();break;
    case 'generations_close': requireValue(Boolean(generations));generations.close();break;
    case 'operation_dismiss': requireValue(Boolean(operationPanel));operationPanel.dismiss(args.id);break;
    case 'preferences_open': await(await ensureAssistantEngines()).open();break;
    case 'preferences_close': $('#preferences-dialog').close();break;
    case 'assistant_engine': await(await ensureAssistantEngines()).select(value);break;
    case 'generation_state': requireValue(Boolean(generations));return generations.viewState();
    case 'generation_select': requireValue(Boolean(generations));await generations.select(args.id);break;
    case 'generation_profile': requireValue(Boolean(generations));generations.profile(args.id);break;
    case 'generation_specification': requireValue(Boolean(generations));generations.specification(args.id);break;
    case 'generation_generate': requireValue(Boolean(generations));await generations.generate();break;
    case 'generation_review': requireValue(Boolean(generations));await generations.review();break;
    case 'generation_download': requireValue(Boolean(generations)&&['json','tar'].includes(value));return generations.download(value);
    case 'generation_file': requireValue(Boolean(generations));generations.file(value);break;
    case 'specifications_open': requireValue(Boolean(specifications));await specifications.open();break;
    case 'specifications_close': requireValue(Boolean(specifications));specifications.close();break;
    case 'specification_state': requireValue(Boolean(specifications));return specifications.viewState();
    case 'specification_select': requireValue(Boolean(specifications));await specifications.select(args.id);break;
    case 'specification_generate': requireValue(Boolean(specifications));await specifications.generate();break;
    case 'specification_review': requireValue(Boolean(specifications));await specifications.review();break;
    case 'specification_download': requireValue(Boolean(specifications)&&['markdown','json'].includes(value));return specifications.download(value);
    case 'specification_evidence': requireValue(Boolean(specifications));specifications.evidence(value);break;
    case 'specification_more': requireValue(Boolean(specifications));specifications.more();break;
    case 'decision_open': requireValue(Boolean(decisions)&&!state.offline);await decisions.open(value);break;
    case 'decisions_open': requireValue(Boolean(decisions));await decisions.open();break;
    case 'decisions_close': requireValue(Boolean(decisions));decisions.close();break;
    case 'new_story': requireValue(Boolean(interviews));await interviews.newStory();break;
    case 'story_review': {const session=await api(`/api/interviews/${encodeURIComponent(args.id)}`);requireValue(session.status==='ready');(await ensureRefinement()).review(session);break;}
    case 'story_open': requireValue(Boolean(interviews));await interviews.open(args.id);break;
    case 'refresh': await setSnapshot(await api('/api/workspace')); fitView(); break;
    case 'locale':
      requireValue(['en','ja','en-ja','ja-en'].includes(value));
      $('#locale').value=value; $('#locale').dispatchEvent(new Event('change')); break;
    case 'context': requireValue(value==='all'||Object.hasOwn(state.model.contexts,value));changeContext(value);break;
    case 'intent': requireValue(value===''||state.model.nodes[value]?.kind==='intent');state.intent=value;render();fitView();break;
    case 'search': requireValue(typeof value==='string');$('#search').value=value;$('#search').dispatchEvent(new Event('input'));break;
    case 'select': requireValue(Object.hasOwn(state.model.nodes,value));select(value);break;
    case 'details_close': $('#close-details').click();break;
    case 'behavior_open': {
      const item=state.model.behaviors?.[value];requireValue(Boolean(item));
      if(!behaviorModule.casesForNode(state.model,state.selected).some(([id])=>id===value))select(item.intent);
      behaviorModule.setExpanded(value,true);break;
    }
    case 'behavior_close':requireValue(behaviorModule.casesForNode(state.model,state.selected).some(([id])=>id===value));behaviorModule.setExpanded(value,false);break;
    case 'view': requireValue(VIEWS.includes(value));$(`#${value}-tab`).click();break;
    case 'scenario': scenarioControls.select(value);break;
    case 'scenario_search': requireValue(typeof value==='string');scenarioControls.search(value);break;
    case 'scenario_search_close': scenarioControls.closeSearch();break;
    case 'tree_expand': requireValue(state.view==='tree'&&['true','false'].includes(value));collections.expand(value==='true',args.id);break;
    case 'labels': requireValue(['true','false'].includes(value));$('#show-labels').checked=value==='true';render();break;
    case 'fit': fitView();break;
    case 'zoom': requireValue(state.view==='graph'&&['in','out'].includes(value));$(`#zoom-${value}`).click();break;
    case 'pan': requireValue(Number.isFinite(args.x)&&Number.isFinite(args.y));if(state.view==='swimlane')swimlanes.pan(args.x,args.y);else if(['tree','cards'].includes(state.view))collections.pan(state.view,args.x,args.y);else graph.pan(args.x,args.y);break;
    case 'source_open': requireValue(Object.hasOwn({...state.snapshot.files,...state.drafts},value||file));await openSource(value||file);break;
    case 'source_close': $('#source-dialog').close();$('#small-dialog').close();break;
    case 'draft_get': requireValue(Object.hasOwn({...state.snapshot.files,...state.drafts},file));return edit(file);
    case 'draft_set':
    case 'module_create':
      requireValue(/^[a-zA-Z0-9][a-zA-Z0-9_.-]*\.k$/.test(file)&&!file.includes('..')&&file.length<100&&!['schema.k','sysgraf_contract.k'].includes(file));
      if(action==='module_create')requireValue(!Object.hasOwn({...state.snapshot.files,...state.drafts},file));
      requireValue(action==='module_create'||typeof args.source==='string');
      saveDraft(file,args.source??'model: Project {}\n');render();
      if($('#source-dialog').open)await openSource(file);
      return edit(file);
    case 'draft_discard': delete state.drafts[file];saveDrafts();render();if($('#source-dialog').open)await openSource();break;
    case 'drafts_preview':
    case 'drafts_save': await openSource();return editor.runBatch(action==='drafts_save');
    case 'module_delete':
    case 'module_restore': await openSource(file);editor.markDeletion(action==='module_delete',file);break;
    case 'draft_validate': {requireValue(!state.drafts[file]?.deleted);const result=await api('/api/preview',edit(file));preview(result.model,{id:null});return result;}
    case 'draft_save': {requireValue(!state.drafts[file]?.deleted);const result=await api('/api/save',edit(file));delete state.drafts[file];saveDrafts();await setSnapshot(result);fitView();if($('#source-dialog').open)await openSource(file);return result;}
    case 'history_open': await openSource(file);await editor.showHistory();break;
    case 'history_restore': {const files=await api(`/api/history/${encodeURIComponent(args.revision)}`);requireValue(Object.hasOwn(files,file));saveDraft(file,files[file]);await openSource(file);return edit(file);}
    case 'chat_open': openChat();break;
    case 'chat_close': closeChat();break;
    case 'chat_prompt': requireValue(typeof value==='string');openChat();$('#chat-input').value=value;break;
    case 'scope': {const instance=await ensureRefinement();await instance.select(value,args.id);$('#refine-mode').click();await openChat();break;}
    case 'refinement_new':
    case 'refinement_open': {const instance=await ensureRefinement();$('#refine-mode').click();await openChat();await instance.conversations.select(action==='refinement_new'?'':args.id);break;}
    case 'proposal_review': {const job=await api(`/api/jobs/${encodeURIComponent(args.id)}`);requireValue(job.status==='ready');(await ensureRefinement()).review(job);break;}
    case 'proposal_file': requireValue($('#proposal-source-dialog').open);(await ensureRefinement()).reviewFile(file);break;
    case 'proposal_review_close': $('#proposal-source-dialog').close();break;
    case 'proposal_preview': {const job=await api(`/api/jobs/${encodeURIComponent(args.id)}`);requireValue(job.status==='ready');preview(job.model,job);break;}
    case 'proposal_discard': await discardProposal();break;
    case 'export': return {file,source:draft(file),model:state.model};
    default: throw new Error(t('invalid_arguments'));
  }
  return viewState();
}
export function viewState() {
  return {...scenarioControls?.searchState(),operations:operationPanel?.state()??[],assistantEngine:assistantEngines?.engine??null,preferredEngine:assistantEngines?.preferred??null,preferencesOpen:$('#preferences-dialog').open,decision:decisions?.selected()??null,behaviors:Object.keys(state.model?.behaviors||{}),openBehaviors:[...document.querySelectorAll('[data-behavior-id][open]')].map(item=>item.dataset.behaviorId),project:projectId,scenario:state.scenario,scenarios:Object.keys(state.model?.scenarios||{}),scope:refinement?.scope??null,conversation:refinement?.conversations.id??null,locale,context:state.context,intent:state.intent,search:state.search,selected:state.selected,file:state.file,revision:state.snapshot?.revision,proposal:state.proposal?.id??null,view:state.view,treeGroups:state.view==='tree'?collections.groups():[],offline:state.offline,sourceOpen:$('#source-dialog').open,chatOpen:!$('#chat-panel').hidden};
}
