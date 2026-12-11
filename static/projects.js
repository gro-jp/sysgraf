import {setLocale,locale,t,translate} from './i18n.js';
const $=selector=>document.querySelector(selector);
let projects=[],preferences,preferencesReady;
function render(){
  translate();preferences?.localize();$('#locale').value=locale;
  const root=$('#project-list');root.replaceChildren();
  for(const project of projects){
    const link=document.createElement('a');link.className='project-tile';link.href=`/projects/${encodeURIComponent(project.id)}`;
    const glyph=document.createElement('span');glyph.className='project-icon';glyph.textContent=project.id==='demo'?'◇':'✳';glyph.setAttribute('aria-hidden','true');
    const name=document.createElement('h3');name.textContent=project.name;
    const description=document.createElement('p');description.textContent=project.id==='demo'?t('example_project'):project.description;
    const action=document.createElement('span');action.className='project-open';action.textContent=t('open_project')+' →';
    link.append(glyph,name,description,action);root.append(link);
  }
  if(!projects.length){const empty=document.createElement('p');empty.textContent=t('projects_empty');root.append(empty);}
}
async function load(){
  try {const response=await fetch('/api/projects');if(!response.ok)throw new Error(t('failed'));projects=(await response.json()).projects;render();}
  catch(error){$('#project-error').textContent=error.message;}
}
try{setLocale(localStorage.getItem('sysgraf.locale')||'en');}catch{setLocale('en');}
$('#locale').addEventListener('change',event=>{setLocale(event.target.value);render();});
$('#project-form').addEventListener('submit',async event=>{
  event.preventDefault();const button=$('#create-project');button.disabled=true;$('#project-error').textContent='';
  try{
    const response=await fetch('/api/projects',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({name:$('#project-name').value,description:$('#project-description').value})});
    const project=await response.json();if(!response.ok)throw new Error(t(project.error));
    location.assign(`/projects/${encodeURIComponent(project.id)}`);
  }catch(error){$('#project-error').textContent=error.message;button.disabled=false;}
});
render();load();

async function api(path,body){
  const response=await fetch(path,{method:body?'POST':'GET',headers:body?{'Content-Type':'application/json'}:{},body:body?JSON.stringify(body):undefined});
  const data=await response.json();if(!response.ok){const error=new Error(t(data.error||'failed'));error.code=data.error;throw error;}return data;
}
const viewState=()=>({project:null,view:'projects',locale});
async function control(args){
  if(args.action==='state')return viewState();
  if(args.action==='locale'){
    if(!['en','ja','en-ja','ja-en'].includes(args.value))throw new Error(t('invalid_arguments'));
    setLocale(args.value);render();return viewState();
  }
  if(args.action==='project_open'){
    const data=await api('/api/projects');
    if(!data.projects.some(project=>project.id===args.value))throw new Error(t('project_not_found'));
    return {navigate:`/projects/${encodeURIComponent(args.value)}`};
  }
  throw new Error(t('open_project_first'));
}
import('./automation.js').then(module=>module.connect({control,viewState,api,apiPath:path=>path,setSnapshot:()=>{},toast:message=>{$('#project-status').textContent=message;},t,onResult:async name=>{if(name==='project_create')await load();}})).catch(()=>{});

$('#open-preferences').addEventListener('click',async()=>{
  preferencesReady??=import('./assistant-engines.js').then(module=>preferences=module.create({t,toast:message=>{$('#project-error').textContent=message;},api:async(path,body)=>{
    const response=await fetch(path,{method:body?'POST':'GET',headers:body?{'Content-Type':'application/json'}:{},body:body?JSON.stringify(body):undefined});
    const result=await response.json();if(!response.ok)throw new Error(t(result.error));return result;
  }}));
  try{await(await preferencesReady).open();}catch(error){$('#project-error').textContent=error.message;}
});
