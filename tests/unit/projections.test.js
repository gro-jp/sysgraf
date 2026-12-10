import {test} from 'node:test';
import assert from 'node:assert/strict';
import {flowRanks, typeLanes, swimlaneLayout, legendKinds} from '../../static/projections.js';
const model = {
  contexts:{orders:{en:'Orders',ja:'注文'},shipping:{en:'Shipping',ja:'配送'}},
  lanes:{customer:{en:'Customer',ja:'顧客'},service:{en:'Order service',ja:'注文サービス'}},
  nodes:{
    buyer:{kind:'principal',context:'orders',intent:'order',lane:'customer',x:12,y:10},
    order:{kind:'intent',context:'orders',intent:'order',lane:'customer',x:32,y:10},
    place:{kind:'command',context:'orders',intent:'order',lane:'service',x:52,y:10},
    placed:{kind:'event',context:'orders',intent:'order',lane:'service',x:72,y:10},
    dispatch:{kind:'command',context:'shipping',intent:'',x:92,y:10},
  },
  links:{a:{from:'buyer',to:'order'},b:{from:'order',to:'place'},c:{from:'place',to:'placed'},d:{from:'placed',to:'dispatch'}},
};
const entries=()=>Object.entries(model.nodes);
test('vertical lanes group element types while preserving domain ownership',()=>{
  const lanes=typeLanes(entries());
  assert.deepEqual(lanes.map(l=>[l.id,l.nodes.map(([id])=>id)]),[
    ['principal',['buyer']],['intent',['order']],['command',['place','dispatch']],['event',['placed']],
  ]);
  assert.equal(lanes.find(l=>l.id==='command').nodes[1][1].context,'shipping');
});
test('flow ranks respect dependencies and keep cycles together without dropping nodes',()=>{
  const links={...model.links,retry:{from:'placed',to:'place'}};
  const ranks=flowRanks(entries(),links);
  assert.equal(ranks.size,5);
  assert.ok(ranks.get('buyer')<ranks.get('order'));
  assert.ok(ranks.get('order')<ranks.get('place'));
  assert.equal(ranks.get('place'),ranks.get('placed'));
  assert.ok(ranks.get('placed')<ranks.get('dispatch'));
});
test('filtered projections exclude outside edges and retain disconnected elements',()=>{
  const ranks=flowRanks(entries().filter(([id])=>['buyer','placed','dispatch'].includes(id)),model.links);
  assert.equal(ranks.size,3);
  assert.equal(ranks.get('buyer'),0);
  assert.ok(ranks.get('placed')<ranks.get('dispatch'));
});
test('swimlane geometry avoids collisions in cycles and changes no authored coordinates',()=>{
  const before=structuredClone(model);
  const cyclic={...model,links:{...model.links,retry:{from:'placed',to:'place'}}};
  for(const mode of ['en','ja','en-ja','ja-en']) {
    const result=swimlaneLayout(cyclic,entries(),mode);
    assert.equal(result.nodes.length,5);
    for(let i=0;i<result.nodes.length;i++) for(let j=i+1;j<result.nodes.length;j++) {
      const a=result.nodes[i][1],b=result.nodes[j][1];
      assert.ok(a.x+result.card.width<=b.x||b.x+result.card.width<=a.x||a.y+result.card.height<=b.y||b.y+result.card.height<=a.y);
    }
    assert.ok(result.lanes.every(l=>l.height>0));
  }
  assert.deepEqual(model,before);
});
test('empty projections and deep flows are bounded and do not recurse on the JS stack',()=>{
  assert.equal(swimlaneLayout(model,[],'en').nodes.length,0);
  const nodes=Array.from({length:10000},(_,i)=>[String(i),{context:'orders'}]);
  const links=Object.fromEntries(nodes.slice(1).map(([id],i)=>[id,{from:String(i),to:id}]));
  const ranks=flowRanks(nodes,links);
  assert.equal(ranks.get('9999'),9999);
});
test('a four-type monolingual flow fits a normal desktop canvas vertically',()=>{
  const layout=swimlaneLayout(model,entries(),'en');
  assert.ok(layout.height<=700,`Timeline height ${layout.height} hides its fourth type row`);
});

test('explicit DDD roles have stable lanes and event-to-handler information flow',()=>{
  const nodes=Object.entries({handler:{kind:'event_handler'},address:{kind:'value_object'},carrier:{kind:'external_system'},event:{kind:'event'},actor:{kind:'principal'}});
  const links={subscription:{from:'event',to:'handler'},output:{from:'handler',to:'carrier'}};
  assert.deepEqual(typeLanes(nodes).map(l=>l.id),['principal','external_system','event','event_handler','value_object']);
  const ranks=flowRanks(nodes,links);
  assert.ok(ranks.get('event')<ranks.get('handler'));
  assert.ok(ranks.get('handler')<ranks.get('carrier'));
  for(const mode of ['en','ja','en-ja','ja-en']){
    const layout=swimlaneLayout({links},nodes,mode);
    assert.equal(layout.nodes.length,5);
    assert.equal(layout.lanes.length,5);
  }
});

test('legend kinds follow filtered concepts and authored scenario occurrences',()=>{
  const nodes=Object.entries({handler:{kind:'event_handler'},address:{kind:'value_object'},carrier:{kind:'external_system'},event:{kind:'event'}});
  const m={scenarios:{one:{steps:{a:{node:'event'},b:{node:'handler'},c:{node:'handler'}}}}};
  assert.deepEqual(legendKinds(m,nodes),['external_system','event','event_handler','value_object']);
  assert.deepEqual(legendKinds(m,nodes,'one'),['event','event_handler']);
  assert.deepEqual(legendKinds(m,nodes.filter(([id])=>id==='handler'),'one'),['event_handler']);
  assert.deepEqual(legendKinds(m,[]),[]);
  assert.deepEqual(legendKinds(m,nodes.filter(([id])=>id==='address'),'one'),[]);
});
