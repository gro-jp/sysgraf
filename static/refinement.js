import {inferScope,scopeMismatch} from './assistant-context.js';
import {draftChanges,proposalChanges} from './changes.js';
import {create as createConversations} from './conversations.js';
const $=selector=>document.querySelector(selector);
const KINDS=['context','intent','node','module','project'];
export function create(ctx){
  const conversations=createConversations({...ctx,review:job=>review(job),restoreScope:scope=>{manual=true;selected={...scope};return refresh();},restoreEngine:(id,engine)=>ctx.engines.restore(id,engine),startEngine:id=>ctx.engines.start(id),newDiscussion:async()=>{manual=false;selected=automatic();await ctx.engines.reset();return refresh();}});
  let selected=null,manual=false,pending=null,key='',sequence=0,reviewed=null;
  const fail=code=>new Error(ctx.t(code));
  const choices=kind=>{
    const model=ctx.state.snapshot.model;
    if(kind==='project')return [['',ctx.t('scope_kind_project')]];
    if(kind==='context')return Object.entries(model.contexts).map(([id,name])=>[id,ctx.label(name)]);
    if(kind==='module')return Object.keys({...ctx.state.snapshot.files,...ctx.state.drafts}).filter(file=>!['schema.k','sysgraf_contract.k'].includes(file)).sort().map(file=>[file,file]);
    return Object.entries(model.nodes).filter(([,node])=>kind==='node'||node.kind==='intent').map(([id,node])=>[id,ctx.label(node.name)]);
  };
  const automatic=()=>inferScope(ctx.state);
  function scopeCues(){
    if(!selected||!ctx.active())return;
    const project=selected.kind==='project';
    $('#chat-panel').dataset.scopeMode=project?'project':'context';
    const name=choices(selected.kind).find(([id])=>id===selected.id)?.[1]??selected.id;
    $('#chat-context').textContent=project?ctx.t('assistant_project_scope'):ctx.t('assistant_context_scope',{name});
    $('#assistant-scope-title').textContent=ctx.t(project?'assistant_project_title':'assistant_context_title');
    $('#assistant-scope-description').textContent=ctx.t(project?'assistant_project_intro':'assistant_context_intro');
    $('#scope-mismatch').hidden=!scopeMismatch(selected,ctx.state);
  }
  function controls(){
    selected??=automatic();
    const kind=$('#refine-scope-kind');kind.replaceChildren();
    for(const value of KINDS)kind.add(new Option(ctx.t('scope_kind_'+value),value));
    kind.value=selected.kind;
    const target=$('#refine-scope-target');target.replaceChildren();
    const options=choices(selected.kind);
    if(!options.some(([id])=>id===selected.id))options.unshift([selected.id,ctx.t('scope_missing_target')]);
    for(const [id,name] of options)target.add(new Option(name,id));
    target.value=selected.id;target.disabled=selected.kind==='project';
    scopeCues();
  }
  function inputs(){
    const drafts=Object.keys(ctx.state.drafts).length?draftChanges(ctx.state.drafts,ctx.state.snapshot.revision).changes:{};
    return {scope:{...selected},revision:ctx.state.snapshot.revision,drafts};
  }
  function show(plan){
    const root=$('#scope-manifest');root.replaceChildren();
    const summary=document.createElement('p');summary.textContent=ctx.t('scope_summary',{editable:plan.editable.length,readonly:plan.read_only.length,omitted:plan.omitted.length});root.append(summary);
    const details=document.createElement('details'),title=document.createElement('summary');title.textContent=ctx.t('scope_files');details.append(title);
    for(const [field,label] of [['editable','scope_editable'],['read_only','scope_readonly'],['omitted','scope_omitted']]){
      const heading=document.createElement('strong');heading.textContent=ctx.t(label);details.append(heading);
      const list=document.createElement('ul');
      for(const file of plan[field]){const item=document.createElement('li');item.textContent=file;list.append(item);}
      if(!plan[field].length){const item=document.createElement('li');item.textContent=ctx.t('scope_none');list.append(item);}
      details.append(list);
    }
    root.append(details);
    if(plan.target.kind==='project'){const note=document.createElement('p');note.textContent=ctx.t('assistant_context_project');root.append(note);}
    const catalog=document.createElement('p');catalog.textContent=ctx.t('scope_catalog');root.append(catalog);
    if(plan.fallback){const note=document.createElement('p');note.textContent=ctx.t('scope_fallback');root.append(note);}
  }
  async function refresh(){
    controls();
    let input;
    try{input=inputs();}catch(error){$('#scope-manifest').textContent=ctx.t(error.message);throw fail(error.message);}
    const next=JSON.stringify(input);
    if(next===key&&pending)return pending;
    key=next;const token=++sequence;
    $('#scope-manifest').textContent=ctx.t('scope_loading');
    pending=(async()=>{
      try{
        const result=await ctx.api('/api/scope',{...input.scope,revision:input.revision,drafts:input.drafts});
        if(token===sequence)show(result.scope);
        return result.scope;
      }catch(error){if(token===sequence){$('#scope-manifest').textContent=error.message;key='';}throw error;}
    })();
    return pending;
  }
  async function select(kind,id){
    if(!KINDS.includes(kind))throw fail('invalid_arguments');
    const options=choices(kind);
    if(id===undefined)id=options.find(([value])=>value===(kind==='context'?ctx.state.context:kind==='intent'?ctx.state.intent:kind==='node'?ctx.state.selected:ctx.state.file))?.[0]??options[0]?.[0]??'';
    if(!options.some(([value])=>value===id))throw fail('scope_target');
    manual=true;selected={kind,id};return refresh();
  }
  function reviewFile(file){
    if(!reviewed)throw fail('not_ready');
    const changes=proposalChanges(reviewed);
    if(!Object.hasOwn(changes,file))throw fail('invalid_arguments');
    $('#proposal-source-file').value=file;
    $('#proposal-before').value=reviewed.originals?.[file]??(reviewed.revision===ctx.state.snapshot.revision?ctx.state.snapshot.files[file]??'':'');
    $('#proposal-after').value=changes[file]??'';
    $('#proposal-source-status').textContent=ctx.t(changes[file]===null?'change_deleted':Object.hasOwn(reviewed.originals||{},file)?'change_modified':'change_added');
  }
  function review(job){
    reviewed=job;
    const changes=proposalChanges(job);
    const select=$('#proposal-source-file');select.replaceChildren();
    for(const file of Object.keys(changes).sort())select.add(new Option(file,file));
    $('#proposal-source-revision').textContent=ctx.t('proposal_base',{revision:job.revision.slice(0,12)});
    reviewFile(select.value);
    if(!$('#proposal-source-dialog').open)$('#proposal-source-dialog').showModal();
    select.focus();
  }
  $('#new-context-discussion').addEventListener('click',()=>conversations.select('').catch(error=>ctx.toast(error.message)));
  $('#refine-scope-kind').addEventListener('change',event=>select(event.target.value).catch(error=>{$('#scope-manifest').textContent=error.message;}));
  $('#refine-scope-target').addEventListener('change',event=>select(selected.kind,event.target.value).catch(error=>{$('#scope-manifest').textContent=error.message;}));
  $('#proposal-source-file').addEventListener('change',event=>reviewFile(event.target.value));
  $('#close-proposal-source').addEventListener('click',()=>$('#proposal-source-dialog').close());
  return {
    async open(){await ctx.engines.load();if(!manual)selected=automatic();$('#refine-scope-controls').hidden=false;await conversations.open();return refresh();},
    async input(){await refresh();return {...inputs(),...await conversations.input(),...await ctx.engines.input()};},
    localize(){if(!$('#refine-scope-controls').hidden)conversations.localize();if(selected)refresh().catch(()=>{});if(reviewed&&$('#proposal-source-dialog').open){const file=$('#proposal-source-file').value;review(reviewed);reviewFile(file);}},
    conversations,
    select,review,reviewFile,scopeCues,
    get scope(){return selected?{...selected}:null;},
  };
}
