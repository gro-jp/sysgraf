import {test} from 'node:test';
import assert from 'node:assert/strict';
import {scenarioLayout} from '../../static/projections.js';
const model={nodes:{screen:{kind:'view',name:{en:'Screen'},x:7,y:9},command:{kind:'command',name:{en:'Send'},x:20,y:30}},links:{unused:{from:'screen',to:'command'}},scenarios:{flow:{steps:{before:{node:'screen',order:1,description:{en:'Before'}},send:{node:'command',order:2,description:{en:'Send'}},after:{node:'screen',order:100000,description:{en:'After'}},parallel:{node:'screen',order:100000,description:{en:'Parallel'}}},transitions:{a:{from:'before',to:'send',label:{en:'Sends'}},b:{from:'send',to:'after',label:{en:'Shows'}},retry:{from:'after',to:'before',label:{en:'Retry'}}}}}};
test('scenario occurrences reuse concepts with authored ordering and explicit transitions',()=>{
  const before=structuredClone(model);
  const layout=scenarioLayout(model,Object.entries(model.nodes),'flow','en');
  assert.equal(layout.nodes.length,4);
  assert.deepEqual(layout.columnLabels,[1,2,100000]);
  assert.equal(layout.columns,3);
  assert.equal(layout.nodes.find(([id])=>id==='before')[1].concept,'screen');
  assert.equal(layout.nodes.find(([id])=>id==='after')[1].concept,'screen');
  assert.equal(layout.nodes.find(([id])=>id==='before')[1].description.en,'Before');
  assert.deepEqual(layout.links,model.scenarios.flow.transitions);
  assert.deepEqual(model,before);
});
test('parallel occurrences never overlap in all four language modes',()=>{
  for(const mode of ['en','ja','en-ja','ja-en']){
    const layout=scenarioLayout(model,Object.entries(model.nodes),'flow',mode);
    const a=layout.nodes.find(([id])=>id==='after')[1],b=layout.nodes.find(([id])=>id==='parallel')[1];
    assert.equal(a.x,b.x);assert.ok(Math.abs(a.y-b.y)>=layout.card.height);
    assert.ok(layout.width<3000,'Sparse logical step numbers must not allocate empty columns');
  }
});
test('scenario filtering preserves repeated occurrences without inventing shortcut edges',()=>{
  const layout=scenarioLayout(model,[['screen',model.nodes.screen]],'flow','en');
  assert.equal(layout.nodes.length,3);
  assert.deepEqual(Object.keys(layout.links),['retry']);
  assert.deepEqual(layout.columnLabels,[1,100000]);
  assert.equal(scenarioLayout(model,[],'flow').nodes.length,0);
});

test('proposal differences include scenario-only changes and removals',async()=>{
  const {diffModels}=await import('../../static/graph.js');
  const next=structuredClone(model);next.scenarios.flow.steps.after.order=3;
  next.scenarios.second={steps:{},transitions:{}};
  const diff=diffModels(model,next);
  assert.deepEqual(diff.scenarios,{added:['second'],changed:['flow'],removed:[]});
  assert.deepEqual(diffModels(next,model).scenarios.removed,['second']);
});

test('an unknown scenario fails explicitly instead of silently showing another flow',()=>{
  assert.throws(()=>scenarioLayout(model,Object.entries(model.nodes),'unknown'),/invalid_scenario/);
});

test('prototype property names are not mistaken for authored scenarios',()=>{
  for(const id of ['constructor','toString','__proto__'])assert.throws(()=>scenarioLayout(model,Object.entries(model.nodes),id),/invalid_scenario/);
});

test('a compact lane axis leaves room for a complete bilingual card on a 390px phone',()=>{
  const layout=scenarioLayout(model,Object.entries(model.nodes),'flow','en-ja',90);
  assert.equal(layout.axisWidth,90);
  assert.ok(layout.nodes.find(([id])=>id==='before')[1].x+layout.card.width<=390);
});

test('screen sketches inherit from concepts but occurrence overrides remain independent',()=>{
  const value=structuredClone(model);
  value.nodes.screen.sketch={title:{en:'Default'},elements:[{id:'save',kind:'action',label:{en:'Save'}}]};
  value.scenarios.flow.steps.after.sketch={title:{en:'Done'},elements:[]};
  const original=structuredClone(value);
  const layout=scenarioLayout(value,Object.entries(value.nodes),'flow');
  assert.deepEqual(layout.nodes.find(([id])=>id==='before')[1].sketch,value.nodes.screen.sketch);
  assert.deepEqual(layout.nodes.find(([id])=>id==='after')[1].sketch,value.scenarios.flow.steps.after.sketch);
  assert.deepEqual(value,original);
  assert.ok(layout.nodes.find(([id])=>id==='before')[1].cardHeight>180,'sketches need space separate from concept descriptions');
  assert.equal(layout.nodes.find(([id])=>id==='send')[1].cardHeight,layout.card.height,'commands must retain compact dimensions');
  for(const lane of layout.lanes)for(const [,node] of layout.nodes.filter(([,n])=>n.kind===lane.id))assert.ok(node.y+(node.cardHeight??layout.card.height)<=lane.y+lane.height);
});
