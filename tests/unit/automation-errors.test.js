import test from 'node:test';
import assert from 'node:assert/strict';
import {connect} from '../../static/automation.js';

async function harness(run,{queued=false,response,translate=key=>`translated:${key}`}={}){
 const names=['window','document','navigator','fetch'];
 const descriptors=new Map(names.map(name=>[name,Object.getOwnPropertyDescriptor(globalThis,name)]));
 const events=new Map(),registered=new Map(),requests=[],snapshots=[];
 const tool={name:'model_changes_save',inputSchema:{type:'object',properties:{},additionalProperties:false},annotations:{readOnlyHint:false}};
 const tools=[tool,...(queued?[{name:'operation_start',inputSchema:{properties:{tool:{enum:['model_changes_save']}}},annotations:{readOnlyHint:false}}]:[])];
 try{
  Object.defineProperty(globalThis,'window',{configurable:true,value:{addEventListener:(name,fn)=>events.set(name,fn)}});
  Object.defineProperty(globalThis,'document',{configurable:true,value:{modelContext:{registerTool:async value=>registered.set(value.name,value)}}});
  Object.defineProperty(globalThis,'navigator',{configurable:true,value:{sendBeacon(){}}});
  Object.defineProperty(globalThis,'fetch',{configurable:true,value:async(_url,input)=>{requests.push(JSON.parse(input.body));return response;}});
  const api=async path=>path==='/api/tools'?{tools}:path==='/api/browser/register'?{client:'tab'}:new Promise(()=>{});
  await connect({control:async()=>({}),viewState:()=>({project:'demo'}),api,apiPath:path=>path,setSnapshot:async value=>snapshots.push(value),toast(){},t:translate});
  await run({execute:registered.get(tool.name).execute,requests,snapshots});
 }finally{
  events.get('pagehide')?.();
  for(const [name,descriptor] of descriptors){if(descriptor)Object.defineProperty(globalThis,name,descriptor);else delete globalThis[name];}
 }
}

test('native WebMCP preserves direct API error codes and literal detail',async()=>{
 const detail='<script>not executed</script> ${literal}';
 await harness(async({execute,requests,snapshots})=>{
  const result=await execute({});
  assert.equal(result.isError,true);
  assert.deepEqual(result.structuredContent,{error:'conflict',detail});
  assert.deepEqual(result.content,[{type:'text',text:`translated:conflict\n${detail}`}]);
  assert.equal(requests.length,1);assert.deepEqual(snapshots,[]);
 },{response:{ok:false,json:async()=>({error:'conflict',detail})}});
});

test('native WebMCP preserves queued error identity across translated messages',async()=>{
 for(const locale of ['en','ja','en-ja','ja-en'])await harness(async({execute,requests,snapshots})=>{
  const result=await execute({});
  assert.equal(result.isError,true);
  assert.deepEqual(result.structuredContent,{error:'conflict',detail:'stale revision',operation_id:'operation-123'});
  assert.equal(result.content[0].text,`${locale}:conflict\nstale revision`);
  assert.equal(requests.length,1);assert.equal(requests[0].name,'operation_start');assert.deepEqual(snapshots,[]);
 },{queued:true,translate:key=>`${locale}:${key}`,response:{ok:true,json:async()=>({id:'operation-123',status:'failed',error:{status:409,error:'conflict',detail:'stale revision'}})}});
});

test('native WebMCP invalid arguments expose a code without dispatching',async()=>{
 await harness(async({execute,requests,snapshots})=>{
  const result=await execute({unexpected:true});
  assert.equal(result.isError,true);
  assert.deepEqual(result.structuredContent,{error:'invalid_arguments',detail:''});
  assert.equal(result.content[0].text,'translated:invalid_arguments');assert.deepEqual(requests,[]);assert.deepEqual(snapshots,[]);
 });
});

test('native WebMCP leaves uncoded failures as text and does not invent a code',async()=>{
 await harness(async({execute,requests,snapshots})=>{
  const result=await execute({});
  assert.equal(result.isError,true);assert.equal(result.structuredContent,undefined);
  assert.equal(result.content[0].text,'network unavailable');assert.deepEqual(snapshots,[]);
 },{response:{ok:false,json:async()=>{throw new Error('network unavailable');}}});
});
