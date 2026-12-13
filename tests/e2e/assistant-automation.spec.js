import {test,expect,chromium} from '@playwright/test';
import {execFile} from 'node:child_process';
import {promisify} from 'node:util';
import {resolve} from 'node:path';

// Characterize existing engine selection through actual adapters and fixture CLIs.
// These tests do not claim live-provider authentication or historical TDD.
test('automation session engine overrides route answers without changing the application default',async({request,baseURL},testInfo)=>{
 test.setTimeout(180000);
 const binary=resolve('target/debug/sgf'),run=promisify(execFile),checks=[],errors=[];
 const original=await(await request.get('/api/preferences')).json();
 const demo=await(await request.get('/api/workspace')).json();
 try{
  for(const [transport,preferred,engine] of [['cli','agy','claude'],['2025-11-25','claude','codex'],['2026-07-28','codex','agy'],['native','agy','claude'],['fallback','claude','codex']]){
   const project=await(await request.post('/api/projects',{data:{name:`Assistant adapter ${transport}`}})).json();const prefix='/api/projects/'+project.id;
   const empty=await(await request.get(prefix+'/workspace')).json();
   const saved=await request.post(prefix+'/changes/save',{data:{revision:empty.revision,changes:Object.fromEntries(Object.entries(demo.files).filter(([name])=>name!=='schema.k'))}});
   expect(saved.ok(),await saved.text()).toBe(true);const before=await saved.json();
   const browser=await chromium.launch({args:[transport==='fallback'?'--disable-features=WebMCP,WebMCPTesting':'--enable-features=WebMCP,WebMCPTesting']});
   try{
    const page=await browser.newPage();page.on('pageerror',error=>errors.push(error.message));
    await page.goto(baseURL+'/projects/'+project.id);await page.waitForFunction(()=>Boolean(window.sysgraf));
    await expect.poll(()=>page.evaluate(()=>window.sysgraf.native)).toBe(transport!=='fallback');
    let client=await page.evaluate(()=>window.sysgraf.client);
    await expect.poll(async()=>{const r=await request.post(prefix+'/tools/call',{data:{name:'browser_list',arguments:{}}});return (await r.json()).browsers.some(b=>b.id===client);}).toBe(true);
    async function call(name,input={}){
     const args=name.startsWith('browser_')?{...input,client}:input;
     if(transport==='cli')return JSON.parse((await run(binary,['--url',baseURL,'--project',project.id,name,'--json',JSON.stringify(args)],{timeout:30000,maxBuffer:8*1024*1024})).stdout);
     if(transport==='fallback')return page.evaluate(([name,args])=>window.sysgraf.call(name,args),[name,args]);
     if(transport==='native'){
      const response=JSON.parse(await page.evaluate(async([name,args])=>{const c=document.modelContext||navigator.modelContext;return c.executeTool((await c.getTools()).find(t=>t.name===name),args);},[name,args]));
      expect(response.isError).not.toBe(true);return JSON.parse(response.content[0].text);
     }
     const legacy=transport==='2025-11-25';const messages=legacy?[{jsonrpc:'2.0',id:0,method:'initialize',params:{protocolVersion:transport,capabilities:{},clientInfo:{name:'assistant-parity',version:'1'}}},{jsonrpc:'2.0',method:'notifications/initialized'}]:[];
     const meta=legacy?{}:{_meta:{'io.modelcontextprotocol/protocolVersion':transport,'io.modelcontextprotocol/clientInfo':{name:'assistant-parity',version:'1'},'io.modelcontextprotocol/clientCapabilities':{}}};
     messages.push({jsonrpc:'2.0',id:1,method:'tools/call',params:{...meta,name,arguments:args}});
     const stdout=await new Promise((resolve,reject)=>{const child=execFile(binary,['--url',baseURL,'--project',project.id,'mcp'],{timeout:30000,maxBuffer:8*1024*1024},(error,stdout)=>error?reject(error):resolve(stdout));child.stdin.on('error',reject);child.stdin.end(messages.map(m=>JSON.stringify(m)+'\n').join(''));});
     const response=stdout.trim().split('\n').map(JSON.parse).find(m=>m.id===1);expect(response.error).toBeUndefined();expect(response.result.isError).not.toBe(true);return JSON.parse(response.result.content[0].text);
    }
    const preferences=await call('preferences_get');
    await call('preferences_set',{engine:preferred,revision:preferences.revision});
    const intent=Object.entries(before.model.nodes).find(([,node])=>node.kind==='intent'&&node.context==='identity')[0];
    await call('browser_intent',{value:intent});await call('browser_scope',{value:'intent',id:intent});
    await expect(page.locator('#refine-scope-kind')).toHaveValue('intent');
    await expect(page.locator('#refine-scope-target')).toHaveValue(intent);
    await expect(page.locator('#assistant-engine')).toHaveValue(preferred);
    await call('browser_assistant_engine',{value:engine});
    await expect(page.locator('#assistant-engine')).toHaveValue(engine);
    const selected=await call('browser_state');expect(selected.assistantEngine).toBe(engine);expect(selected.preferredEngine).toBe(preferred);
    await call('browser_chat_prompt',{value:'Explain without changing the model'});
    const submitted=page.waitForRequest(r=>r.url().endsWith('/proposals/scoped')&&r.method()==='POST',{timeout:30000});
    await page.locator('#send-chat').click();
    expect((await submitted).postDataJSON().engine).toBe(engine);
    await expect(page.locator('#chat-messages')).toContainText(engine==='codex'?'The existing model already expresses this decision.':`Response from ${engine}`,{timeout:30000});
    const conversation=await page.locator('#refinement-conversation').inputValue();expect(conversation).toBeTruthy();
    const record=await call('refinement_get',{id:conversation});expect(record.turns.at(-1).engine).toBe(engine);
    expect((await call('preferences_get')).engine).toBe(preferred);
    await page.reload();await page.waitForFunction(()=>Boolean(window.sysgraf));
    await expect.poll(()=>page.evaluate(()=>window.sysgraf.native)).toBe(transport!=='fallback');
    client=await page.evaluate(()=>window.sysgraf.client);
    await expect.poll(async()=>{const r=await request.post(prefix+'/tools/call',{data:{name:'browser_list',arguments:{}}});return (await r.json()).browsers.some(b=>b.id===client);}).toBe(true);
    await call('browser_refinement_open',{id:conversation});
    await expect(page.locator('#refinement-conversation')).toHaveValue(conversation);
    await expect(page.locator('#assistant-engine')).toHaveValue(engine);
    expect((await(await request.get(prefix+'/workspace')).json()).files).toEqual(before.files);
    checks.push({transport,preferred,session_engine:engine,response_attributed:true,default_unchanged:true,reload_preserved:true});
   }finally{await browser.close();}
  }
 }finally{
  const current=await(await request.get('/api/preferences')).json();const restored=await request.post('/api/preferences',{data:{engine:original.engine,revision:current.revision}});expect(restored.ok()).toBe(true);
 }
 expect(errors).toEqual([]);expect(checks).toHaveLength(5);
 await testInfo.attach('assistant-adapter-checks',{body:JSON.stringify(checks,null,2),contentType:'application/json'});
});
