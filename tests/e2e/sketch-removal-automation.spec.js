import {test,expect,chromium} from '@playwright/test';
import {execFile} from 'node:child_process';
import {promisify} from 'node:util';
import {resolve} from 'node:path';
import {readFile} from 'node:fs/promises';

const run=promisify(execFile);
test('optional sketch removal uses the same reviewed source contract across automation transports',async({request,baseURL})=>{
 test.setTimeout(120000);
 const binary=resolve('target/debug/sgf'),source=await readFile('docs/examples/task-scenario.k','utf8');
 for(const transport of ['cli','mcp-2025-11-25','mcp-2026-07-28','native','fallback']){
  const project=await(await request.post('/api/projects',{data:{name:'Sketch removal '+transport}})).json(),base='/api/projects/'+project.id;
  const empty=await(await request.get(base+'/workspace')).json();
  const seeded=await request.post(base+'/changes/save',{data:{revision:empty.revision,changes:{'workspace.k':source}}});expect(seeded.ok(),await seeded.text()).toBe(true);
  const before=await seeded.json();let browser,page;
  try{
   if(['native','fallback'].includes(transport)){
    browser=await chromium.launch({args:[transport==='native'?'--enable-features=WebMCP,WebMCPTesting':'--disable-features=WebMCP,WebMCPTesting']});
    page=await browser.newPage();await page.goto(baseURL+'/projects/'+project.id);await page.waitForFunction(()=>window.sysgraf);
    await expect.poll(()=>page.evaluate(()=>window.sysgraf.native),{timeout:15000}).toBe(transport==='native');
   }
   async function call(name,args){
    if(transport==='cli')return JSON.parse((await run(binary,['--url',baseURL,'--project',project.id,name,'--json',JSON.stringify(args)],{timeout:30000,maxBuffer:8*1024*1024})).stdout);
    if(transport.startsWith('mcp-')){
     const version=transport.slice(4),legacy=version==='2025-11-25';
     const messages=legacy?[{jsonrpc:'2.0',id:0,method:'initialize',params:{protocolVersion:version,capabilities:{},clientInfo:{name:'sketch-removal-test',version:'1'}}},{jsonrpc:'2.0',method:'notifications/initialized'}]:[];
     const meta=legacy?{}:{_meta:{'io.modelcontextprotocol/protocolVersion':version,'io.modelcontextprotocol/clientInfo':{name:'sketch-removal-test',version:'1'},'io.modelcontextprotocol/clientCapabilities':{}}};
     messages.push({jsonrpc:'2.0',id:1,method:'tools/call',params:{...meta,name,arguments:args}});
     const stdout=await new Promise((resolve,reject)=>{
      const child=execFile(binary,['--url',baseURL,'--project',project.id,'mcp'],{timeout:30000,maxBuffer:8*1024*1024},(error,stdout)=>error?reject(error):resolve(stdout));
      child.stdin.on('error',reject);child.stdin.end(messages.map(x=>JSON.stringify(x)+'\n').join(''));
     });
     const result=stdout.trim().split('\n').map(JSON.parse).find(x=>x.id===1);expect(result.error).toBeUndefined();expect(result.result.isError).not.toBe(true);return JSON.parse(result.result.content[0].text);
    }
    if(transport==='native'){
     const response=JSON.parse(await page.evaluate(async([name,args])=>{const api=document.modelContext||navigator.modelContext;const tool=(await api.getTools()).find(tool=>tool.name===name);return api.executeTool(tool,args);},[name,args]));
     expect(response.isError).not.toBe(true);return JSON.parse(response.content[0].text);
    }
    return page.evaluate(([name,args])=>window.sysgraf.call(name,args),[name,args]);
   }
   const input={revision:before.revision,edits:[{path:['nodes','board','sketch'],remove:true}]};
   const candidate=await call('model_edits_preview',input),expected=structuredClone(before.model);delete expected.nodes.board.sketch;
   expect(candidate.model).toEqual(expected);
   expect((await(await request.get(base+'/workspace')).json()).files).toEqual(before.files);
   const saved=await call('model_edits_save',input);expect(saved.model).toEqual(expected);
   expect((await(await request.get(base+'/workspace')).json()).files).toEqual(saved.files);
  }finally{await browser?.close();}
 }
});
