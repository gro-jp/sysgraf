import {locale,languages,t,translate} from './i18n.js';
const $=selector=>document.querySelector(selector);
const el=(tag,text='',className='')=>{const node=document.createElement(tag);node.textContent=text;node.className=className;return node;};
export function create({api,toast}){
  let records=[],selected=null;
  const call=(name,args={})=>api('/api/tools/call',{name,arguments:args});
  function columns(value){
    const root=el('span','','decision-columns');
    for(const lang of languages()){const part=el('span',value?.[lang]??t('missing_translation'));part.lang=lang;root.append(part);}
    return root;
  }
  function render(){
    translate($('#decisions-dialog'));
    const list=$('#decision-list');list.replaceChildren();
    if(!records.length)list.append(el('p',t('decisions_empty')));
    for(const record of records){
      const card=el('article','','decision-card');card.dataset.decisionId=record.id;card.tabIndex=-1;
      card.append(el('p',record.id,'decision-id'));
      const heading=el('h3');heading.append(columns(record.question));card.append(heading);
      card.append(el('p',record.story,'decision-story'));
      const answer=el('p','','decision-answer');
      if(record.selected.option_id&&record.selected.option_label)answer.append(columns(record.selected.option_label));
      else answer.textContent=record.selected.answer;
      card.append(el('h4',t('decided_answer')),answer);
      card.append(el('h4',t('all_alternatives')));
      const options=el('ul','','decision-alternatives');
      for(const option of record.alternatives){
        const item=el('li');item.dataset.selected=String(option.id===record.selected.option_id);
        const title=el('strong');title.append(columns(option.label));item.append(title);
        if(item.dataset.selected==='true')item.append(el('span',t('selected_choice'),'recommended-badge'));
        if(option.recommended)item.append(el('span',t('recommended'),'recommended-badge'));
        const reason=el('p');reason.append(columns(option.reason));item.append(reason);options.append(item);
      }
      card.append(options,el('p',t('decision_rationale_note'),'decision-note'),el('p',t('behavior_seed_note'),'decision-note'));
      const source=el('button',t('open_interview'),'text-button');source.type='button';
      source.addEventListener('click',async()=>{close();try{await import('./app.js').then(module=>module.control({action:'story_open',id:record.interview_id}));}catch(error){toast(error.message);}});
      card.append(source);list.append(card);
    }
    $('#export-decisions').disabled=!records.length;
  }
  async function open(id=null){
    const next=(await call('decision_list')).decisions;
    if(id!==null&&!next.some(record=>record.id===id))throw new Error(t('invalid_decision_reference'));
    records=next;selected=id;render();
    if(!$('#decisions-dialog').open)$('#decisions-dialog').showModal();
    if(selected)[...$('#decision-list').children].find(card=>card.dataset.decisionId===selected)?.focus();
  }
  function close(){$('#decisions-dialog').close();selected=null;}
  $('#open-decisions').addEventListener('click',()=>open().catch(error=>toast(error.message)));
  $('#close-decisions').addEventListener('click',close);
  $('#export-decisions').addEventListener('click',async()=>{
    try{
      const result=await call('decision_export',{format:'markdown',locale});
      const url=URL.createObjectURL(new Blob([result.content],{type:result.mime}));
      const link=el('a');link.href=url;link.download=result.file;link.click();setTimeout(()=>URL.revokeObjectURL(url),1000);
    }catch(error){toast(error.message);}
  });
  return {open,close,selected:()=>$('#decisions-dialog').open?selected:null,localize(){if($('#decisions-dialog').open)render();}};
}
