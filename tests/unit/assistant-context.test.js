import test from 'node:test';
import assert from 'node:assert/strict';
import {inferScope,scopeMismatch} from '../../static/assistant-context.js';
const model={contexts:{identity:{en:'Identity'},booking:{en:'Booking'}},nodes:{login:{kind:'intent',context:'identity',intent:''},authenticate:{kind:'command',context:'identity',intent:'login'},booking:{kind:'intent',context:'booking',intent:''},shared:{kind:'service',context:'identity',intent:''}},scenarios:{signin:{intent:'login'}}};
const state=changes=>({model,view:'graph',scenario:'',intent:'',selected:null,context:'all',file:'workspace.k',...changes});
test('new discussions follow the open scenario or use case instead of a stale source filename',()=>{
 assert.deepEqual(inferScope(state({view:'swimlane',scenario:'signin'})),{kind:'intent',id:'login'});
 assert.deepEqual(inferScope(state({intent:'login',file:'unrelated.k'})),{kind:'intent',id:'login'});
 assert.deepEqual(inferScope(state({file:'workspace.k'})),{kind:'project',id:''});
});
test('selected concepts infer their use case or precise element before the broader context',()=>{
 assert.deepEqual(inferScope(state({selected:'authenticate',context:'identity'})),{kind:'intent',id:'login'});
 assert.deepEqual(inferScope(state({selected:'login'})),{kind:'intent',id:'login'});
 assert.deepEqual(inferScope(state({selected:'shared'})),{kind:'node',id:'shared'});
 assert.deepEqual(inferScope(state({context:'identity'})),{kind:'context',id:'identity'});
});
test('stale selections are ignored and scope inference never mutates the view',()=>{
 const input=state({intent:'missing',selected:'missing',context:'missing',scenario:'missing'}),before=structuredClone(input);
 assert.deepEqual(inferScope(input),{kind:'project',id:''});assert.deepEqual(input,before);
});
test('an existing conversation reports view mismatch without changing its captured scope',()=>{
 const scope={kind:'intent',id:'login'};
 assert.equal(scopeMismatch(scope,state({selected:'authenticate'})),false);
 assert.equal(scopeMismatch(scope,state({intent:'booking'})),true);
 assert.deepEqual(scope,{kind:'intent',id:'login'});
 assert.equal(scopeMismatch({kind:'context',id:'identity'},state({selected:'authenticate'})),false);
 assert.equal(scopeMismatch({kind:'project',id:''},state({intent:'login'})),false);
});
