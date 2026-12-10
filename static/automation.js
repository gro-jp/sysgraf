// Native WebMCP is progressive enhancement; the acknowledged bridge works without it.
export async function connect({control,viewState,api,apiPath,setSnapshot,toast,t,onResult=()=>{}}) {
  const {tools}=await api('/api/tools');
  const lifetime=new AbortController();
  let client=(await api('/api/browser/register',{})).client;
  let stopped=false;
  const disconnect=()=>{
    if(stopped)return;
    stopped=true;lifetime.abort();
    navigator.sendBeacon(apiPath(`/api/browser/${client}/unregister`),new Blob(['{}'],{type:'application/json'}));
  };
  window.addEventListener('pagehide',disconnect,{once:true});
  window.addEventListener('beforeunload',disconnect,{once:true});
  window.addEventListener('pageshow',event=>{if(event.persisted)location.reload();});
  const call=async(name,args={},options={})=>{
    options.signal?.throwIfAborted();
    const definition=tools.find(tool=>tool.name===name);
    if(!definition)throw new Error(t('invalid_arguments'));
    // All entry points validate the same published schema before touching the UI.
    const schema=definition.inputSchema;
    if(!args||Array.isArray(args)||typeof args!=='object')throw new Error(t('invalid_arguments'));
    for(const key of schema.required)if(!(key in args))throw new Error(t('invalid_arguments'));
    for(const [key,value] of Object.entries(args)){
      const rule=schema.properties[key];
      if(!rule||typeof value!==rule.type||(rule.enum&&!rule.enum.includes(value)))throw new Error(t('invalid_arguments'));
    }
    toast(t('automation_action',{name}));
    if(name.startsWith('browser_')&&name!=='browser_list') {
      if(args.project&&args.project!==viewState().project)throw new Error(t('browser_unavailable'));
      if(args.client&&args.client!==client)throw new Error(t('browser_unavailable'));
      const result=await control({...args,action:name==='browser_control'?args.action:name.slice(8)});
      if(result.navigate&&!options.deferNavigation)setTimeout(()=>location.assign(result.navigate),100);
      return result;
    }
    const response=await fetch(apiPath('/api/tools/call'),{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({name,arguments:args}),signal:options.signal});
    const result=await response.json();
    if(!response.ok)throw new Error(t(result.error)+'\n'+result.detail);
    if((name==='model_save'||name==='proposal_apply'||name==='interview_apply')&&(!args.project||args.project===viewState().project))setSnapshot(result);
    await onResult(name,result);
    return result;
  };
  const facade={get client(){return client;},tools,call,native:false};
  window.sysgraf=facade;
  const native=document.modelContext||navigator.modelContext;
  if(native?.registerTool){
    try {
      for(const tool of tools)await native.registerTool({
        name:tool.name,description:tool.description,inputSchema:tool.inputSchema,
        annotations:{readOnlyHint:tool.annotations.readOnlyHint},
        execute:async(args,options={})=>{
          try {return {content:[{type:'text',text:JSON.stringify(await call(tool.name,args,options))}]};}
          catch(error){return {isError:true,content:[{type:'text',text:error.message}]};}
        },
      },{signal:lifetime.signal});
      facade.native=true;
    }catch{lifetime.abort();}
  }

  const tick=async()=>{
    if(stopped)return;
    try {
      const {commands}=await api(`/api/browser/${client}/poll`,viewState());
      for(const command of commands){
        let result;
        try {result=await call('browser_control',command.arguments,{deferNavigation:true});}
        catch(error){result={error:error.message};}
        await api(`/api/browser/${client}/ack`,{id:command.id,result});
        if(result.navigate){location.assign(result.navigate);return;}
      }
    }catch(error){
      if(error.code==='browser_unavailable'){
        try{client=(await api('/api/browser/register',{})).client;}catch{}
      }
    }
    if(!stopped)setTimeout(tick,750);
  };
  tick();
  return facade;
}
