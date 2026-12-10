import {test} from 'node:test';
import assert from 'node:assert/strict';
import {contextTree} from '../../static/projections.js';
const model={contexts:{identity:{en:'Identity',ja:'認証'},care:{en:'Care',ja:'診療'}},nodes:{
  login:{kind:'intent',context:'identity',intent:'',name:{en:'Sign in',ja:'ログイン'}},
  patient:{kind:'principal',context:'identity',intent:'login'},
  audit:{kind:'event',context:'care',intent:'login'},
  shared:{kind:'entity',context:'care',intent:''},
}};
test('context tree retains ownership, shared elements and each visible node exactly once',()=>{
  const before=structuredClone(model);
  const result=contextTree(model,Object.entries(model.nodes));
  assert.deepEqual(result.map(c=>[c.id,c.intents.map(i=>[i.id,i.nodes.map(([id])=>id)])]),[
    ['identity',[['login',['login','patient']]]],['care',[['login',['audit']],['',['shared']]]],
  ]);
  assert.deepEqual(result[1].intents[0].name,model.nodes.login.name);
  assert.deepEqual(model,before);
});
test('filtered trees retain context and intent labels without adding hidden nodes',()=>{
  const result=contextTree(model,[['audit',model.nodes.audit]]);
  assert.equal(result.length,1);
  assert.deepEqual(result[0].name,model.contexts.care);
  assert.deepEqual(result[0].intents[0].name,model.nodes.login.name);
  assert.equal(result[0].intents[0].nodes.length,1);
  assert.deepEqual(contextTree(model,[]),[]);
});
test('arbitrary stable IDs cannot become prototype properties or collide with group keys',()=>{
  const nodes=[['constructor',{kind:'entity',context:'__proto__',intent:'a/b'}],['x',{kind:'entity',context:'__proto__/a',intent:'b'}]];
  const result=contextTree({contexts:{},nodes:{}},nodes);
  assert.equal(result.length,2);
  assert.notEqual(result[0].intents[0].key,result[1].intents[0].key);
});
