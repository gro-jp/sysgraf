const $=selector=>document.querySelector(selector);
const el=(tag,text='',className='')=>{const node=document.createElement(tag);node.textContent=text;node.className=className;return node;};
export function create(ctx){
  let id=ctx.storageGet('sysgraf.refinement',''),record=null,records=[],sequence=0,rendered='',restoredId='';
  if(typeof id!=='string')id='';
  function controls(){
    const select=$('#refinement-conversation');select.replaceChildren(new Option(ctx.t('refinement_new_option'),''));
    for(const item of records)select.add(new Option(item.turns[0]?.request??ctx.t('refinement_untitled'),item.id));
    select.value=id;select.disabled=ctx.busy();$('#new-refinement').disabled=ctx.busy();
  }
  function render(){
    controls();
    if(!ctx.active())return;
    const hasHistory=Boolean(record?.turns.length),key=`${id}:${hasHistory}`;
    $('#chat-panel').classList.toggle('has-discussion',hasHistory);
    $('#suggestions').hidden=hasHistory;
    if(rendered!==key){$('#refinement-scope-details').open=!hasHistory;rendered=key;}
    const root=$('#chat-messages');root.replaceChildren();
    for(const turn of record?.turns??[]){
      root.append(el('div',turn.request,'message user'));
      const response=el('div','','message');
      if(turn.engine)response.append(el('p',turn.engine==='claude'?'Claude Code CLI':turn.engine==='agy'?'AGY CLI':'Codex CLI','refinement-turn-engine'));
      response.append(el('p',ctx.t('refinement_turn',{status:ctx.t('refinement_status_'+turn.status),revision:turn.revision.slice(0,12)}),'refinement-turn-meta'));
      response.append(el('p',turn.status==='running'?ctx.t('generating'):turn.status==='interrupted'?ctx.t('proposal_interrupted'):turn.status==='failed'?ctx.t(turn.summary):turn.summary));
      if(turn.status==='ready'){
        const review=el('button',ctx.t('review_proposed_source'),'text-button');review.type='button';
        review.addEventListener('click',async()=>{try{await ctx.review(await ctx.api(`/api/jobs/${turn.id}`));}catch(error){ctx.toast(error.message);}});
        response.append(review);
      }
      root.append(response);
    }
  }
  async function refresh({restore=false}={}){
    const token=++sequence;
    const result=await ctx.api('/api/refinements');
    if(token!==sequence)return;
    records=result.conversations;
    record=records.find(item=>item.id===id)??null;
    if(id&&!record){id='';ctx.storageSet('sysgraf.refinement','');}
    if(restore&&record?.turns.length&&restoredId!==id){
      await ctx.restoreScope(record.turns.at(-1).scope);
      if(token!==sequence)return;
      restoredId=id;
    }
    if(restore)await ctx.restoreEngine?.(id,record?.turns.at(-1)?.engine);
    render();
    if(restore&&record?.turns.length){
      const last=record.turns.at(-1);
      if(last.status==='ready'){
        const job=await ctx.api(`/api/jobs/${last.id}`);
        if(token===sequence&&job.status==='ready')ctx.preview(job.model,job);
      }else if(last.status==='running')ctx.resume(last.id);
    }
    return record;
  }
  async function select(next){
    if(ctx.busy())throw new Error(ctx.t('busy'));
    if(next&&!records.some(item=>item.id===next))throw new Error(ctx.t('not_found'));
    id=next;restoredId='';ctx.storageSet('sysgraf.refinement',id);record=null;
    ctx.clearPreview();
    if(!next)await ctx.newDiscussion?.();
    await refresh({restore:true});
  }
  $('#refinement-conversation').addEventListener('change',event=>select(event.target.value).catch(error=>ctx.toast(error.message)));
  $('#new-refinement').addEventListener('click',()=>select('').catch(error=>ctx.toast(error.message)));
  return {
    async open(){await refresh({restore:true});},
    async input(){
      if(!id){record=await ctx.api('/api/refinements',{});id=record.id;ctx.startEngine?.(id);records.unshift(record);ctx.storageSet('sysgraf.refinement',id);controls();}
      return {conversation:id};
    },
    refresh,select,controls,
    localize(){if(!ctx.busy())render();else controls();},
    get id(){return id;},
  };
}
