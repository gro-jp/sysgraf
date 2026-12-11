import test from 'node:test';
import assert from 'node:assert/strict';
import {conceptPosition} from '../../static/concept-position.js';
test('new concepts are placed below existing cards in their own context without moving them',()=>{
  const nodes={a:{context:'one',x:30,y:130},b:{context:'one',x:810,y:350},c:{context:'two',x:0,y:99000}};
  const before=JSON.stringify(nodes);
  assert.deepEqual(conceptPosition(nodes,'one'),{x:40,y:570});
  assert.deepEqual(conceptPosition({},'one'),{x:40,y:40});
  assert.equal(JSON.stringify(nodes),before);
});
test('near the coordinate limit placement finds a bounded free cell instead of overlapping or exceeding the schema',()=>{
  const nodes={a:{context:'one',x:40,y:100000},b:{context:'one',x:30,y:0}};
  const p=conceptPosition(nodes,'one');
  assert.ok(p.x>=0&&p.x<=100000&&p.y>=0&&p.y<=100000);
  for(const n of Object.values(nodes))assert.ok(p.x+212<=n.x||n.x+212<=p.x||p.y+132<=n.y||n.y+132<=p.y);
});
test('fallback placement accounts for bilingual cards being slightly larger in authored coordinates',async()=>{
  const {cardMetrics}=await import('../../static/graph.js');
  const nodes={a:{context:'one',x:255,y:40},limit:{context:'one',x:100000,y:100000}};
  const p=conceptPosition(nodes,'one');
  for(const mode of ['en','ja','en-ja','ja-en']){
    const m=cardMetrics(mode),width=m.width/m.scaleX,height=m.height/m.scaleY;
    for(const n of Object.values(nodes))assert.ok(p.x+width<=n.x||n.x+width<=p.x||p.y+height<=n.y||n.y+height<=p.y,`overlap in ${mode}`);
  }
});
