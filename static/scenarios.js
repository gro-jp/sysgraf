export function create({state,t,label,storageSet,render,fitView}) {
  const picker=document.querySelector('#scenario');
  const remember=()=>storageSet('sysgraf.scenario',state.scenario);
  function select(id){
    if(id!==''&&!Object.hasOwn(state.model.scenarios||{},id))throw new Error(t('invalid_scenario'));
    state.scenario=id;
    if(id){state.intent=state.model.scenarios[id].intent;state.context='all';}
    state.view='swimlane';remember();storageSet('sysgraf.view',state.view);render();fitView();
  }
  picker.addEventListener('change',event=>select(event.target.value));
  return {select,render(){
    const scenarios=state.model.scenarios||{};
    const selected=Object.hasOwn(scenarios,state.scenario)?scenarios[state.scenario]:null;
    if(state.scenario&&(!selected||(state.intent&&state.intent!==selected.intent)||(state.context!=='all'&&state.model.nodes[selected.intent]?.context!==state.context))){state.scenario='';remember();}
    picker.replaceChildren(new Option(t('dependency_timeline'),''));
    for(const [id,scenario] of Object.entries(scenarios))picker.add(new Option(label(scenario.name),id));
    picker.value=state.scenario;picker.disabled=!Object.keys(scenarios).length;
    document.querySelector('#scenario-add-step').disabled=!state.scenario||state.offline;
    document.querySelector('#scenario-help').textContent=state.scenario?t('scenario_timeline_help'):t('timeline_help');
  }};
}
