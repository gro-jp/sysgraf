import {runOperation,operationSummary,supersededLoadIds} from './operation-client.js';

export function create({call,t,toast}) {
  const records=new Map(),dismissed=new Set();
  const panel=document.createElement('section');panel.id='model-operations';panel.hidden=true;
  panel.tabIndex=-1;
  panel.setAttribute('aria-label',t('operations_label'));panel.dataset.i18nAria='operations_label';
  document.body.append(panel);
  // A panel outside a modal dialog is inert, including its Cancel control.
  function place(){
    const dialogs=[...document.querySelectorAll('dialog[open]')];
    const workspace=document.querySelector('.model-area');
    const parent=document.activeElement?.closest('dialog[open]')||dialogs.at(-1)||workspace||document.body;
    if(panel.parentElement!==parent){
      if(parent===workspace)parent.insertBefore(panel,document.querySelector('#scenario-controls'));
      else parent.append(panel);
    }
  }
  new MutationObserver(place).observe(document.body,{subtree:true,attributes:true,attributeFilter:['open']});
  function element(tag,key){const e=document.createElement(tag);e.textContent=t(key);e.dataset.i18n=key;return e;}
  function update(record) {
    if(dismissed.has(record.id))return;
    record=operationSummary(record);
    const signature=JSON.stringify([record.tool,record.status,record.can_cancel,record.error?.error]);
    if(records.get(record.id)?.signature===signature)return;
    records.set(record.id,{record,signature});
    for(const id of supersededLoadIds([...records.values()].map(item=>item.record),record))records.delete(id);
    while(records.size>8){
      const finished=[...records].find(([,value])=>!['queued','running'].includes(value.record.status));
      if(!finished)break;
      records.delete(finished[0]);
    }
    render();
  }
  function dismiss(id) {
    const item=records.get(id);
    if(!item||['queued','running'].includes(item.record.status))throw new Error(t('invalid_arguments'));
    dismissed.add(id);if(dismissed.size>16)dismissed.delete(dismissed.values().next().value);
    records.delete(id);render();
  }
  function render() {
    const focused=panel.contains(document.activeElement)?document.activeElement.closest('[data-operation-id]')?.dataset.operationId:null;
    place();
    panel.replaceChildren();panel.hidden=records.size===0;
    for(const {record} of records.values()) {
      const row=document.createElement('div');row.className='model-operation';row.dataset.operationId=record.id;
      const text=document.createElement('div');
      text.append(element('strong',record.tool.endsWith('_save')?'operation_saving':'operation_validating'));
      const status=element('p','operation_'+record.status);status.setAttribute('role','status');text.append(status);
      if(record.status==='running'&&!record.can_cancel)text.append(element('small','operation_save_finishes'));
      if(record.error?.error)text.append(element('p',record.error.error));
      row.append(text);
      if(record.can_cancel) {
        const button=element('button','cancel');button.type='button';
        button.addEventListener('click',async()=>{
          button.disabled=true;
          try{update(await call('operation_cancel',{id:record.id}));}
          catch(error){toast(error.message);button.disabled=false;}
        });row.append(button);
      } else if(!['queued','running'].includes(record.status)) {
        const button=element('button','operation_dismiss');button.type='button';
        button.addEventListener('click',()=>dismiss(record.id));row.append(button);
      }
      panel.append(row);
      if(focused===record.id)(row.querySelector('button')||panel).focus();
    }
    if(focused&&!records.has(focused)&&!panel.hidden)panel.focus();
  }
  async function sync(){
    try {
      const value=await call('operation_list',{});
      for(const record of value.operations)if(records.has(record.id)||['queued','running'].includes(record.status))update(record);
    }catch{/* The caller reports connection failures; never retry a mutation here. */}
  }
  // The initiating operation reports immediately; recover other jobs on the
  // next tick without adding a competing request to initial model loading.
  setInterval(sync,1500);
  return {
    dismiss,
    state:()=>[...records.values()].map(({record})=>operationSummary(record)),
    async run(input){
      try{return await runOperation(call,input,update);}
      catch(error){
        if(error.code)error.message=t(error.code)+(error.detail?'\n\n'+error.detail:'');
        throw error;
      }
    },
  };
}
