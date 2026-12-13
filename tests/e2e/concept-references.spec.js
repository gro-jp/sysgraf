import {test,expect,chromium} from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
async function seed(request){
 const original=await(await request.get('/api/workspace')).json();
 const project=await(await request.post('/api/projects',{data:{name:'Large reference report'}})).json();const base=`/api/projects/${project.id}`;
 const empty=await(await request.get(base+'/workspace')).json();
 const links=Object.fromEntries(Array.from({length:800},(_,index)=>[`edge_${String(index).padStart(4,'0')}_${'x'.repeat(90)}`,{from:'authenticate',to:'identity_service',label:{en:'Reference <img src=x onerror=alert(1)>',ja:'参照'}}]));
 const source='model: Project '+JSON.stringify({links});
 const saved=await request.post(base+'/changes/save',{data:{revision:empty.revision,changes:{...Object.fromEntries(Object.entries(original.files).filter(([file])=>file!=='schema.k')),'references.k':source}}});expect(saved.ok(),await saved.text()).toBe(true);
 return {project,base,before:await saved.json()};
}
test('large reference reports are paged, localized and remain safe across revision changes',async({page,request})=>{
 test.setTimeout(120000);const {project,base,before}=await seed(request);
 await page.setViewportSize({width:390,height:844});await page.goto(`/projects/${project.id}`);await page.waitForFunction(()=>Boolean(window.sysgraf));
 for(const locale of ['en','ja','en-ja','ja-en']){
  await page.evaluate(value=>window.sysgraf.call('browser_locale',{value}),locale);
  await page.evaluate(()=>window.sysgraf.call('browser_concept_remove_open',{value:'authenticate'}));
  const rejection=await page.evaluate(async()=>{try{await window.sysgraf.call('browser_card_edit_validate');return null;}catch(e){return e.message;}});expect(rejection).toContain(locale.startsWith('ja')?'参照':'referenced');
  await expect(page.locator('#concept-reference-summary')).toBeVisible({timeout:5000});
  await expect(page.locator('#concept-reference-summary')).toContainText('803');
  await expect(page.locator('#concept-remove-references li')).toHaveCount(50);
  await expect(page.locator('#concept-reference-previous')).toBeDisabled();
  await expect(page.locator('#concept-reference-next')).toBeEnabled();
  expect(await page.locator('#concept-remove-references img').count()).toBe(0);
  await page.locator('#concept-reference-next').click();
  await expect(page.locator('#concept-reference-summary')).toContainText('51');
  await expect(page.locator('#concept-reference-summary')).toBeFocused();
  const state=await page.evaluate(()=>window.sysgraf.call('browser_card_edit_state'));
  expect(state.references.offset).toBe(50);expect(state.references.total).toBe(803);expect(state.references.paths).toHaveLength(50);
  await page.evaluate(()=>window.sysgraf.call('browser_concept_references_page',{value:'previous'}));
  await expect(page.locator('#concept-reference-previous')).toBeDisabled();
  if(locale==='en'){
   for(let index=0;index<16;index++)await page.evaluate(()=>window.sysgraf.call('browser_concept_references_page',{value:'next'}));
   await expect(page.locator('#concept-reference-summary')).toContainText('801–803');
   await expect(page.locator('#concept-remove-references li')).toHaveCount(3);
   await expect(page.locator('#concept-reference-next')).toBeDisabled();
   await expect(page.evaluate(()=>window.sysgraf.call('browser_concept_references_page',{value:'next'}))).rejects.toThrow(/argument/i);
   await page.evaluate(()=>window.sysgraf.call('browser_concept_references_page',{value:'previous'}));
   await expect(page.locator('#concept-remove-references li')).toHaveCount(50);
   const dispatched=[];const observe=req=>{try{const body=req.postDataJSON();if(body?.name==='operation_start'&&body.arguments?.tool==='concept_references')dispatched.push(body);}catch{}};
   page.on('request',observe);await page.context().setOffline(true);await expect(page.locator('body')).toHaveClass(/offline/);
   await page.locator('#concept-reference-previous').click();await expect(page.locator('#model-edit-status')).toContainText(/offline|connect/i);
   expect(dispatched).toEqual([]);expect((await page.evaluate(()=>window.sysgraf.call('browser_card_edit_state'))).references.offset).toBe(750);
   await page.context().setOffline(false);await expect(page.locator('body')).not.toHaveClass(/offline/);page.off('request',observe);
  }
  expect((await new AxeBuilder({page}).include('#model-edit-dialog').withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
  expect((await page.locator('#concept-reference-next').boundingBox()).height).toBeGreaterThanOrEqual(44);
  expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(391);
  await expect(page.locator('#model-edit-save')).toBeDisabled();
  await page.evaluate(()=>window.sysgraf.call('browser_card_edit_close'));
 }
 expect((await(await request.get(base+'/workspace')).json()).files).toEqual(before.files);
 await page.evaluate(()=>window.sysgraf.call('browser_locale',{value:'en'}));
 await page.evaluate(()=>window.sysgraf.call('browser_concept_remove_open',{value:'authenticate'}));
 await page.evaluate(async()=>{try{await window.sysgraf.call('browser_card_edit_validate');}catch{}});
 const update=await request.post(base+'/changes/save',{data:{revision:before.revision,changes:{'concurrent.k':'# concurrent work\n'}}});expect(update.ok()).toBe(true);const newer=await update.json();
 await page.locator('#concept-reference-next').click();await expect(page.locator('#model-edit-status')).toContainText(/changed|newer|reload/i);
 await expect(page.locator('#model-edit-save')).toBeDisabled();await expect(page.locator('#concept-reference-pages')).toBeHidden();await expect(page.locator('#concept-remove-references li')).toHaveCount(0);
 await page.evaluate(()=>window.sysgraf.call('browser_locale',{value:'ja'}));await expect(page.locator('#model-edit-status')).toContainText('変更');
 expect((await(await request.get(base+'/workspace')).json()).files).toEqual(newer.files);
});

test('CLI, both MCP protocols and native/fallback browser tools enumerate every reference and page the dialog',async({request,baseURL})=>{
 test.setTimeout(180000);const {project,base,before}=await seed(request);
 const {execFile}=await import('node:child_process');const {promisify}=await import('node:util');const {resolve}=await import('node:path');const binary=resolve('target/debug/sgf'),run=promisify(execFile);const errors=[];
 for(const transport of ['cli','2025-11-25','2026-07-28','native','fallback']){
  const browser=await chromium.launch({args:[transport==='fallback'?'--disable-features=WebMCP,WebMCPTesting':'--enable-features=WebMCP,WebMCPTesting']});
  try{
   const page=await browser.newPage();page.on('pageerror',error=>errors.push(error.message));await page.goto(baseURL+`/projects/${project.id}`);await page.waitForFunction(()=>Boolean(window.sysgraf));
   await expect.poll(()=>page.evaluate(()=>window.sysgraf.native)).toBe(transport!=='fallback');
   const client=await page.evaluate(()=>window.sysgraf.client);
   await expect.poll(async()=>{const r=await request.post(base+'/tools/call',{data:{name:'browser_list',arguments:{}}});return (await r.json()).browsers.some(tab=>tab.id===client);}).toBe(true);
   async function call(name,input){
    const args=name.startsWith('browser_')?{...input,client}:input;
    if(transport==='cli'){
     try{return JSON.parse((await run(binary,['--url',baseURL,'--project',project.id,name,'--json',JSON.stringify(args)],{timeout:30000,maxBuffer:8*1024*1024})).stdout);}catch(error){throw new Error(error.stderr||error.message);}
    }
    if(transport==='fallback')return page.evaluate(([name,args])=>window.sysgraf.call(name,args),[name,args]);
    if(transport==='native'){
     const response=JSON.parse(await page.evaluate(async([name,args])=>{const c=document.modelContext||navigator.modelContext;return c.executeTool((await c.getTools()).find(tool=>tool.name===name),args);},[name,args]));
     if(response.isError)throw new Error(response.content[0].text);return JSON.parse(response.content[0].text);
    }
    const legacy=transport==='2025-11-25';const messages=legacy?[{jsonrpc:'2.0',id:0,method:'initialize',params:{protocolVersion:transport,capabilities:{},clientInfo:{name:'references-tests',version:'1'}}},{jsonrpc:'2.0',method:'notifications/initialized'}]:[];
    const meta=legacy?{}:{_meta:{'io.modelcontextprotocol/protocolVersion':transport,'io.modelcontextprotocol/clientInfo':{name:'references-tests',version:'1'},'io.modelcontextprotocol/clientCapabilities':{}}};
    messages.push({jsonrpc:'2.0',id:1,method:'tools/call',params:{...meta,name,arguments:args}});
    const stdout=await new Promise((resolve,reject)=>{const child=execFile(binary,['--url',baseURL,'--project',project.id,'mcp'],{timeout:30000,maxBuffer:8*1024*1024},(error,stdout)=>error?reject(error):resolve(stdout));child.stdin.on('error',reject);child.stdin.end(messages.map(message=>JSON.stringify(message)+'\n').join(''));});
    const response=stdout.trim().split('\n').map(JSON.parse).find(message=>message.id===1);expect(response.error).toBeUndefined();if(response.result.isError)throw new Error(response.result.content[0].text);return JSON.parse(response.result.content[0].text);
   }
   const collected=[];
   for(let offset=0;offset<803;offset+=100){const report=await call('concept_references',{revision:before.revision,id:'authenticate',offset,limit:100});expect(report.total).toBe(803);expect(report.offset).toBe(offset);expect(report.revision).toBe(before.revision);collected.push(...report.paths);}
   expect(collected).toHaveLength(803);expect(new Set(collected.map(path=>JSON.stringify(path))).size).toBe(803);
   for(let index=0;index<800;index++)expect(collected).toContainEqual(['links',`edge_${String(index).padStart(4,'0')}_${'x'.repeat(90)}`,'from']);
   await expect(call('concept_references',{revision:'stale',id:'authenticate'})).rejects.toThrow(/conflict|changed/i);
   await call('browser_concept_remove_open',{value:'authenticate'});
   await expect(call('browser_card_edit_validate',{})).rejects.toThrow(/referenced/i);
   const next=await call('browser_concept_references_page',{value:'next'});expect(next.references.offset).toBe(50);await expect(page.locator('#concept-reference-summary')).toContainText('51');
   const previous=await call('browser_concept_references_page',{value:'previous'});expect(previous.references.offset).toBe(0);
   await call('browser_card_edit_close',{});
   expect((await(await request.get(base+'/workspace')).json()).files).toEqual(before.files);
  }finally{await browser.close();}
 }
 expect(errors).toEqual([]);
});
