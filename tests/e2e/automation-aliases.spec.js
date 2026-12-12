import {test,chromium,expect} from '@playwright/test';
import {readFileSync} from 'node:fs';
import {resolve} from 'node:path';
import {execFile} from 'node:child_process';
import {promisify} from 'node:util';
// Existing behavior characterization: deterministic provider/runtime fixtures, actual adapters and DOM.
test('seven browser actions preserve their behavior through CLI, MCP, native WebMCP and fallback',async({baseURL},testInfo)=>{
test.setTimeout(180000);
const base=baseURL,binary=resolve('target/debug/sgf'),run=promisify(execFile),checks=[],errors=[];
async function api(path,data){const r=await fetch(base+path,{method:data?'POST':'GET',headers:{'Content-Type':'application/json'},body:data?JSON.stringify(data):undefined});expect(r.ok,await r.clone().text()).toBe(true);return r.json();}
const project=await api('/api/projects',{name:'Isolated automation parity'}),prefix='/api/projects/'+project.id;
const empty=await api(prefix+'/workspace'),source=readFileSync(new URL('../../docs/examples/task-scenario.k',import.meta.url),'utf8');
let saved=await api(prefix+'/save',{file:'workspace.k',source,revision:empty.revision});
const specs=[],jobs=[];
for(let i=0;i<2;i++){
 if(i===1)saved=await api(prefix+'/edits/save',{revision:saved.revision,edits:[{path:['name','en'],value:'Specification pagination fixture'}]});
 const spec=await api(prefix+'/specifications',{revision:saved.revision});
 await expect.poll(async()=>(await api(prefix+'/specifications/'+spec.id)).status,{timeout:60000}).toBe('ready');
 const bundle=await api(prefix+'/specifications/'+spec.id+'/bundle');
 await api(prefix+'/specifications/'+spec.id+'/review',{artifact_hash:bundle.artifact_hash});specs.push(spec.id);
 const job=await api(prefix+'/generations',{specification:spec.id,artifact_hash:bundle.artifact_hash,generator:'rust-harm-v1'});
 await expect.poll(async()=>(await api(prefix+'/generations/'+job.id)).status,{timeout:60000}).toBe('ready');jobs.push(job.id);
}
const before=await api(prefix+'/workspace'),targetGeneration=await api(prefix+'/generations/'+jobs[0]+'/bundle');
async function mcp(name,args,version){
 const legacy=version==='2025-11-25';const messages=legacy?[{jsonrpc:'2.0',id:0,method:'initialize',params:{protocolVersion:version,capabilities:{},clientInfo:{name:'isolated-parity',version:'1'}}},{jsonrpc:'2.0',method:'notifications/initialized'}]:[];
 const meta=legacy?{}:{_meta:{'io.modelcontextprotocol/protocolVersion':version,'io.modelcontextprotocol/clientInfo':{name:'isolated-parity',version:'1'},'io.modelcontextprotocol/clientCapabilities':{}}};
 messages.push({jsonrpc:'2.0',id:1,method:'tools/call',params:{...meta,name,arguments:args}});
 const stdout=await new Promise((resolve,reject)=>{
  const child=execFile(binary,['--url',base,'--project',project.id,'mcp'],{timeout:60000,maxBuffer:8*1024*1024},(error,stdout)=>error?reject(error):resolve(stdout));
  child.stdin.on('error',reject);child.stdin.end(messages.map(x=>JSON.stringify(x)+'\n').join(''));
 });
 const result=stdout.trim().split('\n').map(JSON.parse).find(x=>x.id===1);expect(result.error).toBeUndefined();expect(result.result.isError).not.toBe(true);return JSON.parse(result.result.content[0].text);
}
for(const transport of ['cli','mcp-2025-11-25','mcp-2026-07-28','native','fallback']){
 const browser=await chromium.launch({args:[transport==='fallback'?'--disable-features=WebMCP,WebMCPTesting':'--enable-features=WebMCP,WebMCPTesting']});
 try{
  const page=await browser.newPage();page.on('pageerror',e=>errors.push(e.message));
  await page.goto(base+'/projects/'+project.id);await page.waitForFunction(()=>window.sysgraf);
  await expect.poll(()=>page.evaluate(()=>window.sysgraf.native),{timeout:15000}).toBe(transport!=='fallback');
  const client=await page.evaluate(()=>window.sysgraf.client);
  const direct=(name,args={})=>page.evaluate(([name,args])=>window.sysgraf.call(name,args),[name,args]);
  async function call(name,args={}){
   let result;
   if(transport==='cli')result=JSON.parse((await run(binary,['--url',base,'--project',project.id,name,'--json',JSON.stringify({...args,client})],{timeout:60000,maxBuffer:8*1024*1024})).stdout);
   else if(transport.startsWith('mcp-'))result=await mcp(name,{...args,client},transport.slice(4));
   else if(transport==='native'){
    expect(await page.evaluate(()=>window.sysgraf.native)).toBe(true);
    const response=JSON.parse(await page.evaluate(async([name,args])=>{const api=document.modelContext||navigator.modelContext;return api.executeTool((await api.getTools()).find(t=>t.name===name),args);},[name,args]));
    expect(response.isError).not.toBe(true);result=JSON.parse(response.content[0].text);
   }else{expect(await page.evaluate(()=>window.sysgraf.native)).toBe(false);result=await direct(name,args);}
   checks.push({transport,tool:name});return result;
  }
  const removal=await call('browser_step_remove_open',{id:'task_lifecycle',value:'before'});
  expect(removal.open).toBe(true);expect(removal.target.kind).toBe('step_remove');expect(removal.target.id).toBe('before');expect(removal.target.scenario).toBe('task_lifecycle');await expect(page.locator('#model-edit-dialog')).toBeVisible();await direct('browser_card_edit_close');
  await call('browser_decisions_open');await expect(page.locator('#decisions-dialog')).toBeVisible();await expect(page.locator('#export-decisions')).toBeDisabled();await direct('browser_decisions_close');
  await direct('browser_generations_open');await direct('browser_generation_select',{id:jobs[1]});await direct('browser_generation_specification',{id:specs[1]});expect((await direct('browser_generation_state')).selected).toBe(jobs[1]);await call('browser_generation_select',{id:jobs[0]});
  expect((await direct('browser_generation_state')).selected).toBe(jobs[0]);expect((await direct('browser_generation_state')).artifact_hash).toBe(targetGeneration.artifact_hash);await expect(page.locator('#generation-selection')).toHaveValue(jobs[0]);
  expect((await direct('browser_generation_state')).specification).toBe(specs[1]);
  await call('browser_generation_specification',{id:specs[0]});expect((await direct('browser_generation_state')).specification).toBe(specs[0]);await expect(page.locator('#generation-specification')).toHaveValue(specs[0]);
  await call('browser_generations_close');await expect(page.locator('#generations-dialog')).not.toBeVisible();expect((await direct('browser_generation_state')).open).toBe(false);
  await direct('browser_specifications_open');await direct('browser_specification_select',{id:specs[1]});await expect(page.locator('#spec-sections article')).toHaveCount(30);
  await call('browser_specification_more');await expect(page.locator('#spec-sections article')).toHaveCount(35);await expect(page.locator('#spec-sections article').nth(30).locator('h3')).toBeFocused();await expect(page.locator('#spec-more')).toBeHidden();await direct('browser_specifications_close');
  const draftSource=before.files['workspace.k'].replace('Specification pagination fixture','Unsaved adapter preview');
  expect(draftSource).not.toBe(before.files['workspace.k']);
  await direct('browser_draft_set',{file:'workspace.k',source:draftSource});
  const preview=await call('browser_drafts_preview');expect(preview.model.name.en).toBe('Unsaved adapter preview');
  await expect(page.locator('#source-dialog')).toBeVisible();await expect(page.locator('#workspace-name')).toContainText('Unsaved adapter preview');
  expect(await api(prefix+'/workspace')).toEqual(before);
  const draft=await direct('browser_draft_get',{file:'workspace.k'});expect(draft.source).toBe(draftSource);await direct('browser_draft_discard',{file:'workspace.k'});
  expect(await api(prefix+'/workspace')).toEqual(before);
 }finally{await browser.close();}
}
expect(errors).toEqual([]);
expect(checks).toHaveLength(35);
await testInfo.attach('adapter-checks',{body:JSON.stringify(checks,null,2),contentType:'application/json'});
});
