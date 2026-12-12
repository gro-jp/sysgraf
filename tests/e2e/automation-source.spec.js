import {test,chromium,expect} from '@playwright/test';
import {resolve} from 'node:path';
import {execFile} from 'node:child_process';
import {promisify} from 'node:util';
// Existing behavior characterization: isolated projects, actual adapters, KCL worker and DOM.
test('source authoring preserves coordinated changes, history and conflicts through all transports',async({baseURL},testInfo)=>{
test.setTimeout(180000);
const base=baseURL,binary=resolve('target/debug/sgf'),run=promisify(execFile),checks=[],errors=[];let project;
async function api(path,data){const r=await fetch(base+path,{method:data?'POST':'GET',headers:{'Content-Type':'application/json'},body:data?JSON.stringify(data):undefined});expect(r.ok,await r.clone().text()).toBe(true);return r.json();}
async function mcp(name,args,version){
 const legacy=version==='2025-11-25';const messages=legacy?[{jsonrpc:'2.0',id:0,method:'initialize',params:{protocolVersion:version,capabilities:{},clientInfo:{name:'isolated-parity',version:'1'}}},{jsonrpc:'2.0',method:'notifications/initialized'}]:[];
 const meta=legacy?{}:{_meta:{'io.modelcontextprotocol/protocolVersion':version,'io.modelcontextprotocol/clientInfo':{name:'isolated-parity',version:'1'},'io.modelcontextprotocol/clientCapabilities':{}}};
 messages.push({jsonrpc:'2.0',id:1,method:'tools/call',params:{...meta,name,arguments:args}});
 const stdout=await new Promise((resolve,reject)=>{
  const child=execFile(binary,['--url',base,'--project',project.id,'mcp'],{timeout:60000,maxBuffer:8*1024*1024},(error,stdout)=>error?reject(error):resolve(stdout));
  child.stdin.on('error',reject);child.stdin.end(messages.map(x=>JSON.stringify(x)+'\n').join(''));
 });
 const result=stdout.trim().split('\n').map(JSON.parse).find(x=>x.id===1);expect(result.error).toBeUndefined();if(result.result.isError)throw new Error(result.result.content[0].text);return JSON.parse(result.result.content[0].text);
}

for(const transport of ['cli','mcp-2025-11-25','mcp-2026-07-28','native','fallback']){
 project=await api('/api/projects',{name:'Source lifecycle '+transport});const prefix='/api/projects/'+project.id;
 const original=await api(prefix+'/workspace');
 const browser=await chromium.launch({args:[transport==='fallback'?'--disable-features=WebMCP,WebMCPTesting':'--enable-features=WebMCP,WebMCPTesting']});
 try{
  const page=await browser.newPage();page.on('pageerror',e=>errors.push(e.message));let client;
  async function ready(){await page.waitForFunction(()=>window.sysgraf);await expect.poll(()=>page.evaluate(()=>window.sysgraf.native),{timeout:15000}).toBe(transport!=='fallback');client=await page.evaluate(()=>window.sysgraf.client);await expect.poll(async()=>{const tabs=await api(prefix+'/tools/call',{name:'browser_list',arguments:{}});return tabs.browsers.some(t=>t.id===client);}).toBe(true);}
  await page.goto(base+'/projects/'+project.id);await ready();
  async function call(name,args={}){
   let result;
   if(transport==='cli'){
    try{result=JSON.parse((await run(binary,['--url',base,'--project',project.id,name,'--json',JSON.stringify({...args,client})],{timeout:60000,maxBuffer:8*1024*1024})).stdout);}
    catch(error){throw new Error(error.stderr||error.message);}
   }else if(transport.startsWith('mcp-'))result=await mcp(name,{...args,client},transport.slice(4));
   else if(transport==='native'){
    const response=JSON.parse(await page.evaluate(async([name,args])=>{const api=document.modelContext||navigator.modelContext;const tool=(await api.getTools()).find(t=>t.name===name);if(!tool)throw new Error('Missing native tool: '+name);return api.executeTool(tool,args);},[name,args]));
    if(response.isError)throw new Error(response.content[0].text);result=JSON.parse(response.content[0].text);
   }else result=await page.evaluate(([name,args])=>window.sysgraf.call(name,args),[name,args]);
   checks.push({transport,tool:name});return result;
  }
  const alpha='model: Project {contexts: {workflow_a: {en: "Workflow A", ja: "ワークフローA"}}}\n';
  const beta='model: Project {nodes: {actor: DomainNode {kind: "principal", name: {en: "Operator", ja: "担当者"}, description: {en: "Starts the workflow", ja: "処理を開始"}, context: "workflow_a", intent: "", x: 0, y: 0, properties: {}}}}\n';
  await call('browser_module_create',{file:'alpha.k'});expect((await call('browser_draft_get',{file:'alpha.k'})).source).toContain('model: Project');
  await call('browser_draft_set',{file:'alpha.k',source:alpha});await call('browser_draft_set',{file:'beta.k',source:beta});
  const preview=await call('browser_drafts_preview');expect(preview.model.nodes.actor.name.en).toBe('Operator');expect(await api(prefix+'/workspace')).toEqual(original);
  const saved=await call('browser_drafts_save');expect(saved.files['alpha.k']).toBe(alpha);expect(saved.files['beta.k']).toBe(beta);
  await call('browser_source_close');await expect(page.locator('.graph-node[data-id="actor"]')).toHaveCount(1);
  await page.reload();await ready();expect((await api(prefix+'/workspace')).model).toEqual(saved.model);
  await call('browser_module_delete',{file:'alpha.k'});await expect(page.locator('#kcl-editor')).toHaveJSProperty('readOnly',true);
  await call('browser_module_restore',{file:'alpha.k'});await expect(page.locator('#kcl-editor')).toHaveJSProperty('readOnly',false);expect((await call('browser_draft_get',{file:'alpha.k'})).source).toBe(alpha);
  expect(await api(prefix+'/workspace')).toEqual(saved);
  await call('browser_module_delete',{file:'beta.k'});await call('browser_drafts_save');
  const deleted=await api(prefix+'/workspace');expect(deleted.files['beta.k']).toBeUndefined();expect(deleted.model.nodes.actor).toBeUndefined();await expect(page.locator('.graph-node[data-id="actor"]')).toHaveCount(0);expect(deleted.files['alpha.k']).toBe(alpha);
  await call('browser_history_open',{file:'beta.k'});await expect(page.locator('#small-dialog')).toBeVisible();
  await call('browser_history_restore',{file:'beta.k',revision:saved.revision});await expect(page.locator('#kcl-editor')).toHaveValue(beta);expect(await api(prefix+'/workspace')).toEqual(deleted);
  expect((await call('browser_export',{file:'beta.k'})).source).toBe(beta);
  await call('browser_drafts_save');const restored=await api(prefix+'/workspace');expect(restored.model).toEqual(saved.model);expect(restored.files['beta.k']).toBe(beta);await expect(page.locator('.graph-node[data-id="actor"]')).toHaveCount(1);
  const draft=beta+'# unsaved local change\n';await call('browser_draft_set',{file:'beta.k',source:draft});
  await api(prefix+'/changes/save',{revision:restored.revision,changes:{'alpha.k':alpha+'# concurrent change\n'}});
  const concurrent=await api(prefix+'/workspace');
  await expect(call('browser_drafts_save')).rejects.toThrow(/conflict|workspace changed/i);checks.push({transport,tool:'browser_drafts_save',stale_rejected:true});
  expect(await api(prefix+'/workspace')).toEqual(concurrent);expect((await call('browser_draft_get',{file:'beta.k'})).source).toBe(draft);await expect(page.locator('#pending-changes')).toContainText('beta.k');
  for(const [file,source] of Object.entries(original.files))expect(concurrent.files[file]).toBe(source);
 }finally{await browser.close();}
}
expect(errors).toEqual([]);expect(checks).toHaveLength(95);
await testInfo.attach('source-authoring-adapters',{body:JSON.stringify(checks,null,2),contentType:'application/json'});
});
