import {test,chromium,expect} from '@playwright/test';
import {resolve} from 'node:path';
import {execFile} from 'node:child_process';
import {promisify} from 'node:util';
// Regression: real catalog validation, adapters, KCL persistence and rendered sketch.
test('screen sketches can be created through every automation transport',async({baseURL},testInfo)=>{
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
 project=await api('/api/projects',{name:'Sketch authoring '+transport});const prefix='/api/projects/'+project.id;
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
  const context=await api(prefix+'/tools/call',{name:'context_create_save',arguments:{revision:original.revision,id:'tasks',file:'tasks.k',name:{en:'Tasks',ja:'タスク'}}});
  const sketch={title:{en:'<script>Task board</script>',ja:'タスク一覧'},elements:[
   {id:'name',kind:'field',label:{en:'Name',ja:'名前'}},
   {id:'add',kind:'action',label:{en:'Add',ja:'追加'},value:{en:'Create task',ja:'タスクを作成'}}
  ]};
  const input={revision:context.revision,id:'screen',file:'screen.k',node:{kind:'view',name:{en:'Task screen',ja:'タスク画面'},description:{en:'Create a task',ja:'タスクを作成'},context:'tasks',intent:'',x:0,y:0,properties:{},sketch}};
  const preview=await call('concept_create_preview',input);
  expect(preview.model.nodes.screen.sketch.title).toEqual(sketch.title);
  expect(preview.model.nodes.screen.sketch.elements[0].value).toEqual({en:'',ja:''});
  expect(await api(prefix+'/workspace')).toEqual(context);
  const saved=await call('concept_create_save',input);
  expect(saved.model).toEqual(preview.model);
  expect(await api(prefix+'/workspace')).toEqual(saved);
  const invalid=structuredClone(input);invalid.revision=saved.revision;invalid.id='duplicate_elements';invalid.node.sketch.elements[1].id='name';
  await expect(call('concept_create_save',invalid)).rejects.toThrow(/invalid_sketch|unique element identifiers/);
  expect(await api(prefix+'/workspace')).toEqual(saved);
  for(const [file,source] of Object.entries(context.files))expect(saved.files[file]).toBe(source);
  if(!['native','fallback'].includes(transport))await call('browser_refresh');
  await expect(page.locator('.graph-node[data-id="screen"]')).toHaveCount(1);
  await call('browser_select',{value:'screen'});
  await expect(page.locator('#detail-content')).toContainText(sketch.title.en);
  await expect(page.locator('#detail-content script')).toHaveCount(0);
  await page.reload();await ready();
  expect((await api(prefix+'/workspace')).model.nodes.screen.sketch).toEqual(saved.model.nodes.screen.sketch);
  await expect(call('concept_create_save',input)).rejects.toThrow(/conflict|workspace changed/i);
  expect(await api(prefix+'/workspace')).toEqual(saved);
 }finally{await browser.close();}
}
expect(errors).toEqual([]);
await testInfo.attach('sketch-creation-adapters',{body:JSON.stringify(checks,null,2),contentType:'application/json'});
});
