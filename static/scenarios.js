const normalized=value=>String(value??'').normalize('NFKC').toLowerCase();

export function matchingScenarios(model,query='') {
  const needle=normalized(query).trim();
  return Object.entries(model.scenarios||{}).filter(([id,scenario])=>{
    if(!needle)return true;
    const intent=model.nodes?.[scenario.intent];
    const values=[id,scenario.intent,intent?.context,...Object.values(scenario.name||{}),...Object.values(scenario.description||{}),...Object.values(intent?.name||{}),...Object.values(model.contexts?.[intent?.context]||{})];
    return values.some(value=>normalized(value).includes(needle));
  });
}

export function create({state,t,label,storageSet,render,fitView}) {
  const picker=document.querySelector('#scenario');
  const input=document.querySelector('#scenario-search');
  const panel=document.querySelector('#scenario-search-panel');
  const toggle=document.querySelector('#scenario-search-toggle');
  const clear=document.querySelector('#scenario-search-clear');
  const status=document.querySelector('#scenario-search-status');
  let query='';
  const remember=()=>storageSet('sysgraf.scenario',state.scenario);
  const matches=()=>matchingScenarios(state.model,query);
  function renderPicker(){
    const scenarios=state.model.scenarios||{},found=matches();
    picker.replaceChildren(new Option(t('dependency_timeline'),''));
    if(state.scenario&&Object.hasOwn(scenarios,state.scenario)&&!found.some(([id])=>id===state.scenario)){
      const current=document.createElement('optgroup');current.label=t('scenario_current');
      current.append(new Option(label(scenarios[state.scenario].name),state.scenario));picker.append(current);
    }
    for(const [id,scenario] of found)picker.add(new Option(label(scenario.name),id));
    picker.value=state.scenario;picker.disabled=!Object.keys(scenarios).length;
    toggle.disabled=!Object.keys(scenarios).length;clear.disabled=!query;
    status.textContent=found.length?t('scenario_matches',{n:found.length,total:Object.keys(scenarios).length}):t('scenario_no_matches');
  }
  function search(value){
    query=value;input.value=value;panel.hidden=false;toggle.setAttribute('aria-expanded','true');renderPicker();
  }
  function closeSearch(){
    const restoreFocus=panel.contains(document.activeElement);
    query='';input.value='';panel.hidden=true;toggle.setAttribute('aria-expanded','false');renderPicker();if(restoreFocus)toggle.focus();
  }
  function select(id){
    if(id!==''&&!Object.hasOwn(state.model.scenarios||{},id))throw new Error(t('invalid_scenario'));
    state.scenario=id;
    if(id){state.intent=state.model.scenarios[id].intent;state.context='all';}
    state.view='swimlane';remember();storageSet('sysgraf.view',state.view);render();fitView();
  }
  picker.addEventListener('change',event=>select(event.target.value));
  input.addEventListener('input',event=>search(event.target.value));
  input.addEventListener('keydown',event=>{if(event.key==='Escape'){event.preventDefault();closeSearch();toggle.focus();}});
  clear.addEventListener('click',()=>{search('');input.focus();});
  toggle.addEventListener('click',()=>{if(panel.hidden){search(query);input.focus();}else closeSearch();});
  return {select,search,closeSearch,searchState:()=>({scenarioSearchOpen:!panel.hidden,scenarioSearch:query,scenarioMatches:matches().map(([id])=>id)}),render(){
    const scenarios=state.model.scenarios||{};
    const selected=Object.hasOwn(scenarios,state.scenario)?scenarios[state.scenario]:null;
    if(state.scenario&&(!selected||(state.intent&&state.intent!==selected.intent)||(state.context!=='all'&&state.model.nodes[selected.intent]?.context!==state.context))){state.scenario='';remember();}
    renderPicker();
    document.querySelector('#scenario-add-step').disabled=!state.scenario||state.offline;
    document.querySelector('#scenario-help').textContent=state.scenario?t('scenario_timeline_help'):t('timeline_help');
  }};
}
