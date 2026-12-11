import test from 'node:test';
import assert from 'node:assert/strict';
import {visibleNodes} from '../../static/graph.js';
const model={nodes:{
 journey:{kind:'intent',context:'front',intent:'',name:{en:'Journey'}},
 local:{kind:'command',context:'front',intent:'journey',name:{en:'Start'}},
 shared:{kind:'view',context:'front',intent:'original',name:{en:'Shared screen',ja:'共有画面'}},
 remote:{kind:'service',context:'back',intent:'',name:{en:'Remote service'}},
 unrelated:{kind:'view',context:'front',intent:'other',name:{en:'Other'}}
},scenarios:{first:{intent:'journey',steps:{a:{node:'shared'},b:{node:'shared'}}},second:{intent:'journey',steps:{c:{node:'remote'}}},other:{intent:'other',steps:{d:{node:'unrelated'}}}}};
const ids=filters=>visibleNodes(model,filters).map(([id])=>id);
test('use-case focus includes referenced shared concepts once without changing ownership',()=>{
 const before=structuredClone(model);
 assert.deepEqual(ids({intent:'journey'}),['journey','local','shared','remote']);
 assert.deepEqual(model,before);
});
test('shared membership still respects explicit context and localized search filters',()=>{
 assert.deepEqual(ids({intent:'journey',context:'front',search:'共有'}),['shared']);
 assert.deepEqual(ids({intent:'journey',context:'front',search:'Remote'}),[]);
 assert.deepEqual(ids({intent:'missing'}),[]);
});
test('scenario edits immediately change membership and legacy models keep their filtering',()=>{
 const edited=structuredClone(model);delete edited.scenarios.first;
 assert.deepEqual(visibleNodes(edited,{intent:'journey'}).map(([id])=>id),['journey','local','remote']);
 delete edited.scenarios;
 assert.deepEqual(visibleNodes(edited,{intent:'journey'}).map(([id])=>id),['journey','local']);
 assert.equal(ids({}).length,5);
});
