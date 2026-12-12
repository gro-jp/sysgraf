import {validArguments} from './tool-schema.js';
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
  const failure=(code,detail='')=>{
    const error=new Error(t(code)+(detail?'\n'+detail:''));
    error.code=code;error.detail=detail;return error;
  };
  const call=async(name,args={},options={})=>{
    options.signal?.throwIfAborted();
    const definition=tools.find(tool=>tool.name===name);
    if(!definition)throw failure('invalid_arguments');
    // All entry points validate the same published schema before touching the UI.
    if(!validArguments(definition.inputSchema,args))throw failure('invalid_arguments');
    // Generic bridge commands inherit the concrete action's read-only annotation.
    const actionDefinition=name==='browser_control'
      ?tools.find(tool=>tool.name===`browser_${args.action}`):definition;
    const acknowledge=()=>{
      if(actionDefinition?.annotations?.readOnlyHint!==true)toast(t('automation_action'));
    };
    if(name.startsWith('browser_')&&name!=='browser_list') {
      if(args.project&&args.project!==viewState().project)throw failure('browser_unavailable');
      if(args.client&&args.client!==client)throw failure('browser_unavailable');
      const result=await control({...args,action:name==='browser_control'?args.action:name.slice(8)});
      acknowledge();
      if(result.navigate&&!options.deferNavigation)setTimeout(()=>location.assign(result.navigate),100);
      return result;
    }
    const request=async(tool,argumentsValue)=>{
      const response=await fetch(apiPath('/api/tools/call'),{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({name:tool,arguments:argumentsValue}),signal:options.signal});
      const result=await response.json();
      if(!response.ok)throw failure(result.error,typeof result.detail==='string'?result.detail:'');
      return result;
    };
    const queued=tools.find(tool=>tool.name==='operation_start')?.inputSchema.properties.tool.enum.includes(name);
    let result;
    if(queued){
      const {project,...argumentsValue}=args;
      const input={tool:name,arguments:argumentsValue,...(project?{project}:{})};
      const {runOperation}=await import('./operation-client.js');
      try {result=await runOperation((tool,value)=>request(tool,{...value,...(project?{project}:{})}),input);}
      catch(error){if(error.code)error.message=t(error.code)+(error.detail?'\n'+error.detail:'');throw error;}
    }else result=await request(name,args);
    if((name==='model_save'||name==='model_changes_save'||name==='model_edits_save'||name==='context_create_save'||name==='concept_create_save'||name==='concept_remove_save'||name==='relationship_create_save'||name==='relationship_remove_save'||['scenario_step_create_save','scenario_step_remove_save','scenario_transition_create_save','scenario_transition_remove_save'].includes(name)||name==='proposal_apply'||name==='interview_apply')&&(!args.project||args.project===viewState().project))await setSnapshot(result);
    await onResult(name,result);
    acknowledge();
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
          catch(error){
            const result={isError:true,content:[{type:'text',text:error.message}]};
            if(typeof error.code==='string')result.structuredContent={
              error:error.code,detail:error.detail||'',
              ...(typeof error.operationId==='string'?{operation_id:error.operationId}:{}),
            };
            return result;
          }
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
