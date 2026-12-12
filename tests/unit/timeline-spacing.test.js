import {test} from 'node:test';
import assert from 'node:assert/strict';
import {swimlaneLayout,scenarioLayout} from '../../static/projections.js';
const nodes={a:{kind:'policy',name:{en:'First'}},b:{kind:'policy',name:{en:'Second'}}};
const model={nodes,links:{next:{from:'a',to:'b'}},scenarios:{flow:{steps:{one:{node:'a',order:1},two:{node:'b',order:2}},transitions:{next:{from:'one',to:'two'}}}}};
test('timeline geometry reserves measured relationship gutters without changing authored nodes',()=>{
 const before=structuredClone(model),spacing={columnGap:280,rowGap:64};
 for(const mode of ['en','ja','en-ja','ja-en'])for(const layout of [swimlaneLayout(model,Object.entries(nodes),mode,90,spacing),scenarioLayout(model,Object.entries(nodes),'flow',mode,90,spacing)]){
  assert.equal(layout.columnWidth-layout.card.width,280);
  assert.equal(layout.nodes[0][1].y-layout.headerHeight,32);
  assert.equal(layout.lanes[0].height,layout.card.height+64);
 }
 assert.deepEqual(model,before);
});
