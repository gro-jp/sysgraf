import test from 'node:test';
import assert from 'node:assert/strict';
import {connect} from '../../static/automation.js';

test('native context saves refresh only the owning project and previews never refresh',async()=>{
 const names=['window','document','navigator','fetch'];
 const descriptors=new Map(names.map(name=>[name,Object.getOwnPropertyDescriptor(globalThis,name)]));
 const events=new Map(),saved={revision:'new',model:{contexts:{billing:{en:'Billing'}}}},snapshots=[];
 try{
  Object.defineProperty(globalThis,'window',{configurable:true,value:{addEventListener:(name,handler)=>events.set(name,handler)}});
  Object.defineProperty(globalThis,'document',{configurable:true,value:{}});
  Object.defineProperty(globalThis,'navigator',{configurable:true,value:{sendBeacon(){}}});
  Object.defineProperty(globalThis,'fetch',{configurable:true,value:async()=>({ok:true,json:async()=>saved})});
  const tools=['context_create_preview','context_create_save'].map(name=>({name,inputSchema:{type:'object',properties:{project:{type:'string'}},additionalProperties:false}}));
  const api=async path=>path==='/api/tools'?{tools}:path==='/api/browser/register'?{client:'tab'}:new Promise(()=>{});
  const facade=await connect({control:async()=>({}),viewState:()=>({project:'one'}),api,apiPath:path=>path,setSnapshot:async snapshot=>snapshots.push(snapshot),toast(){},t:key=>key});
  await facade.call('context_create_preview');assert.deepEqual(snapshots,[]);
  await facade.call('context_create_save',{project:'two'});assert.deepEqual(snapshots,[]);
  await facade.call('context_create_save');assert.deepEqual(snapshots,[saved]);
  await facade.call('context_create_save',{project:'one'});assert.deepEqual(snapshots,[saved,saved]);
 }finally{
  events.get('pagehide')?.();
  for(const [name,descriptor] of descriptors){if(descriptor)Object.defineProperty(globalThis,name,descriptor);else delete globalThis[name];}
 }
});
