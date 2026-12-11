import {locale,languages,t,translate} from './i18n.js';
const $=selector=>document.querySelector(selector);
const el=(tag,text='',className='')=>{const node=document.createElement(tag);node.textContent=text;node.className=className;return node;};
export function create({api,state,toast,openGeneration}){
  const dialog=$('#specifications-dialog');
  let jobs=[],selected='',bundle=null,busy=false,error=null,timer,serial=0,limit=30,evidence='',renderedContent='';
  const current=()=>jobs.find(job=>job.id===selected);
  const blocked=()=>state.offline||Object.keys(state.drafts).length>0||Boolean(state.proposal);
  function status(job){
    if(!job)return t('spec_empty');
    return job.status==='ready'?t(job.reviewed_at?'spec_reviewed':'spec_unreviewed'):t(`spec_${job.status}`);
  }
  function columns(value){
    const root=el('span','','spec-columns');
    for(const lang of languages()){const part=el('span',value?.[lang]||t('missing_translation'));part.lang=lang;root.append(part);}
    return root;
  }
  const key=reference=>JSON.stringify([reference.kind,reference.id]);
  function evidenceValue(reference){
    const source=bundle?.source;if(!source)return '';
    if(reference.kind==='module')return source.files[reference.id];
    if(reference.kind==='decision')return source.decisions.find(item=>item.id===reference.id);
    const collection={context:'contexts',node:'nodes',link:'links',scenario:'scenarios',behavior:'behaviors'}[reference.kind];
    return source.model[collection]?.[reference.id];
  }
  function showEvidence(value){
    evidence=value;const reference=bundle?.source.catalog.find(item=>key(item)===value);
    const content=reference?evidenceValue(reference):'';
    $('#spec-evidence-select').value=value;
    $('#spec-evidence').textContent=typeof content==='string'?content:JSON.stringify(content,null,2);
  }
  function render(){
    translate(dialog);
    const job=current(),ready=job?.status==='ready'&&Boolean(bundle);
    const select=$('#spec-selection');select.replaceChildren();
    if(!jobs.length)select.append(new Option(t('spec_empty'),''));
    for(const item of jobs)select.append(new Option(`${new Date(item.created_at*1000).toLocaleString(locale.startsWith('ja')?'ja-JP':'en-US')} · ${status(item)} · ${item.id.slice(0,8)}`,item.id));
    select.value=selected;select.disabled=busy||!jobs.length;
    $('#spec-generate').disabled=busy||blocked()||jobs.some(item=>item.status==='generating');
    $('#spec-review').disabled=busy||state.offline||!ready||Boolean(job?.reviewed_at);
    $('#spec-generate-code').disabled=busy||blocked()||!ready||!job?.reviewed_at;
    for(const id of ['spec-download-markdown','spec-download-json'])$('#'+id).disabled=busy||state.offline||!ready;
    const notices=[];
    if(blocked())notices.push(t(state.offline?'offline_write':'spec_drafts'));
    if(job&&job.revision!==state.snapshot.revision)notices.push(t('spec_stale'));
    $('#spec-notice').textContent=notices.join(' ');
    $('#spec-status').textContent=error?(error.code?t(error.code):error.message):busy?t('spec_loading'):status(job)+(job?.status==='failed'?`: ${t(job.error||'failed')}`:'');
    $('#spec-provenance').textContent=job?`${t('spec_revision')}: ${job.revision}`:'';
    const contentKey=JSON.stringify([bundle?.id,bundle?.artifact_hash,locale,limit]);
    if(contentKey===renderedContent)return;
    const focusedCitation=document.activeElement?.dataset?.source;
    const summaries=$('#spec-summaries');summaries.replaceChildren();
    for(const draft of bundle?.drafts||[]){const heading=el('h3');heading.append(columns(draft.title));const summary=el('p');summary.append(columns(draft.summary));summaries.append(heading,summary);}
    const sections=$('#spec-sections');sections.replaceChildren();
    const entries=bundle?.drafts.flatMap(draft=>draft.sections)||[];
    for(const section of entries.slice(0,limit)){
      const article=el('article','','spec-section');const heading=el('h3');heading.tabIndex=-1;heading.append(columns(section.title));article.append(heading);
      article.append(el('p',`${t('spec_kind_'+section.kind)} · ${t(section.status==='proposed'?'spec_proposed':'spec_source_based')}`,'spec-basis'));
      const content=el('div','','spec-content');content.append(columns(section.content));article.append(content);
      const sources=el('div','','spec-sources');sources.append(el('span',t('spec_sources')));
      for(const reference of section.sources){
        const button=el('button',`${t('spec_ref_'+reference.kind)} · ${reference.id}`,'text-button');button.type='button';button.dataset.source=key(reference);
        button.addEventListener('click',()=>{showEvidence(key(reference));$('#spec-evidence-panel').open=true;$('#spec-evidence').focus();});sources.append(button);
      }
      article.append(sources);sections.append(article);
    }
    $('#spec-more').hidden=entries.length<=limit;
    const evidenceSelect=$('#spec-evidence-select');evidenceSelect.replaceChildren();
    $('#spec-evidence-panel').hidden=!ready;
    for(const reference of bundle?.source.catalog||[])evidenceSelect.append(new Option(`${t('spec_ref_'+reference.kind)} · ${reference.id}`,key(reference)));
    if(!bundle?.source.catalog.some(item=>key(item)===evidence))evidence=bundle?.source.catalog[0]?key(bundle.source.catalog[0]):'';
    showEvidence(evidence);
    renderedContent=contentKey;
    if(focusedCitation)[...sections.querySelectorAll('[data-source]')].find(button=>button.dataset.source===focusedCitation)?.focus();
  }
  function schedule(){
    clearTimeout(timer);
    if(dialog.open&&jobs.some(job=>job.status==='generating'))timer=setTimeout(()=>refresh().catch(report),1200);
  }
  async function refresh(preferred=selected){
    clearTimeout(timer);const token=++serial;
    const result=await api('/api/specifications');
    const next=result.specifications.sort((a,b)=>b.created_at-a.created_at||b.id.localeCompare(a.id));
    const chosen=next.find(job=>job.id===preferred)||next[0];
    const unchanged=chosen?.id===bundle?.id&&chosen?.artifact_hash===bundle?.artifact_hash&&chosen?.reviewed_at===bundle?.reviewed_at;
    const nextBundle=chosen?.status==='ready'?(unchanged?bundle:await api(`/api/specifications/${chosen.id}/bundle`)):null;
    if(token!==serial)return;
    jobs=next;selected=chosen?.id||'';bundle=nextBundle;error=null;render();schedule();
  }
  function report(failure){error=failure;busy=false;render();toast(failure.message);}
  async function open(){
    if(!dialog.open)dialog.showModal();render();
    await refresh();
  }
  function close(){dialog.close();}
  async function generate(){
    if(busy||blocked()||jobs.some(job=>job.status==='generating'))throw new Error(t(blocked()?'spec_drafts':'busy'));
    busy=true;error=null;render();
    try{const job=await api('/api/specifications',{revision:state.snapshot.revision});limit=30;await refresh(job.id);}
    finally{busy=false;render();}
  }
  async function review(){
    if(!bundle||busy||state.offline)throw new Error(t('not_ready'));
    busy=true;error=null;render();
    try{await api(`/api/specifications/${selected}/review`,{artifact_hash:bundle.artifact_hash});await refresh();}
    finally{busy=false;render();}
  }
  async function download(format){
    if(!bundle||busy||state.offline)throw new Error(t('not_ready'));
    const result=await api(`/api/specifications/${selected}/export`,{format,locale});
    const url=URL.createObjectURL(new Blob([result.content],{type:result.mime}));
    const link=el('a');link.href=url;link.download=result.file;link.click();setTimeout(()=>URL.revokeObjectURL(url),1000);
    return {file:result.file,mime:result.mime};
  }
  async function select(id){if(!jobs.some(job=>job.id===id))throw new Error(t('not_found'));limit=30;evidence='';await refresh(id);}
  $('#open-specifications').addEventListener('click',()=>open().catch(report));
  $('#close-specifications').addEventListener('click',close);
  dialog.addEventListener('close',()=>{++serial;clearTimeout(timer);});
  $('#spec-selection').addEventListener('change',event=>select(event.target.value).catch(report));
  $('#spec-generate').addEventListener('click',()=>generate().catch(report));
  $('#spec-review').addEventListener('click',()=>review().catch(report));
  $('#spec-generate-code').addEventListener('click',()=>{if(!bundle?.reviewed_at||blocked())return;close();openGeneration(selected).catch(report);});
  $('#spec-download-markdown').addEventListener('click',()=>download('markdown').catch(report));
  $('#spec-download-json').addEventListener('click',()=>download('json').catch(report));
  $('#spec-evidence-select').addEventListener('change',event=>showEvidence(event.target.value));
  function more(){
    const firstNew=limit;limit+=30;render();
    const heading=$('#spec-sections').querySelectorAll('article h3')[firstNew];
    if(heading){heading.focus({preventScroll:true});heading.scrollIntoView({block:'center'});}
  }
  function inspect(value){if(!bundle?.source.catalog.some(item=>key(item)===value))throw new Error(t('spec_reference'));showEvidence(value);$('#spec-evidence-panel').open=true;$('#spec-evidence').focus();}
  $('#spec-more').addEventListener('click',more);
  return {open,close,generate,review,download,select,evidence:inspect,more,localize(){if(dialog.open)render();},viewState(){return {open:dialog.open,selected,jobs,sections:(bundle?.drafts.flatMap(draft=>draft.sections)||[]).slice(0,limit),sources:bundle?.source.catalog||[],evidence,artifact_hash:bundle?.artifact_hash,visibleSections:Math.min(limit,bundle?.drafts.reduce((total,draft)=>total+draft.sections.length,0)||0)};}};
}
