import {locale,languages,t,translate} from './i18n.js';
const $=selector=>document.querySelector(selector);
const el=(tag,text='',className='')=>{const node=document.createElement(tag);node.textContent=text;node.className=className;return node;};
const active=job=>['queued','planning','testing_red','implementing','testing_green'].includes(job?.status);
export function create({api,state,toast,storageGet,storageSet}){
  const dialog=$('#generations-dialog');
  let jobs=[],specs=[],selected='',specification='',bundle=null,file='',busy=false,error=null,timer,serial=0,rendered='';
  let profiles=[],profile=storageGet('sysgraf.generator',null);
  const current=()=>jobs.find(job=>job.id===selected);
  const blocked=()=>state.offline||Object.keys(state.drafts).length>0||Boolean(state.proposal);
  const files=()=>bundle?.output_files||bundle?.implementation?.files||bundle?.plan?.files||{};
  const status=job=>job?t(job.status==='ready'&&job.reviewed_at?'gen_reviewed':`gen_${job.status}`):t('gen_empty');
  function columns(value){const row=el('span','','spec-columns');for(const lang of languages()){const part=el('span',value?.[lang]||t('missing_translation'));part.lang=lang;row.append(part);}return row;}
  function showFile(value){
    if(value&&!Object.hasOwn(files(),value))throw new Error(t('not_found'));
    file=value;$('#generation-file-select').value=value;$('#generation-source').textContent=files()[value]||'';
  }
  function render(){
    translate(dialog);
    const job=current(),ready=job?.status==='ready'&&bundle,reviewed=ready&&job.reviewed_at;
    const selection=$('#generation-selection');selection.replaceChildren();
    if(!jobs.length)selection.append(new Option(t('gen_empty'),''));
    for(const item of jobs)selection.append(new Option(`${new Date(item.created_at*1000).toLocaleString(locale.startsWith('ja')?'ja-JP':'en-US')} · ${status(item)} · ${item.id.slice(0,8)}`,item.id));
    selection.value=selected;selection.disabled=busy||!jobs.length;
    const specSelect=$('#generation-specification');specSelect.replaceChildren();
    if(!specs.length)specSelect.append(new Option(t('gen_no_specs'),''));
    for(const spec of specs)specSelect.append(new Option(`${new Date(spec.created_at*1000).toLocaleString(locale.startsWith('ja')?'ja-JP':'en-US')} · ${spec.id.slice(0,8)}`,spec.id));
    specSelect.value=specification;specSelect.disabled=busy||!specs.length;
    const profileSelect=$('#generation-profile');profileSelect.replaceChildren();
    if(!profiles.length||!profile)profileSelect.append(new Option(t(profiles.length?'gen_choose_profile':'gen_no_profiles'),''));
    for(const item of profiles)profileSelect.append(new Option(languages().map(lang=>item.name[lang]||t('missing_translation')).join(' / '),item.id));
    profileSelect.value=profile||'';profileSelect.disabled=busy||!profiles.length;
    const details=$('#generation-profile-details');details.replaceChildren();
    const descriptor=profiles.find(item=>item.id===profile);
    if(descriptor){details.append(columns(descriptor.description));details.append(el('p',[descriptor.language,descriptor.toolchain,...descriptor.frameworks].join(' · ')));}
    $('#generation-generate').disabled=!descriptor||busy||blocked()||jobs.some(active)||!specs.some(spec=>spec.id===specification);
    $('#generation-review').disabled=busy||state.offline||!ready||Boolean(reviewed);
    for(const id of ['generation-download-tar','generation-download-json'])$('#'+id).disabled=busy||state.offline||!reviewed;
    const notices=[];
    if(blocked())notices.push(t(state.offline?'offline_write':'spec_drafts'));
    if(job&&job.revision!==state.snapshot.revision)notices.push(t('gen_stale'));
    $('#generation-notice').textContent=notices.join(' ');
    const failure=error?.code||job?.error?.split(':',1)[0];
    $('#generation-status').textContent=error?(error.code?t(error.code):error.message):busy?t('gen_loading'):status(job)+(failure?`: ${t(failure)}`:'');
    $('#generation-provenance').textContent=job?`${t('gen_profile')}: ${job.generator}\n${t('spec_revision')}: ${job.revision}\n${job.artifact_hash}`:'';
    const key=JSON.stringify([bundle?.id,bundle?.artifact_hash,locale]);
    if(key===rendered)return;
    const summary=$('#generation-summary');summary.replaceChildren();
    const description=bundle?.implementation?.summary||bundle?.plan?.summary;
    if(description)summary.append(columns(description));
    const cases=$('#generation-cases');cases.replaceChildren();
    for(const item of bundle?.plan?.cases||[]){
      const card=el('article','','generation-case');card.append(el('h4',item.name));
      const failed=bundle?.red?.observation?.failed.includes(item.name),passed=bundle?.green?.observation?.passed.includes(item.name);
      card.append(el('p',t(failed&&passed?'gen_red_green':passed?'gen_passed':failed?'gen_test_failed':'gen_not_run'),'generation-result'));
      const expectation=el('p');expectation.append(columns(item.expectation));card.append(expectation);
      card.append(el('small',`${t('spec_sources')}: ${item.sections.join(', ')}`));cases.append(card);
    }
    const fileSelect=$('#generation-file-select');fileSelect.replaceChildren();
    for(const path of Object.keys(files()).sort())fileSelect.append(new Option(path,path));
    if(!Object.hasOwn(files(),file))file=Object.keys(files()).sort()[0]||'';
    fileSelect.disabled=!file;showFile(file);
    $('#generation-evidence').textContent=bundle?JSON.stringify({red:bundle.red,green:bundle.green,error:bundle.error,rejected:bundle.rejected,planning_attempts:bundle.planning_attempts,implementation_attempts:bundle.implementation_attempts},null,2):'';
    rendered=key;
  }
  function schedule(){clearTimeout(timer);if(dialog.open&&!state.offline&&jobs.some(active))timer=setTimeout(()=>refresh().catch(report),1200);}
  async function refresh(preferred=selected,preferredSpec=specification){
    clearTimeout(timer);const token=++serial;
    const [history,source,catalog]=await Promise.all([api('/api/generations'),api('/api/specifications'),api('/api/tools/call',{name:'generation_profiles',arguments:{}})]);
    const next=history.generations.sort((a,b)=>b.created_at-a.created_at||b.id.localeCompare(a.id));
    const chosen=next.find(job=>job.id===preferred)||next[0];
    const unchanged=chosen?.id===bundle?.id&&chosen?.artifact_hash===bundle?.artifact_hash&&chosen?.reviewed_at===bundle?.reviewed_at&&chosen?.status===bundle?.status;
    const nextBundle=chosen?(unchanged?bundle:await api(`/api/generations/${chosen.id}/bundle`)):null;
    if(token!==serial)return;
    profiles=catalog.profiles;
    if(profile===null)profile=profiles.find(item=>item.id===chosen?.generator)?.id||profiles[0]?.id||'';
    else if(!profiles.some(item=>item.id===profile))profile='';
    storageSet('sysgraf.generator',profile);
    jobs=next;selected=chosen?.id||'';bundle=nextBundle;
    specs=source.specifications.filter(spec=>spec.status==='ready'&&spec.reviewed_at).sort((a,b)=>b.created_at-a.created_at||b.id.localeCompare(a.id));
    specification=specs.find(spec=>spec.id===preferredSpec)?.id||specs.find(spec=>spec.id===chosen?.specification)?.id||specs[0]?.id||'';
    error=null;render();schedule();
  }
  function report(failure){error=failure;busy=false;render();toast(failure.message);}
  async function open(spec=''){if(!dialog.open)dialog.showModal();render();if(!state.offline)await refresh(selected,spec||specification);}
  function close(){dialog.close();}
  async function generate(){
    const spec=specs.find(item=>item.id===specification);
    if(busy||blocked()||jobs.some(active)||!spec)throw new Error(t(blocked()?state.offline?'offline_write':'spec_drafts':!spec?'spec_review_required':'busy'));
    if(!profiles.some(item=>item.id===profile))throw new Error(t('generation_profile'));
    busy=true;error=null;render();
    try{const job=await api('/api/generations',{specification:spec.id,artifact_hash:spec.artifact_hash,generator:profile});await refresh(job.id);}finally{busy=false;render();}
  }
  async function review(){
    if(busy||state.offline||current()?.status!=='ready'||!bundle)throw new Error(t('not_ready'));
    busy=true;error=null;render();
    try{await api(`/api/generations/${selected}/review`,{artifact_hash:bundle.artifact_hash});await refresh();}finally{busy=false;render();}
  }
  async function download(format){
    if(busy||state.offline||!bundle?.reviewed_at||!['json','tar'].includes(format))throw new Error(t('not_ready'));
    const result=await api(`/api/generations/${selected}/export`,{artifact_hash:bundle.artifact_hash,format});
    const content=result.encoding==='base64'?Uint8Array.from(atob(result.content),character=>character.charCodeAt(0)):result.content;
    const url=URL.createObjectURL(new Blob([content],{type:result.mime}));const link=el('a');link.href=url;link.download=result.file;link.click();setTimeout(()=>URL.revokeObjectURL(url),1000);
    return {file:result.file,mime:result.mime};
  }
  async function select(id){if(busy||!jobs.some(job=>job.id===id))throw new Error(t('not_found'));file='';await refresh(id);}
  function chooseProfile(id){if(busy||!profiles.some(item=>item.id===id))throw new Error(t('generation_profile'));profile=id;storageSet('sysgraf.generator',id);render();}
  function chooseSpecification(id){if(busy||!specs.some(spec=>spec.id===id))throw new Error(t('spec_review_required'));specification=id;render();}
  $('#open-generations').addEventListener('click',()=>open().catch(report));
  $('#close-generations').addEventListener('click',close);
  dialog.addEventListener('close',()=>{++serial;clearTimeout(timer);});
  $('#generation-selection').addEventListener('change',event=>select(event.target.value).catch(report));
  $('#generation-profile').addEventListener('change',event=>chooseProfile(event.target.value));
  $('#generation-specification').addEventListener('change',event=>chooseSpecification(event.target.value));
  $('#generation-generate').addEventListener('click',()=>generate().catch(report));
  $('#generation-review').addEventListener('click',()=>review().catch(report));
  for(const format of ['tar','json'])$('#generation-download-'+format).addEventListener('click',()=>download(format).catch(report));
  $('#generation-file-select').addEventListener('change',event=>showFile(event.target.value));
  return {open,close,profile:chooseProfile,generate,review,download,select,specification:chooseSpecification,file:showFile,localize(){if(dialog.open){render();schedule();}},viewState(){return {open:dialog.open,selected,specification,profile,profiles,jobs,files:Object.keys(files()),file,cases:bundle?.plan?.cases||[],artifact_hash:bundle?.artifact_hash};}};
}
