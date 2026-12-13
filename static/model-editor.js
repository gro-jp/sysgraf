import {t,translate,locale,label} from './i18n.js';
import {changeSketch} from './sketch-edit.js';
import {conceptPosition} from './concept-position.js';
const $=selector=>document.querySelector(selector);
let ctx,base,nodeId,scenarioId='',kind='node',fields=[],candidate=null,busy=false,initialized=false;
let sketchDraft=null,fieldSequence=0,referencePaths=[],referencePage=null,referenceError=null;
const scenarioKind=value=>value.startsWith('step')?'step':value.startsWith('transition')?'transition':null;
const creates=value=>['context_create','node_create','link_create','step_create','transition_create'].includes(value);
const removes=value=>['node_remove','link_remove','step_remove','transition_remove'].includes(value);
function conceptInput() {
  const input={id:nodeId,file:'concepts.k',node:{kind:'command',context:'',intent:'',x:80,y:80,name:{en:'',ja:''},description:{en:'',ja:''},properties:{}},links:{}};
  let subscription='';
  for(const {path,input:field} of fields){
    const value=field.type==='number'?Number(field.value):field.value;
    if(['id','file'].includes(path[0]))input[path[0]]=value;
    else if(path[0]==='subscription')subscription=value;
    else if(path.length===1)input.node[path[0]]=value;
    else input.node[path[0]][path[1]]=value;
  }
  const position=conceptPosition(base.model.nodes,input.node.context);
  if(!position)throw new Error(t('concept_position_full'));
  Object.assign(input.node,position);
  if(input.node.kind==='event_handler'&&subscription)input.links[`${input.id}_subscription`]={from:subscription,to:input.id,label:{en:'Handles',ja:'処理'}};
  return input;
}
function contextInput() {
  const input={id:nodeId,file:'contexts.k',name:{en:'',ja:''}};
  for(const {path,input:field} of fields){
    if(path[0]==='name')input.name[path[1]]=field.value;
    else input[path[0]]=field.value;
  }
  return input;
}
function structuralInput() {
  if(kind==='context_create')return contextInput();
  if(kind==='node_create')return conceptInput();
  if(kind==='node_remove')return {id:nodeId};
  if(kind.startsWith('link'))return relationshipInput();
  const input={scenario:scenarioId,id:nodeId};
  for(const {path,input:field} of fields){
    if(path.length===1)input[path[0]]=field.type==='number'?Number(field.value):field.value;
    else (input[path[0]]??={})[path[1]]=field.value;
  }
  return input;
}
function blocked() {
  if(ctx.state.offline)return 'offline';
  if(Object.keys(ctx.state.drafts).length)return 'model_edits_drafts';
  if(ctx.state.proposal)return 'model_edits_proposal';
  return null;
}
function invalidate() {
  candidate=null;referencePaths=[];referencePage=null;referenceError=null;$('#concept-remove-references')?.replaceChildren();referenceControls();
  $('#model-edit-save').disabled=true;
  $('#model-edit-review').hidden=true;
  $('#model-edit-status').textContent='';
}
function field(parent,path,title,value,multiline=false,lang=null,options=null) {
  const label=document.createElement('label');
  const input=document.createElement(options?'select':multiline?'textarea':'input');
  input.id=`model-field-${fieldSequence++}`;
  if(options)for(const [id,name] of options){const option=document.createElement('option');option.value=id;option.textContent=name;input.append(option);}
  input.value=value??'';
  if(lang)input.lang=lang;
  if(multiline)input.rows=3;
  label.htmlFor=input.id;label.textContent=title;
  parent.append(label,input);
  fields.push({path,input,label,original:value,options});
}
function readSketch() {
  if(!sketchDraft?.current)return null;
  const value=structuredClone(sketchDraft.current);
  for(const field of fields.filter(field=>field.sketch)){
    const path=field.path.slice(sketchDraft.path.length);let target=value;
    for(const key of path.slice(0,-1))target=target[key]??=(key==='elements'?[]:{});
    target[path.at(-1)]=field.input.value;
  }
  return value;
}
function sketchChange(action,id) {
  if(!sketchDraft||busy)throw new Error(t('invalid_arguments'));
  if(action==='remove_sketch'||action==='keep_sketch'){
    if(!sketchDraft.current)throw new Error(t('invalid_arguments'));
    sketchDraft.removing=action==='remove_sketch';
    sketchDraft.body.disabled=sketchDraft.removing;
    sketchDraft.toggle.dataset.i18n=sketchDraft.removing?'sketch_keep':'sketch_remove';
    sketchDraft.toggle.textContent=t(sketchDraft.toggle.dataset.i18n);
    sketchDraft.notice.hidden=!sketchDraft.removing;
    invalidate();return;
  }
  if(sketchDraft.removing)throw new Error(t('invalid_arguments'));
  if(action==='create'){
    if(sketchDraft.current)throw new Error(t('invalid_arguments'));
    sketchDraft.current=structuredClone(sketchDraft.inherited??{title:sketchDraft.title,elements:[]});
  }else{
    if(!sketchDraft.current)throw new Error(t('invalid_arguments'));
    try{sketchDraft.current=changeSketch(readSketch(),action,id??`element_${crypto.randomUUID().replaceAll('-','')}`);}
    catch(error){throw new Error(t(error.message));}
  }
  sketchDraft.structural=true;invalidate();renderSketch();localize();
  const target=action==='add'?sketchDraft.host.querySelector('fieldset:last-of-type select'):sketchDraft.host.querySelector('button:not(:disabled)');
  target?.focus();
}
function renderSketch() {
  const {host,path,current:sketch}=sketchDraft;
  fields=fields.filter(field=>!field.sketch);host.replaceChildren();
  const title=document.createElement('h3');title.dataset.i18n='ui_sketch';title.textContent=t('ui_sketch');host.append(title);
  const help=document.createElement('p');help.dataset.i18n=kind==='step'?'sketch_edit_occurrence':'sketch_edit_shared';help.textContent=t(help.dataset.i18n);host.append(help);
  function button(parent,key,action,id,disabled=false){
    const control=document.createElement('button');control.type='button';control.dataset.i18n=key;control.textContent=t(key);control.disabled=disabled;
    control.addEventListener('click',()=>{try{sketchChange(typeof action==='function'?action():action,id);}catch(error){status(error.message);}});parent.append(control);return control;
  }
  if(!sketch){button(host,'sketch_create','create');return;}
  sketchDraft.toggle=button(host,'sketch_remove',()=>sketchDraft.removing?'keep_sketch':'remove_sketch');
  const notice=document.createElement('p');notice.className='sketch-removal-notice';notice.setAttribute('role','status');notice.hidden=true;notice.dataset.i18n=kind==='step'?'sketch_remove_occurrence':'sketch_remove_shared';notice.textContent=t(notice.dataset.i18n);host.append(notice);sketchDraft.notice=notice;
  const body=document.createElement('fieldset');body.className='sketch-edit-body';
  const legend=document.createElement('legend');legend.className='sr-only';legend.dataset.i18n='ui_sketch';legend.textContent=t('ui_sketch');body.append(legend);host.append(body);sketchDraft.body=body;
  function bilingual(parent,path,key,value) {
    const group=document.createElement('div');group.className='model-edit-languages';parent.append(group);
    for(const lang of (locale.startsWith('ja')?['ja','en']:['en','ja'])){
      const column=document.createElement('div');column.dataset.lang=lang;group.append(column);
      field(column,[...path,lang],`${t(key)} · ${lang==='en'?'English':'日本語'}`,value?.[lang],true,lang);
      Object.assign(fields.at(-1),{sketch:true,sketchLabel:key});fields.at(-1).input.rows=2;
    }
  }
  bilingual(body,[...path,'title'],'sketch_title',sketch.title);
  for(const [index,item] of sketch.elements.entries()){
    const group=document.createElement('fieldset');group.className='sketch-edit-element';
    const legend=document.createElement('legend');legend.dataset.sketchIndex=String(index+1);legend.textContent=t('sketch_element_number',{n:index+1});group.append(legend);body.append(group);
    const itemPath=[...path,'elements',String(index)];
    field(group,[...itemPath,'kind'],t('sketch_element_kind'),item.kind,false,null,['text','field','action'].map(id=>[id,t('sketch_kind_'+id)]));
    Object.assign(fields.at(-1),{sketch:true,sketchOption:true});
    bilingual(group,[...itemPath,'label'],'sketch_label',item.label);
    bilingual(group,[...itemPath,'value'],'sketch_value',item.value);
    const controls=document.createElement('div');controls.className='sketch-edit-actions';group.append(controls);
    button(controls,'sketch_move_up','up',item.id,index===0);button(controls,'sketch_move_down','down',item.id,index===sketch.elements.length-1);button(controls,'sketch_remove_element','remove',item.id);
  }
  button(body,'sketch_add_element','add',undefined,sketch.elements.length>=32);
  const limit=document.createElement('p');limit.dataset.i18n='sketch_structure_help';limit.textContent=t('sketch_structure_help');host.append(limit);
}
function setBusy(value) {
  busy=value;
  $('#model-edit-fields').disabled=value;
  $('#model-edit-validate').disabled=value;
  $('#model-edit-save').disabled=value||!candidate;
  referenceControls();
}
function referenceControls(){
  const pager=$('#concept-reference-pages');if(!pager)return;
  pager.hidden=!referencePage;
  $('#concept-reference-previous').disabled=busy||!referencePage||referencePage.offset===0;
  $('#concept-reference-next').disabled=busy||!referencePage||referencePage.offset+referencePage.paths.length>=referencePage.total;
}
async function loadReferences(offset){
  referenceError=null;
  try{
    referencePage=await ctx.api('/api/concepts/references',{revision:base.revision,id:nodeId,offset,limit:50});
    referencePaths=referencePage.paths;
  }catch(error){referencePage=null;referencePaths=[];referenceError=error;throw error;}
  finally{localize();referenceControls();}
}
async function referenceTurn(direction){
  if(busy||kind!=='node_remove'||!referencePage||!['next','previous'].includes(direction))throw new Error(t('invalid_arguments'));
  const offset=referencePage.offset+(direction==='next'?referencePage.limit:-referencePage.limit);
  if(offset<0||offset>=referencePage.total)throw new Error(t('invalid_arguments'));
  const reason=blocked();if(reason){status(t(reason));throw new Error(t(reason));}
  setBusy(true);
  try{await loadReferences(offset);}catch(error){status(error.message);throw error;}
  finally{setBusy(false);}
  if($('#model-edit-dialog').open)$('#concept-reference-summary').focus();
}
function status(message) {$('#model-edit-status').textContent=message;}
function edits() {
  const result=fields.filter(field=>!(field.sketch&&(sketchDraft?.structural||sketchDraft?.removing))).filter(({input,original,created})=>created||input.value!==String(original??''))
    .map(({path,input})=>({path,value:input.type==='number'?Number(input.value):input.value}));
  if(sketchDraft?.removing){if(sketchDraft.authored)result.push({path:sketchDraft.path,remove:true});}
  else if(sketchDraft?.structural)result.push({path:sketchDraft.path,value:readSketch()});
  return result;
}
function relationshipInput() {
  if(kind==='link_remove')return {id:nodeId};
  const input={label:{}};
  for(const field of fields){
    if(field.path.length===1)input[field.path[0]]=field.input.value;
    else if(field.path[0]==='label')input.label[field.path[1]]=field.input.value;
  }
  return input;
}
async function validate(event) {
  event.preventDefault();
  if(busy)return;
  invalidate();
  const reason=blocked();if(reason){status(t(reason));return;}
  if(fields.some(({input})=>!input.checkValidity())){status(t('invalid_edit_value'));return;}
  const changes=edits();
  const structural=creates(kind)||removes(kind);
  if(!structural&&!changes.length){status(t('model_edits_empty'));return;}
  setBusy(true);status(t('working'));
  try {
    const endpoint=kind==='context_create'?'/api/contexts/create/preview':kind==='node_create'?'/api/concepts/create/preview':kind==='node_remove'?'/api/concepts/remove/preview':scenarioKind(kind)?`/api/scenarios/${scenarioKind(kind)==='step'?'steps':'transitions'}/${creates(kind)?'create':'remove'}/preview`:`/api/relationships/${creates(kind)?'create':'remove'}/preview`;
    candidate=await ctx.api(structural?endpoint:'/api/edits/preview',structural?{revision:base.revision,...structuralInput()}:{revision:base.revision,edits:changes});
    const sources=$('#model-edit-sources');sources.replaceChildren();
    for(const [file,source] of Object.entries(candidate.changes)) {
      const title=document.createElement('h3');title.textContent=file;
      const code=document.createElement('pre');code.textContent=source;code.tabIndex=0;
      sources.append(title,code);
    }
    $('#model-edit-review').hidden=false;
    status(t('model_edits_ready'));
  } catch(error){candidate=null;
    if(kind==='node_remove'&&error.code==='concept_referenced'){
      try{await loadReferences(0);}catch(referenceFailure){status(referenceFailure.message);}
    }else status(error.message);
  }
  finally{setBusy(false);}
}
async function save() {
  if(busy||!candidate)return;
  const reason=blocked();if(reason){status(t(reason));return;}
  setBusy(true);status(t('working'));
  try {
    const result=await ctx.api('/api/changes/save',{revision:candidate.revision,changes:candidate.changes});
    await ctx.setSnapshot(result);if(kind==='context_create')ctx.selectContext?.(contextInput().id);$('#model-edit-dialog').close();ctx.toast(t('model_edits_saved'));
  }catch(error){status(error.message);}
  finally{setBusy(false);}
}
function addProperty() {
  const key=$('#model-edit-key').value.trim();
  if(!key||fields.some(item=>item.path[2]==='properties'&&item.path[3]===key)){
    status(t('duplicate_property'));return;
  }
  const value=$('#model-edit-value').value;
  field($('#model-edit-properties'),['nodes',nodeId,'properties',key],key,undefined);
  fields.at(-1).created=true;fields.at(-1).input.value=value;
  $('#model-edit-key').value='';$('#model-edit-value').value='';
  invalidate();fields.at(-1).input.focus();
}
export function open(context,id,targetKind='node',scope='') {
  if(busy)return;
  ctx=context;
  const reason=blocked();if(reason){ctx.toast(t(reason));return;}
  const model=ctx.state.snapshot.model;
  const creating=creates(targetKind),scenarioType=scenarioKind(targetKind),scenario=model.scenarios?.[scope];
  let node;
  if(targetKind==='context_create')node={name:{en:'',ja:''}};
  else if(targetKind==='context')node=Object.hasOwn(model.contexts,id)?{name:model.contexts[id]}:null;
  else if(targetKind==='node_create'){
    const focusedIntent=model.nodes[ctx.state.intent]?.kind==='intent'?model.nodes[ctx.state.intent]:null;
    const context=focusedIntent?.context??(Object.hasOwn(model.contexts,ctx.state.context)?ctx.state.context:Object.keys(model.contexts)[0]);
    if(!context){ctx.toast(t('concept_context_needed'));return;}
    node={kind:'command',context,intent:model.nodes[ctx.state.intent]?.kind==='intent'?ctx.state.intent:'',name:{en:'',ja:''},description:{en:'',ja:''},properties:{}};
  }
  else if(targetKind==='link_create')node={from:id,to:Object.keys(model.nodes).find(other=>other!==id)??id,label:{en:'',ja:''}};
  else if(targetKind==='step_create'&&scenario)node={node:id,order:Math.min(100000,Object.values(scenario.steps).reduce((max,step)=>Math.max(max,step.order),0)+1),description:{en:'',ja:''}};
  else if(targetKind==='transition_create'&&scenario)node={from:id,to:Object.keys(scenario.steps).find(other=>other!==id)??id,label:{en:'',ja:''}};
  else if(scenarioType)node=scenario?.[scenarioType==='step'?'steps':'transitions'][id];
  else node=model[['link','link_remove'].includes(targetKind)?'links':'nodes'][id];
  if(!node)return;
  kind=targetKind;scenarioId=scope;sketchDraft=null;fieldSequence=0;
  base=ctx.state.snapshot;nodeId=creating?`${targetKind==='context_create'?'context':targetKind==='node_create'?'concept':scenarioType??'link'}_${crypto.randomUUID().replaceAll('-','')}`:id;fields=[];
  if(!initialized){
    initialized=true;
    $('#model-edit-dialog').addEventListener('close',()=>{
      if($('#model-edit-dialog').open)return;
      if(kind==='context_create'){$('#add-context')?.focus();return;}
      if(kind==='context'){$('#edit-context')?.focus();return;}
      if(kind==='node_create'){$('#add-concept')?.focus();return;}
      if(kind==='node_remove'){(ctx.state.snapshot.model.nodes[nodeId]?$('#remove-concept'):$('#add-concept'))?.focus();return;}
      if(['link_create','link_remove'].includes(kind)){
        const remove=[...document.querySelectorAll('[data-remove-link]')].find(button=>button.dataset.removeLink===nodeId);
        (kind==='link_remove'&&remove?remove:$('#add-relationship'))?.focus();return;
      }
      if(scenarioKind(kind)&&(creates(kind)||removes(kind))){$('#scenario-add-step')?.focus();return;}
      const step=[...document.querySelectorAll('[data-edit-step]')].find(button=>button.dataset.editStep===nodeId);
      if(kind==='step'&&step){step.focus();return;}
      const transition=[...document.querySelectorAll('[data-edit-transition]')].find(button=>button.dataset.editTransition===nodeId);
      if(kind==='transition'&&transition){transition.focus();return;}
      const relationship=[...document.querySelectorAll('[data-edit-link]')].find(button=>button.dataset.editLink===nodeId);
      (kind==='link'&&relationship?relationship:$('#edit-card'))?.focus();
    });
    $('#model-edit-close').addEventListener('click',()=>$('#model-edit-dialog').close());
    $('#model-edit-form').addEventListener('submit',validate);
    $('#model-edit-form').addEventListener('input',invalidate);
    $('#model-edit-save').addEventListener('click',save);
    $('#model-edit-add').addEventListener('click',addProperty);
  }
  const values=$('#model-edit-values'),properties=$('#model-edit-properties');
  values.replaceChildren();properties.replaceChildren();
  const languages=locale.startsWith('ja')?['ja','en']:['en','ja'];
  $('#model-edit-title').dataset.i18n={context:'edit_context',context_create:'add_context',node_create:'add_concept',node_remove:'remove_concept',link_create:'add_relationship',link_remove:'remove_relationship',step:'edit_step',step_create:'add_step',step_remove:'remove_step',transition:'edit_transition',transition_create:'add_transition',transition_remove:'remove_transition',link:'edit_relationship'}[kind]??'edit_card';
  $('#model-edit-save').dataset.i18n={context_create:'create_context',node_create:'create_concept',node_remove:'remove_concept',link_create:'create_relationship',link_remove:'remove_relationship',step_create:'add_step',step_remove:'remove_step',transition_create:'add_transition',transition_remove:'remove_transition'}[kind]??'save_model_edits';
  $('#model-edit-validate').dataset.i18n=removes(kind)?'review_removal':'validate_model_edits';
  $('#model-edit-fields .property-add').hidden=kind!=='node';
  if(kind==='node_create'){
    const types=['principal','intent','command','event','service','aggregate','entity','api','view','policy','read_model','value_object','external_system','event_handler'];
    const selections=[['kind','concept_type',types.map(id=>[id,t(id)]),node.kind],['context','concept_context',Object.entries(model.contexts).map(([id,name])=>[id,`${label(name)} · ${id}`]),node.context],['intent','concept_intent',[['',t('concept_shared')],...Object.entries(model.nodes).filter(([,n])=>n.kind==='intent').map(([id,n])=>[id,`${label(n.name)} · ${id}`])],node.intent],['subscription','concept_subscription',[['',t('concept_no_subscription')],...Object.entries(model.nodes).filter(([,n])=>n.kind==='event').map(([id,n])=>[id,`${label(n.name)} · ${id}`])],'']];
    for(const [key,labelKey,options,value] of selections){field(values,[key],t(labelKey),value,false,null,options);fields.at(-1).labelKey=labelKey;fields.at(-1).conceptOption=key;}
    const help=document.createElement('p');help.dataset.i18n='concept_subscription_help';help.textContent=t('concept_subscription_help');values.append(help);
    const details=document.createElement('details');const summary=document.createElement('summary');summary.dataset.i18n='relationship_source';summary.textContent=t('relationship_source');details.append(summary);
    for(const [key,value,labelKey] of [['id',nodeId,'concept_id_label'],['file','concepts.k','relationship_file']]){field(details,[key],t(labelKey),value);fields.at(-1).labelKey=labelKey;fields.at(-1).input.required=true;if(key==='id')fields.at(-1).input.maxLength=100;}
    values.append(details);
  }
  if(['step','step_create'].includes(kind)){
    const options=Object.entries(base.model.nodes).map(([id,node])=>[id,`${label(node.name)} · ${id}`]);
    field(values,kind==='step_create'?['node']:['scenarios',scope,'steps',id,'node'],t('step_node'),node.node,false,null,options);
    field(values,kind==='step_create'?['order']:['scenarios',scope,'steps',id,'order'],t('step_order'),node.order);
    const input=fields.at(-1).input;input.type='number';input.min='1';input.max='100000';input.step='1';input.required=true;
  }
  if(['link','link_create','transition','transition_create'].includes(kind)){
    const options=scenarioKind(kind)==='transition'?Object.entries(base.model.scenarios[scope].steps).map(([id,step])=>[id,`${step.order} · ${label(base.model.nodes[step.node].name)} · ${id}`]):Object.entries(base.model.nodes).map(([id,node])=>[id,`${label(node.name)} · ${id}`]);
    for(const key of ['from','to'])field(values,creates(kind)?[key]:kind==='transition'?['scenarios',scope,'transitions',id,key]:['links',id,key],t(`${key}_${scenarioKind(kind)==='transition'?'occurrence':'element'}`),node[key],false,null,options);
  }
  for(const key of ['context','context_create'].includes(kind)?['name']:removes(kind)?[]:scenarioKind(kind)==='step'?['description']:['link','link_create','transition','transition_create'].includes(kind)?['label']:['name','description']){
    const group=document.createElement('div');group.className='model-edit-languages';values.append(group);
    for(const lang of languages){
      const column=document.createElement('div');column.dataset.lang=lang;group.append(column);
      field(column,creates(kind)?[key,lang]:kind==='context'?['contexts',id,lang]:['step','transition'].includes(kind)?['scenarios',scope,kind==='step'?'steps':'transitions',id,key,lang]:[kind==='link'?'links':'nodes',id,key,lang],`${t(key==='label'?'relationship_label':key)} · ${lang==='en'?'English':'日本語'}`,node[key]?.[lang],key==='description',lang);
      if(['context','context_create'].includes(kind)&&lang==='en')fields.at(-1).input.required=true;
    }
  }
  if(kind==='context_create'){
    const details=document.createElement('details');
    const summary=document.createElement('summary');summary.dataset.i18n='relationship_source';summary.textContent=t('relationship_source');details.append(summary);
    for(const [key,value,labelKey] of [['id',nodeId,'context_id_label'],['file','contexts.k','relationship_file']]){
      field(details,[key],t(labelKey),value);const item=fields.at(-1);item.labelKey=labelKey;item.input.required=true;if(key==='id')item.input.maxLength=120;
    }
    values.append(details);
  }
  if(kind==='link_create'){
    const details=document.createElement('details');details.className='relationship-source';
    const summary=document.createElement('summary');summary.dataset.i18n='relationship_source';summary.textContent=t('relationship_source');details.append(summary);
    const help=document.createElement('p');help.dataset.i18n='relationship_source_help';help.textContent=t('relationship_source_help');details.append(help);
    for(const [key,value,labelKey] of [['id',nodeId,'relationship_id_label'],['file','relationships.k','relationship_file']]){
      field(details,[key],t(labelKey),value);const item=fields.at(-1);item.labelKey=labelKey;item.input.required=true;
      if(key==='id')item.input.maxLength=120;
    }
    values.append(details);
  }
  if(scenarioKind(kind)&&creating){
    const details=document.createElement('details');
    const summary=document.createElement('summary');summary.dataset.i18n='relationship_source';summary.textContent=t('relationship_source');details.append(summary);
    field(details,['id'],t('scenario_item_id'),nodeId);const item=fields.at(-1);item.labelKey='scenario_item_id';item.input.required=true;item.input.maxLength=120;values.append(details);
  }
  if(scenarioKind(kind)&&removes(kind)){
    const summary=document.createElement('p');summary.id='scenario-remove-summary';
    const help=document.createElement('p');help.id='scenario-remove-help';values.append(summary,help);
  }
  if(kind==='node_remove'){
    const summary=document.createElement('p');summary.id='concept-remove-summary';
    const help=document.createElement('p');help.dataset.i18n='concept_remove_help';help.textContent=t('concept_remove_help');
    const pager=document.createElement('div');pager.id='concept-reference-pages';pager.hidden=true;
    const count=document.createElement('p');count.id='concept-reference-summary';count.tabIndex=-1;count.setAttribute('role','status');pager.append(count);
    for(const direction of ['previous','next']){
      const button=document.createElement('button');button.type='button';button.id='concept-reference-'+direction;button.dataset.i18n='concept_references_'+direction;
      button.addEventListener('click',()=>{referenceTurn(direction).catch(()=>{});});pager.append(button);
    }
    const refs=document.createElement('ul');refs.id='concept-remove-references';values.append(summary,help,pager,refs);
  }
  if(kind==='link_remove'){
    const summary=document.createElement('p');summary.id='relationship-remove-summary';
    const help=document.createElement('p');help.dataset.i18n='relationship_remove_help';help.textContent=t('relationship_remove_help');values.append(summary,help);
  }
  if((kind==='node'&&node.kind==='view')||(kind==='step'&&model.nodes[node.node]?.kind==='view')){
    const host=document.createElement('section');host.className='sketch-edit-section';values.append(host);
    const concept=kind==='step'?model.nodes[node.node]:node;
    sketchDraft={host,path:kind==='step'?['scenarios',scope,'steps',id,'sketch']:['nodes',id,'sketch'],current:node.sketch?structuredClone(node.sketch):null,inherited:kind==='step'?concept.sketch:null,title:concept.name,structural:false,authored:Boolean(node.sketch),removing:false};renderSketch();
  }
  for(const [key,value] of Object.entries(kind==='node'?node.properties||{}:{}))field(properties,['nodes',id,'properties',key],key,value);
  $('#model-edit-key').value='';$('#model-edit-value').value='';
  invalidate();setBusy(false);
  $('#model-edit-dialog').showModal();localize();fields[0]?.input.focus();
}

export function formState() {
  return {open:$('#model-edit-dialog').open,node:kind==='node'?nodeId??null:null,target:{kind,id:creates(kind)?(fields.find(field=>field.path.length===1&&field.path[0]==='id')?.input.value??nodeId):nodeId??null,...(scenarioId?{scenario:scenarioId}:{})},revision:base?.revision??null,busy,ready:$('#model-edit-dialog').open&&Boolean(candidate),status:$('#model-edit-status').textContent,
    references:referencePage?structuredClone(referencePage):null,
    sketch:sketchDraft?{path:sketchDraft.path,value:readSketch(),structural:sketchDraft.structural,removing:sketchDraft.removing}:null,
    fields:fields.map(({path,input,options})=>({id:input.id,path,value:input.value,...(options?{options:[...input.options].map(option=>({value:option.value,label:option.textContent}))}:{})}))};
}
export async function control(context,action,args) {
  if(action==='card_edit_state')return formState();
  if(busy)throw new Error(t('working'));
  const openKinds={context_edit_open:'context',context_create_open:'context_create',concept_create_open:'node_create',concept_remove_open:'node_remove',card_edit_open:'node',relationship_edit_open:'link',relationship_create_open:'link_create',relationship_remove_open:'link_remove',step_edit_open:'step',transition_edit_open:'transition',step_create_open:'step_create',step_remove_open:'step_remove',transition_create_open:'transition_create',transition_remove_open:'transition_remove'};
  if(Object.hasOwn(openKinds,action)){
    ctx=context;const reason=blocked();if(reason)throw new Error(t(reason));
    const kind=openKinds[action];open(context,args.value,kind,scenarioKind(kind)?args.id:'');return formState();
  }
  if(!$('#model-edit-dialog').open)throw new Error(t('invalid_arguments'));
  switch(action){
    case 'concept_references_page':await referenceTurn(args.value);break;
    case 'card_edit_close':$('#model-edit-dialog').close();break;
    case 'card_edit_set':{
      const field=fields.find(field=>field.input.id===args.id);
      if(!field||field.input.matches(':disabled')||(field.options&&!field.options.some(([id])=>id===args.value)))throw new Error(t('invalid_arguments'));
      field.input.value=args.value;invalidate();break;
    }
    case 'card_edit_sketch':sketchChange(args.value,args.id);break;
    case 'card_edit_property':{
      if(kind!=='node')throw new Error(t('invalid_arguments'));
      $('#model-edit-key').value=args.id;$('#model-edit-value').value=args.value;
      const count=fields.length;addProperty();
      if(fields.length===count)throw new Error($('#model-edit-status').textContent);
      break;
    }
    case 'card_edit_validate':
      await validate({preventDefault(){}});
      if(!candidate)throw new Error($('#model-edit-status').textContent);
      break;
    case 'card_edit_save':
      if(!candidate)throw new Error(t('model_edits_empty'));
      await save();
      if($('#model-edit-dialog').open)throw new Error($('#model-edit-status').textContent);
      break;
    default:throw new Error(t('invalid_arguments'));
  }
  return formState();
}


export function localize() {
  if(!$('#model-edit-dialog').open)return;
  translate($('#model-edit-dialog'));
  for(const legend of document.querySelectorAll('[data-sketch-index]'))legend.textContent=t('sketch_element_number',{n:legend.dataset.sketchIndex});
  if(kind==='node_remove'){
    $('#concept-remove-summary').textContent=`${label(base.model.nodes[nodeId].name)} · ${nodeId}`;
    const list=$('#concept-remove-references');list.replaceChildren();
    for(const [section,id,...path] of referencePaths){
      const owner=base.model[section]?.[id];const item=document.createElement('li');
      item.textContent=`${t('concept_reference_'+section)}: ${label(owner?.name??owner?.label)} · ${id} / ${path.join(' / ')}`;list.append(item);
    }
    if(referencePage){$('#concept-reference-summary').textContent=t('concept_references_summary',{start:referencePage.total?referencePage.offset+1:0,end:referencePage.offset+referencePaths.length,total:referencePage.total});status(t('concept_referenced'));}
    if(referenceError)status(referenceError.code?t(referenceError.code):referenceError.message);
    referenceControls();
  }
  if(kind==='link_remove'){
    const link=base.model.links[nodeId];
    $('#relationship-remove-summary').textContent=`${label(base.model.nodes[link.from]?.name)} → ${label(base.model.nodes[link.to]?.name)} · ${label(link.label)}`;
  }
  if(scenarioKind(kind)&&removes(kind)){
    const scenario=base.model.scenarios[scenarioId];
    if(kind==='step_remove'){
      const step=scenario.steps[nodeId];const count=Object.values(scenario.transitions).filter(edge=>edge.from===nodeId||edge.to===nodeId).length;
      $('#scenario-remove-summary').textContent=`${step.order} · ${label(base.model.nodes[step.node].name)} · ${nodeId}`;
      $('#scenario-remove-help').textContent=t(count===1?'remove_step_one':'remove_step_help',{n:count});
    }else{
      const edge=scenario.transitions[nodeId];$('#scenario-remove-summary').textContent=`${edge.from} → ${edge.to} · ${label(edge.label)}`;
      $('#scenario-remove-help').textContent=t('remove_transition_help');
    }
  }
  const first=locale.startsWith('ja')?'ja':'en';
  for(const group of document.querySelectorAll('.model-edit-languages')){
    const columns=[...group.children];
    columns.sort((left,right)=>(left.dataset.lang===first?-1:1)-(right.dataset.lang===first?-1:1));
    group.append(...columns);
  }
  for(const field of fields){
    if(field.labelKey)field.label.textContent=t(field.labelKey);
    if(field.input.lang){
      const lang=field.input.lang;const key=kind==='context'?'name':field.path.at(-2);field.label.textContent=`${t(field.sketchLabel??(key==='label'?'relationship_label':key))} · ${lang==='en'?'English':'日本語'}`;
    }
  }
  for(const field of fields.filter(field=>field.options)){
    if(field.sketchOption){field.label.textContent=t('sketch_element_kind');for(const option of field.input.options)option.textContent=t('sketch_kind_'+option.value);continue;}
    if(field.conceptOption){
      field.label.textContent=t(field.labelKey);
      for(const option of field.input.options){
        const key=field.conceptOption;
        option.textContent=key==='kind'?t(option.value):key==='context'?`${label(base.model.contexts[option.value])} · ${option.value}`:option.value?`${label(base.model.nodes[option.value].name)} · ${option.value}`:t(key==='intent'?'concept_shared':'concept_no_subscription');
      }
      continue;
    }
    field.label.textContent=t(field.path.at(-1)==='node'?'step_node':`${field.path.at(-1)}_${scenarioKind(kind)==='transition'?'occurrence':'element'}`);
    for(const option of field.input.options){
      const step=scenarioKind(kind)==='transition'?base.model.scenarios[scenarioId].steps[option.value]:null;
      option.textContent=step?`${step.order} · ${label(base.model.nodes[step.node].name)} · ${option.value}`:`${label(base.model.nodes[option.value].name)} · ${option.value}`;
    }
  }
  for(const field of fields.filter(field=>field.input.type==='number'))field.label.textContent=t('step_order');
  if(candidate&&!busy)status(t('model_edits_ready'));
}
