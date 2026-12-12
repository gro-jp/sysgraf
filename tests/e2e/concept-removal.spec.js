import {test,expect,chromium} from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
async function seed(request){
 const original=await(await request.get('/api/workspace')).json();
 const project=await(await request.post('/api/projects',{data:{name:'Concept removal'}})).json();const base=`/api/projects/${project.id}`;
 const empty=await(await request.get(base+'/workspace')).json();
 const saved=await request.post(base+'/changes/save',{data:{revision:empty.revision,changes:Object.fromEntries(Object.entries(original.files).filter(([file])=>file!=='schema.k'))}});expect(saved.ok(),await saved.text()).toBe(true);return {project,base};
}
test('concept removal reviews exact source, cancels safely and preserves focus in four language modes',async({page,request})=>{
 test.setTimeout(150000);const {project,base}=await seed(request);
 for(const locale of ['en','ja','en-ja','ja-en']){
  const original=await(await request.get(base+'/workspace')).json();const id='unused_'+locale.replaceAll('-','_');
  const node={...original.model.nodes.authenticate,intent:'',name:{en:'Unused <img src=x onerror=alert(1)>',ja:'未使用の概念'}};
  const added=await request.post(base+'/concepts/create/save',{data:{revision:original.revision,id,file:'unused.k',node}});expect(added.ok(),await added.text()).toBe(true);const before=await added.json();
  const preview=await(await request.post(base+'/concepts/remove/preview',{data:{revision:before.revision,id}})).json();
  await page.setViewportSize({width:390,height:844});await page.goto(`/projects/${project.id}`);await page.waitForFunction(()=>Boolean(window.sysgraf));
  await page.evaluate(value=>window.sysgraf.call('browser_locale',{value}),locale);await page.evaluate(value=>window.sysgraf.call('browser_select',{value}),id);
  await expect(page.locator('#remove-concept')).toBeVisible();await page.locator('#remove-concept').click();const dialog=page.locator('#model-edit-dialog');await expect(dialog).toBeVisible();
  await expect(dialog.locator('#concept-remove-summary')).toContainText(locale.startsWith('ja')?'未使用の概念':'Unused <img');await expect(dialog.locator('img')).toHaveCount(0);
  await expect(page.locator('#model-edit-save')).toBeDisabled();
  await page.evaluate(()=>window.sysgraf.call('browser_card_edit_validate'));await expect(page.locator('#model-edit-save')).toBeEnabled();
  expect(await page.locator('#model-edit-sources pre').allTextContents()).toEqual(Object.values(preview.changes));
  expect((await(await request.get(base+'/workspace')).json()).revision).toBe(before.revision);
  await page.locator('#model-edit-close').click();await expect(page.locator('#remove-concept')).toBeFocused();
  await page.evaluate(value=>window.sysgraf.call('browser_concept_remove_open',{value}),id);await page.evaluate(()=>window.sysgraf.call('browser_card_edit_validate'));
  await expect(page.locator('#model-edit-save')).toBeEnabled();expect((await page.locator('#model-edit-save').boundingBox()).height).toBeGreaterThanOrEqual(44);
  expect((await new AxeBuilder({page}).include('#model-edit-dialog').withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
  expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(391);
  await page.locator('#model-edit-save').click();await expect(dialog).not.toBeVisible();await expect(page.locator('#add-concept')).toBeFocused();expect((await page.evaluate(()=>window.sysgraf.call('browser_state'))).selected).toBeNull();
  const after=await(await request.get(base+'/workspace')).json();const expected=structuredClone(before.model);delete expected.nodes[id];expect(after.model).toEqual(expected);
  for(const[file,source]of Object.entries(before.files))if(file!=='unused.k')expect(after.files[file]).toBe(source);
  await page.reload();await page.waitForFunction(()=>Boolean(window.sysgraf));await expect(page.locator(`.graph-node[data-id="${id}"]`)).toHaveCount(0);
 }
});
test('referenced concepts explain blockers and stale removal never overwrites newer work',async({page,request})=>{
 const {project,base}=await seed(request);await page.goto(`/projects/${project.id}`);await page.waitForFunction(()=>Boolean(window.sysgraf));const before=await(await request.get(base+'/workspace')).json();
 test.setTimeout(90000);
 for(const locale of ['en','ja','en-ja','ja-en']){
  await page.evaluate(value=>window.sysgraf.call('browser_locale',{value}),locale);
  await page.evaluate(()=>window.sysgraf.call('browser_concept_remove_open',{value:'authenticate'}));
  const rejection=await page.evaluate(async()=>{try{await window.sysgraf.call('browser_card_edit_validate');return null;}catch(error){return error.message;}});
  const expected=locale.startsWith('ja')?'参照':'referenced';expect(rejection).toContain(expected);
  await expect(page.locator('#model-edit-status')).toContainText(expected);await expect(page.locator('#concept-remove-references')).not.toBeEmpty();await expect(page.locator('#model-edit-save')).toBeDisabled();
  expect((await(await request.get(base+'/workspace')).json()).revision).toBe(before.revision);
  if(locale==='en-ja'){
   while(await page.locator('#model-edit-dialog .model-operation button').count())await page.locator('#model-edit-dialog .model-operation button').first().click();
   await page.locator('#model-edit-dialog').screenshot({path:'docs/screenshots/concept-removal-blockers.png'});
  }
  await page.evaluate(()=>window.sysgraf.call('browser_card_edit_close'));
 }
 await page.evaluate(()=>window.sysgraf.call('browser_locale',{value:'en'}));
 const node={...before.model.nodes.authenticate,intent:''};const added=await(await request.post(base+'/concepts/create/save',{data:{revision:before.revision,id:'unused',file:'unused.k',node}})).json();
 await page.reload();await page.waitForFunction(()=>Boolean(window.sysgraf));await page.evaluate(()=>window.sysgraf.call('browser_concept_remove_open',{value:'unused'}));await page.evaluate(()=>window.sysgraf.call('browser_card_edit_validate'));await expect(page.locator('#model-edit-save')).toBeEnabled();
 const concurrent=await request.post(base+'/changes/save',{data:{revision:added.revision,changes:{'unrelated.k':'# concurrent work\n'}}});expect(concurrent.ok()).toBe(true);const saved=await concurrent.json();
 await page.locator('#model-edit-save').click();await expect(page.locator('#model-edit-status')).toContainText(/changed|newer|reload/i);await expect(page.locator('#model-edit-dialog')).toBeVisible();
 expect((await(await request.get(base+'/workspace')).json()).files).toEqual(saved.files);
});
for(const native of [false,true])test(`external concept removal refreshes projections (${native?'native':'facade'})`,async({baseURL,request})=>{
 const {project,base}=await seed(request);const before=await(await request.get(base+'/workspace')).json();
 const added=await(await request.post(base+'/concepts/create/save',{data:{revision:before.revision,id:'unused',file:'unused.k',node:{...before.model.nodes.authenticate,intent:'',name:{en:'Disposable concept',ja:'削除対象'}}}})).json();
 const browser=await chromium.launch({args:native?['--enable-features=WebMCP,WebMCPTesting']:[]});try{
 const page=await browser.newPage();await page.goto(baseURL+`/projects/${project.id}`);await page.waitForFunction(()=>Boolean(window.sysgraf));if(native)await expect.poll(()=>page.evaluate(()=>window.sysgraf.native)).toBe(true);
 await expect(page.locator('.graph-node[data-id="unused"]')).toBeVisible();
 await page.evaluate(async({native,args})=>{if(!native)return window.sysgraf.call('concept_remove_save',args);const c=document.modelContext||navigator.modelContext;const result=JSON.parse(await c.executeTool((await c.getTools()).find(t=>t.name==='concept_remove_save'),args));if(result.isError)throw new Error(JSON.stringify(result));},{native,args:{revision:added.revision,id:'unused'}});
 await expect(page.locator('.graph-node[data-id="unused"]')).toHaveCount(0);
 for(const view of ['list','swimlane','tree','cards','graph']){await page.evaluate(value=>window.sysgraf.call('browser_view',{value}),view);await expect(page.getByText('Disposable concept',{exact:true})).toHaveCount(0);}
 expect((await(await request.get(base+'/workspace')).json()).model.nodes.unused).toBeUndefined();
 }finally{await browser.close();}
});

test('CLI and both MCP protocols review, remove and reject stale concept changes',async({page,request,baseURL})=>{
 test.setTimeout(120000);const {project,base}=await seed(request);
 const {execFile}=await import('node:child_process');const {promisify}=await import('node:util');const {resolve}=await import('node:path');const binary=resolve('target/debug/sgf'),run=promisify(execFile);
 async function call(transport,name,args){
  if(transport==='cli'){
   try{return JSON.parse((await run(binary,['--url',baseURL,'--project',project.id,name,'--json',JSON.stringify(args)],{timeout:30000,maxBuffer:8*1024*1024})).stdout);}catch(error){throw new Error(error.stderr||error.message);}
  }
  const legacy=transport==='2025-11-25',messages=legacy?[{jsonrpc:'2.0',id:0,method:'initialize',params:{protocolVersion:transport,capabilities:{},clientInfo:{name:'removal-tests',version:'1'}}},{jsonrpc:'2.0',method:'notifications/initialized'}]:[];
  const meta=legacy?{}:{_meta:{'io.modelcontextprotocol/protocolVersion':transport,'io.modelcontextprotocol/clientInfo':{name:'removal-tests',version:'1'},'io.modelcontextprotocol/clientCapabilities':{}}};
  messages.push({jsonrpc:'2.0',id:1,method:'tools/call',params:{...meta,name,arguments:args}});
  const output=await new Promise((resolve,reject)=>{const child=execFile(binary,['--url',baseURL,'--project',project.id,'mcp'],{timeout:30000,maxBuffer:8*1024*1024},(error,stdout)=>error?reject(error):resolve(stdout));child.stdin.on('error',reject);child.stdin.end(messages.map(message=>JSON.stringify(message)+'\n').join(''));});
  const response=output.trim().split('\n').map(JSON.parse).find(message=>message.id===1);expect(response.error).toBeUndefined();if(response.result.isError)throw new Error(response.result.content[0].text);return JSON.parse(response.result.content[0].text);
 }
 for(const transport of ['cli','2025-11-25','2026-07-28']){
  const before=await(await request.get(base+'/workspace')).json();const node={...before.model.nodes.authenticate,intent:''};const input={revision:before.revision,id:'transport_unused',file:'transport.k',node};
  const added=await request.post(base+'/concepts/create/save',{data:input});expect(added.ok()).toBe(true);const current=await added.json();
  await page.goto(`/projects/${project.id}`);await page.waitForFunction(()=>Boolean(window.sysgraf));const client=await page.evaluate(()=>window.sysgraf.client);
  const form=await call(transport,'browser_concept_remove_open',{client,value:'transport_unused'});expect(form.target).toEqual({kind:'node_remove',id:'transport_unused'});await expect(page.locator('#model-edit-dialog')).toBeVisible();await call(transport,'browser_card_edit_close',{client});
  const body={revision:current.revision,id:'transport_unused'};const preview=await call(transport,'concept_remove_preview',body);expect(preview.model.nodes.transport_unused).toBeUndefined();expect((await(await request.get(base+'/workspace')).json()).files).toEqual(current.files);
  const saved=await call(transport,'concept_remove_save',body);expect(saved.model).toEqual(preview.model);
  await expect(call(transport,'concept_remove_save',body)).rejects.toThrow(/conflict/i);
  expect((await(await request.get(base+'/workspace')).json()).files).toEqual(saved.files);
  await page.reload();await page.waitForFunction(()=>Boolean(window.sysgraf));await expect(page.locator('.graph-node[data-id="transport_unused"]')).toHaveCount(0);
 }
});
