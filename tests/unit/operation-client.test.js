import test from 'node:test';
import assert from 'node:assert/strict';
import {runOperation,operationSummary} from '../../static/operation-client.js';
test('the status panel does not retain complete models or diagnostic source contents',()=>{
  const summary=operationSummary({id:'one',tool:'model_preview',status:'failed',can_cancel:false,result:{model:'large private content'},error:{error:'invalid_kcl',detail:'private source'}});
  assert.deepEqual(summary,{id:'one',tool:'model_preview',status:'failed',can_cancel:false,error:{error:'invalid_kcl'}});
});
test('polling returns the exact result without restarting the operation',async()=>{
  const calls=[],states=[],queue=[{id:'one',status:'queued'},{id:'one',status:'running'},{id:'one',status:'succeeded',result:{revision:'r'}}];
  const result=await runOperation(async(name,args)=>{calls.push([name,args]);return queue.shift();},{tool:'workspace_get',arguments:{}},r=>states.push(r.status),async()=>{});
  assert.deepEqual(result,{revision:'r'});
  assert.deepEqual(calls.map(c=>c[0]),['operation_start','operation_get','operation_get']);
  assert.deepEqual(calls[1][1],{id:'one'});
  assert.deepEqual(states,['queued','running','succeeded']);
});
test('a failed save retains conflict identity and details',async()=>{
  await assert.rejects(runOperation(async()=>({id:'one',status:'failed',error:{error:'conflict',detail:'stale',status:409}}),{}),e=>e.code==='conflict'&&e.detail==='stale'&&e.operationId==='one');
});
test('cancellation is distinct from failure and transport loss never retries a write',async()=>{
  await assert.rejects(runOperation(async()=>({id:'one',status:'cancelled'}),{}),e=>e.code==='operation_cancelled');
  let calls=0;
  await assert.rejects(runOperation(async()=>{if(++calls===1)return{id:'one',status:'running'};throw new Error('network');},{tool:'model_save',arguments:{}},()=>{},async()=>{}),e=>e.operationId==='one');
  assert.equal(calls,2);
});
