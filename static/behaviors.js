import {languages,t,tFor} from './i18n.js';
import {element} from './graph.js';
const expanded=new Set();
export function setExpanded(id,value){
  if(value)expanded.add(id);else expanded.delete(id);
  const target=[...document.querySelectorAll('[data-behavior-id]')].find(item=>item.dataset.behaviorId===id);
  if(target)target.open=value;
}
export function casesForNode(model,id) {
  return Object.entries(model.behaviors||{}).filter(([,item])=>item.intent===id||item.nodes.includes(id));
}
export function renderCases(model,id,{openDecision=()=>{},offline=false}={}) {
  const cases=casesForNode(model,id);
  const section=element('section','detail-section behavior-cases');
  section.append(element('h4','',t('behavior_cases')),element('p','',t('behavior_expectations_help')));
  for(const [key,item] of cases){
    const details=element('details','behavior-case');details.dataset.behaviorId=key;details.open=expanded.has(key);
    details.addEventListener('toggle',()=>{if(details.isConnected){if(details.open)expanded.add(key);else expanded.delete(key);}});
    const summary=element('summary');
    const names=element('span','behavior-columns');
    for(const lang of languages()){
      const name=element('span','',item.name[lang]??tFor('missing_translation',lang));name.lang=lang;names.append(name);
    }
    summary.append(names);details.append(summary);
    const columns=element('div','behavior-columns behavior-content');
    columns.style.gridTemplateColumns=`repeat(${languages().length},minmax(0,1fr))`;
    for(const [index,lang] of languages().entries()){
      const column=element('div','behavior-column');column.lang=lang;column.style.setProperty('--behavior-column',String(index+1));
      column.append(element('p','small-mono',`${tFor('behavior_'+item.level,lang)} · ${tFor('behavior_'+item.status,lang)}`));
      column.append(element('p','',item.description?.[lang]??tFor('missing_translation',lang)));
      for(const [label,values] of [['behavior_given',item.given],['behavior_when',[item.when]],['behavior_then',item.then]]){
        column.append(element('h5','',tFor(label,lang)));
        const list=element('ol');
        for(const value of values)list.append(element('li','',value[lang]??tFor('missing_translation',lang)));
        column.append(list);
      }
      [...column.children].forEach((child,row)=>child.style.gridRow=String(row+1));
      columns.append(column);
    }
    details.append(columns);
    if(item.decision_ids?.length){
      const references=element('section','behavior-decisions');
      references.append(element('h5','',t('behavior_decisions')));
      for(const id of item.decision_ids){
        const button=element('button','text-button',`${t('open_decision')} · ${id}`);
        button.type='button';button.dataset.decisionId=id;button.disabled=offline;
        button.addEventListener('click',()=>openDecision(id));references.append(button);
      }
      if(offline)references.append(element('p','',t('decision_offline')));
      details.append(references);
    }
    details.append(element('p','small-mono',key));section.append(details);
  }
  section.hidden=cases.length===0;
  return section;
}
