import test from 'node:test';
import assert from 'node:assert/strict';
import {casesForNode} from '../../static/behaviors.js';
import {diffModels} from '../../static/graph.js';
test('behavior cases follow referenced concepts and their owning intent without duplication',()=>{
 const model={behaviors:{one:{intent:'story',nodes:['add','story']},two:{intent:'other',nodes:['add']},three:{intent:'other',nodes:['elsewhere']}}};
 assert.deepEqual(casesForNode(model,'story').map(([id])=>id),['one']);
 assert.deepEqual(casesForNode(model,'add').map(([id])=>id),['one','two']);
 assert.deepEqual(casesForNode(model,'missing'),[]);
 assert.deepEqual(casesForNode({},'add'),[]);
});
test('behavior-only proposals report added, changed and removed expectations',()=>{
 const before={nodes:{},links:{},behaviors:{old:{when:'before'},removed:{}}};
 const after={nodes:{},links:{},behaviors:{old:{when:'after'},added:{}}};
 assert.deepEqual(diffModels(before,after).behaviors,{added:['added'],changed:['old'],removed:['removed']});
});
