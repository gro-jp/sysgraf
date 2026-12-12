import test from 'node:test';
import assert from 'node:assert/strict';
import {connect} from '../../static/automation.js';

async function harness(run){
 const names=['window','document','navigator','fetch'];const originals=new Map(names.map(n=>[n,Object.getOwnPropertyDescriptor(globalThis,n)]));
 const events=new Map(),registered=new Map(),notices=[],calls=[];let reject=false,complete;
 const schema={type:'object',properties:{action:{type:'string'},value:{type:'string'},client:{type:'string'}},additionalProperties:false};
 const tools=[['browser_state',true],['browser_view',false],['browser_control',false],['workspace_get',true],['model_changes_save',false]].map(([name,readOnlyHint])=>({name,inputSchema:schema,annotations:{readOnlyHint}}));
 try{
  Object.defineProperty(globalThis,'window',{configurable:true,value:{addEventListener:(n,f)=>events.set(n,f)}});
  Object.defineProperty(globalThis,'document',{configurable:true,value:{modelContext:{registerTool:async tool=>registered.set(tool.name,tool)}}});
  Object.defineProperty(globalThis,'navigator',{configurable:true,value:{sendBeacon(){}}});
  Object.defineProperty(globalThis,'fetch',{configurable:true,value:async()=>({ok:!reject,json:async()=>reject?{error:'conflict'}:{revision:'new'}})});
  const api=async path=>path==='/api/tools'?{tools}:path==='/api/browser/register'?{client:'tab'}:new Promise(()=>{});
  const facade=await connect({control:async args=>{calls.push(args);if(reject)throw new Error('rejected');if(args.value==='deferred')await new Promise(resolve=>complete=resolve);return {};},viewState:()=>({project:'demo'}),api,apiPath:x=>x,setSnapshot:async()=>{},toast:x=>notices.push(x),t:(key,vars)=>({key,vars})});
  await run({facade,registered,notices,calls,reject:()=>reject=true,complete:()=>complete()});
 }finally{events.get('pagehide')?.();for(const[n,d]of originals){if(d)Object.defineProperty(globalThis,n,d);else delete globalThis[n];}}
}
test('read-only native, facade and generic browser actions do not announce tool names',async()=>{
 await harness(async({facade,registered,notices})=>{
  await facade.call('browser_state');await facade.call('browser_control',{action:'state'});await facade.call('workspace_get');await registered.get('browser_state').execute({});assert.deepEqual(notices,[]);
 });
});
test('external view action is acknowledged only after it succeeds without technical arguments',async()=>{
 await harness(async({facade,notices,complete})=>{
  const pending=facade.call('browser_view',{value:'deferred'});await Promise.resolve();assert.deepEqual(notices,[]);complete();await pending;assert.deepEqual(notices,[{key:'automation_action',vars:undefined}]);
 });
});
test('rejected browser and API actions never show an accepted notice',async()=>{
 await harness(async({facade,registered,notices,reject})=>{
  reject();await assert.rejects(facade.call('browser_view',{value:'list'}));const result=await registered.get('model_changes_save').execute({});assert.equal(result.isError,true);assert.deepEqual(notices,[]);
 });
});
test('wrong browser target is rejected before any announcement or control',async()=>{
 await harness(async({facade,notices,calls})=>{await assert.rejects(facade.call('browser_view',{client:'other',value:'list'}));assert.deepEqual(notices,[]);assert.deepEqual(calls,[]);});
});
test('successful server action receives one acknowledgement',async()=>{
 await harness(async({facade,notices})=>{await facade.call('model_changes_save');assert.deepEqual(notices,[{key:'automation_action',vars:undefined}]);});
});
