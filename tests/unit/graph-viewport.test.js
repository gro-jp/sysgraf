import {test} from 'node:test';
import assert from 'node:assert/strict';
import {cardIntersectsViewport,cardAccessibleName} from '../../static/graph.js';
import {setLocale,tFor} from '../../static/i18n.js';
globalThis.document={documentElement:{lang:''}};
globalThis.localStorage={setItem(){}};
const metrics={width:200,height:100};
const view={x:0,y:0,scale:1,width:800,height:600};
test('viewport details include touching edges, overscan and transformed cards without mutating geometry',()=>{
 for(const [node,padding,expected] of [[{x:800,y:0},0,true],[{x:801,y:0},0,false],[{x:-200,y:0},0,true],[{x:-201,y:0},0,false],[{x:0,y:600},0,true],[{x:0,y:601},0,false],[{x:900,y:0},100,true],[{x:901,y:0},100,false],[{x:0,y:-150,cardHeight:200},0,true]]){
  const before=structuredClone(node);assert.equal(cardIntersectsViewport(node,metrics,view,padding),expected,JSON.stringify(node));assert.deepEqual(node,before);
 }
 assert.equal(cardIntersectsViewport({x:4000,y:2000},metrics,{...view,x:-2000,y:-1000,scale:.5},0),true);
 assert.equal(cardIntersectsViewport({x:4000,y:2000},metrics,view,0),false);
 assert.equal(cardIntersectsViewport({x:0,y:0},metrics,{...view,width:0},0),false);
});
test('lightweight cards retain localized names, descriptions, missing translations and literal data',()=>{
 const node={kind:'read_model',name:{en:'Results <img>',ja:'結果'},description:{en:'Saved results',ja:'保存済み'},properties:{status:'ready',payload:'<script>alert(1)</script>'}};
 for(const mode of ['en','ja','en-ja','ja-en']){
  setLocale(mode);const name=cardAccessibleName(node);
  for(const lang of mode.split('-')){assert(name.includes(node.name[lang]));assert(name.includes(node.description[lang]));assert(name.includes(tFor('read_model',lang)));}
  assert(name.includes('status: ready'));assert(name.includes('<script>alert(1)</script>'));
  if(mode.includes('-'))assert(name.indexOf(node.name[mode.split('-')[0]])<name.indexOf(node.name[mode.split('-')[1]]));
 }
 setLocale('ja');assert(cardAccessibleName({...node,name:{en:'English fallback'}}).includes('English fallback'));
 setLocale('en-ja');assert(cardAccessibleName({...node,name:{en:'English only'}}).includes(tFor('missing_translation','ja')));
 setLocale('en');
});
