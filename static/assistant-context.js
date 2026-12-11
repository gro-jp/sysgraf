// Infer a new conversation's focus; never mutate a recorded conversation scope.
const own=(values,id)=>values&&Object.hasOwn(values,id)?values[id]:undefined;
const modelOf=state=>state.snapshot?.model??state.model??{};
export function inferScope(state){
  const model=modelOf(state),nodes=model.nodes??{};
  const isIntent=id=>own(nodes,id)?.kind==='intent';
  const scenario=state.view==='swimlane'?own(model.scenarios,state.scenario):null;
  if(isIntent(scenario?.intent))return {kind:'intent',id:scenario.intent};
  if(isIntent(state.intent))return {kind:'intent',id:state.intent};
  const selected=own(nodes,state.selected);
  if(selected){
    if(selected.kind==='intent')return {kind:'intent',id:state.selected};
    if(isIntent(selected.intent))return {kind:'intent',id:selected.intent};
    return {kind:'node',id:state.selected};
  }
  if(state.context!=='all'&&own(model.contexts,state.context))return {kind:'context',id:state.context};
  return {kind:'project',id:''};
}
export function scopeMismatch(scope,state){
  if(!scope||scope.kind==='project')return false;
  if(scope.kind==='module')return scope.id!==state.file;
  const current=inferScope(state);
  if(scope.kind===current.kind&&scope.id===current.id)return false;
  if(scope.kind==='context'){
    const model=modelOf(state),node=own(model.nodes,current.id);
    if(node?.context===scope.id)return false;
  }
  return true;
}
