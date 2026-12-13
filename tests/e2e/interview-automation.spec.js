import {test,chromium,expect} from '@playwright/test';
import {execFile} from 'node:child_process';
import {promisify} from 'node:util';
import {resolve} from 'node:path';

// Existing behavior characterization using synthetic projects and deterministic providers.
// A nonrecommended choice must remain the user's decision through every adapter.
test('interview alternatives and actual choices remain linked to behavior specs through every transport',async({baseURL},testInfo)=>{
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
 project=await api('/api/projects',{name:'Interview lifecycle '+transport});const prefix='/api/projects/'+project.id;
 const original=await api(prefix+'/workspace');
 const browser=await chromium.launch({args:[transport==='fallback'?'--disable-features=WebMCP,WebMCPTesting':'--enable-features=WebMCP,WebMCPTesting']});
 try{
  const page=await browser.newPage();page.on('pageerror',e=>errors.push(e.message));let client;
  async function ready(){await page.waitForFunction(()=>window.sysgraf);await expect.poll(()=>page.evaluate(()=>window.sysgraf.native),{timeout:15000}).toBe(transport!=='fallback');client=await page.evaluate(()=>window.sysgraf.client);await expect.poll(async()=>{const tabs=await api(prefix+'/tools/call',{name:'browser_list',arguments:{}});return tabs.browsers.some(t=>t.id===client);}).toBe(true);}
  await page.goto(base+'/projects/'+project.id);await ready();
  async function call(name,args={}){
   let result;
   if(transport==='cli'){
    try{result=JSON.parse((await run(binary,['--url',base,'--project',project.id,name,'--json',JSON.stringify(name.startsWith('browser_')?{...args,client}:args)],{timeout:60000,maxBuffer:8*1024*1024})).stdout);}
    catch(error){throw new Error(error.stderr||error.message);}
   }else if(transport.startsWith('mcp-'))result=await mcp(name,name.startsWith('browser_')?{...args,client}:args,transport.slice(4));
   else if(transport==='native'){
    const response=JSON.parse(await page.evaluate(async([name,args])=>{const api=document.modelContext||navigator.modelContext;const tool=(await api.getTools()).find(t=>t.name===name);if(!tool)throw new Error('Missing native tool: '+name);return api.executeTool(tool,args);},[name,args]));
    if(response.isError)throw new Error(response.content[0].text);result=JSON.parse(response.content[0].text);
   }else result=await page.evaluate(([name,args])=>window.sysgraf.call(name,args),[name,args]);
   checks.push({transport,tool:name});return result;
  }

  const started=await call('interview_start',{story:'As a patient I want accessible booking; decision traceability',locale:'en-ja',engine:'codex'});
  await expect.poll(async()=>(await call('interview_get',{id:started.id})).status,{timeout:60000}).toBe('question');
  const question=await call('interview_get',{id:started.id});
  expect(question.question.options).toHaveLength(2);expect(question.question.options.filter(o=>o.recommended)).toHaveLength(1);
  await call('browser_story_open',{id:started.id});await expect(page.locator('#interview-question')).toContainText(question.question.text.en);
  await page.reload();await ready();expect((await call('interview_get',{id:started.id})).question).toEqual(question.question);
  await call('interview_answer',{id:started.id,version:question.version,option:'staff'});
  await expect.poll(async()=>(await call('interview_get',{id:started.id})).status,{timeout:60000}).toBe('ready');
  const readyInterview=await call('interview_get',{id:started.id});
  expect(readyInterview.answers).toHaveLength(1);expect(readyInterview.answers[0].question).toEqual(question.question);
  const decisions=(await call('decision_list')).decisions;expect(decisions).toHaveLength(1);
  const decision=decisions[0];expect(decision.alternatives).toEqual(question.question.options);expect(decision.selected.option_id).toBe('staff');expect(decision.selected.option_label).toEqual(question.question.options[1].label);
  expect(decision.user_rationale).toBeNull();expect(decision.behavior_seed.status).toBe('needs_specification');
  const exported=await call('decision_export',{format:'json'});expect(JSON.parse(exported.content)).toEqual(decisions);
  const markdown=await call('decision_export',{format:'markdown',locale:'ja-en'});
  for(const option of question.question.options)for(const lang of ['en','ja']){expect(markdown.content).toContain(option.label[lang]);expect(markdown.content).toContain(option.reason[lang]);}
  expect((await call('workspace_get')).files).toEqual(original.files);
  await call('browser_story_open',{id:started.id});await call('browser_story_review',{id:started.id});await expect(page.locator('#proposal-source-dialog')).toBeVisible();await call('browser_proposal_review_close');
  await call('interview_apply',{id:started.id});
  const applied=await call('workspace_get');expect(applied.model.behaviors.booking_access.decision_ids).toEqual([decision.id]);expect(applied.model.nodes.booking_customer).toBeDefined();
  await page.reload();await ready();expect((await call('workspace_get')).files).toEqual(applied.files);expect((await call('decision_list')).decisions).toEqual(decisions);
  await call('browser_decision_open',{value:decision.id});await expect(page.locator('#decision-list')).toContainText(question.question.text.en);await expect(page.locator('#decision-list [data-selected="true"]')).toHaveCount(1);await expect(page.locator('#decision-list [data-selected="true"]')).toContainText('Staff');
  checks.push({transport,lifecycle:'recorded actual nonrecommended choice and linked behavior survive application and reload'});
 }finally{await browser.close();}
}
expect(errors).toEqual([]);
await testInfo.attach('interview-adapter-checks',{body:JSON.stringify({checks,errors},null,2),contentType:'application/json'});
});
