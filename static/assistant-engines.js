// Application preference and per-discussion selection deliberately have separate
// lifetimes. A preference change never retargets an existing discussion.
const $=selector=>document.querySelector(selector);
export function create(ctx){
  let preferences=null,selected=null,conversation='',explicit=false,loading=null;
  const names={codex:'Codex CLI',agy:'AGY CLI',claude:'Claude Code CLI'};
  const stored=id=>ctx.storageGet?.('sysgraf.assistant.'+id,'');
  function render(){
    if(!preferences)return;
    for(const [selector,value] of [['#preferred-engine',preferences.engine],['#assistant-engine',selected??preferences.engine]]){
      const select=$(selector);if(!select)continue;select.replaceChildren();
      for(const engine of preferences.engines)select.add(new Option(engine.name+(engine.available?'':` · ${ctx.t('engine_unavailable_label')}`),engine.id));
      select.value=value;
    }
    if($('#assistant-engine-name'))$('#assistant-engine-name').textContent=names[selected??preferences.engine];
    if($('#assistant-engine-note'))$('#assistant-engine-note').textContent=ctx.t(explicit||selected!==preferences.engine?'engine_session_override':'engine_using_default',{engine:names[preferences.engine]});
  }
  async function load(){
    loading??=ctx.api('/api/preferences').then(value=>{preferences=value;if(!selected||(!explicit&&!conversation))selected=value.engine;render();return value;}).finally(()=>{loading=null;});
    return loading;
  }
  async function select(engine){
    await load();
    if(!Object.hasOwn(names,engine))throw new Error(ctx.t('invalid_arguments'));
    selected=engine;explicit=true;
    if(conversation)ctx.storageSet?.('sysgraf.assistant.'+conversation,engine);
    render();return selected;
  }
  async function reset(){await load();conversation='';explicit=false;selected=preferences.engine;render();}
  async function restore(id,engine){
    await load();
    if(conversation===id)return;
    conversation=id;
    const saved=stored(id);
    selected=Object.hasOwn(names,saved)?saved:Object.hasOwn(names,engine)?engine:preferences.engine;
    explicit=Object.hasOwn(names,saved)||Object.hasOwn(names,engine);
    render();
  }
  async function open(){
    $('#preferences-dialog').showModal();$('#preferences-status').textContent=ctx.t('loading');
    try{await load();$('#preferences-status').textContent='';$('#preferred-engine').focus();}
    catch(error){$('#preferences-status').textContent=error.message;}
  }
  $('#close-preferences').addEventListener('click',()=>$('#preferences-dialog').close());
  $('#preferences-form').addEventListener('submit',async event=>{
    event.preventDefault();const button=$('#save-preferences');button.disabled=true;
    try{
      preferences=await ctx.api('/api/preferences',{engine:$('#preferred-engine').value,revision:preferences.revision});
      if(!explicit&&!conversation)selected=preferences.engine;
      render();$('#preferences-status').textContent=ctx.t('preferences_saved');
    }catch(error){$('#preferences-status').textContent=error.message;}
    finally{button.disabled=false;}
  });
  $('#assistant-engine')?.addEventListener('change',event=>select(event.target.value).catch(error=>ctx.toast(error.message)));
  return {open,load,select,reset,restore,localize:render,
    start(id){conversation=id;ctx.storageSet?.('sysgraf.assistant.'+id,selected);},
    async input(){await load();return {engine:selected};},
    get engine(){return selected;},get preferred(){return preferences?.engine;},
  };
}
