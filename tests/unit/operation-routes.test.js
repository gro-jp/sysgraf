import test from 'node:test';
import assert from 'node:assert/strict';
import {operationFor} from '../../static/operation-routes.js';
test('workspace reads and reviewed changes retain their original arguments',()=>{
  assert.deepEqual(operationFor('/api/workspace'),{tool:'workspace_get',arguments:{}});
  const body={changes:{'auth.k':'model: Project {}'},revision:'captured'};
  assert.deepEqual(operationFor('/api/changes/save',body),{tool:'model_changes_save',arguments:body});
  assert.deepEqual(operationFor('/api/edits/preview',{revision:'r',edits:[]}),{tool:'model_edits_preview',arguments:{revision:'r',edits:[]}});
});
test('structural operations use their catalog names for both preview and save',()=>{
  for(const action of ['create','remove']) for(const phase of ['preview','save']) {
    assert.equal(operationFor(`/api/relationships/${action}/${phase}`,{}).tool,`relationship_${action}_${phase}`);
    for(const [plural,singular] of [['steps','step'],['transitions','transition']])
      assert.equal(operationFor(`/api/scenarios/${plural}/${action}/${phase}`,{}).tool,`scenario_${singular}_${action}_${phase}`);
  }
});
test('existing asynchronous assistants and job transport never recurse into the queue',()=>{
  for(const path of ['/api/tools/call','/api/proposals/scoped','/api/interviews','/api/generations','/api/preferences','https://example.com/api/workspace'])
    assert.equal(operationFor(path,{}),null);
  assert.equal(operationFor('/api/save'),null);
  assert.equal(operationFor('/api/workspace',{}),null);
});
test('concept creation runs through the model operation queue with exact arguments',()=>{
  const body={revision:'r',id:'new',node:{kind:'command'},file:'new.k',links:{}};
  for(const phase of ['preview','save'])assert.deepEqual(operationFor(`/api/concepts/create/${phase}`,body),{tool:`concept_create_${phase}`,arguments:body});
});

test('context creation uses cancellable project operations',()=>{
 const body={revision:'base',id:'billing',file:'contexts.k',name:{en:'Billing',ja:'請求'}};
 for(const phase of ['preview','save'])assert.deepEqual(operationFor(`/api/contexts/create/${phase}`,body),{tool:`context_create_${phase}`,arguments:body});
});

test('concept removal queues the captured revision and ID without introducing cascades',()=>{
 const body={revision:'reviewed',id:'unused'};
 for(const phase of ['preview','save'])assert.deepEqual(operationFor(`/api/concepts/remove/${phase}`,body),{tool:`concept_remove_${phase}`,arguments:body});
 assert.equal(operationFor('/api/concepts/remove/save'),null);
 assert.equal(operationFor('/api/concepts/remove/all',body),null);
});

test('reference pagination uses the same cancellable operation boundary as other reads',()=>{
 const body={revision:'r',id:'shared',offset:50,limit:50};
 assert.deepEqual(operationFor('/api/concepts/references',body),{tool:'concept_references',arguments:body});
});
