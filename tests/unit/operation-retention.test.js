import test from 'node:test';
import assert from 'node:assert/strict';
import * as operations from '../../static/operation-client.js';
const load=(id,status='succeeded')=>({id,tool:'workspace_get',status,can_cancel:status==='running'});
test('a completed load replaces only earlier successful load notices without mutating records',()=>{
  const records=[load('old'),load('latest'),load('active','running'),load('queued','queued'),load('failure','failed'),load('cancelled','cancelled'),{id:'save',tool:'model_save',status:'succeeded'},{id:'preview',tool:'model_preview',status:'succeeded'}];
  const before=structuredClone(records);
  assert.deepEqual(operations.supersededLoadIds(records,load('latest')),['old']);
  assert.deepEqual(records,before);
});
test('pending or unsuccessful loads and other operations do not replace completed notices',()=>{
  const records=[load('old')];
  for(const status of ['queued','running','failed','cancelled'])assert.deepEqual(operations.supersededLoadIds(records,load('new',status)),[]);
  for(const tool of ['model_save','model_changes_save','model_preview','model_export'])assert.deepEqual(operations.supersededLoadIds(records,{id:'new',tool,status:'succeeded'}),[]);
  assert.deepEqual(operations.supersededLoadIds([],load('new')),[]);
});
