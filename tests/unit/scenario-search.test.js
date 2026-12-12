import test from 'node:test';
import assert from 'node:assert/strict';
import {matchingScenarios} from '../../static/scenarios.js';
const model={contexts:{identity:{en:'Identity',ja:'認証'}},nodes:{signin:{name:{en:'Sign in',ja:'ログイン'},context:'identity'}},scenarios:{first:{name:{en:'Access',ja:'入室'},description:{en:'Passkey recovery',ja:'復旧'},intent:'signin'},second:{name:{en:'Exit',ja:'退室'},description:{en:'Leave',ja:'終了'},intent:'signin'}}};
const ids=q=>matchingScenarios(model,q).map(([id])=>id);
test('scenario search matches IDs and every authored translation, independent of display locale',()=>{
 for(const query of ['FIRST','入室','passkey','復旧'])assert.deepEqual(ids(query),['first']);
 for(const query of ['signin','Sign in','ログイン','identity','Identity','認証'])assert.deepEqual(ids(query),['first','second']);
});
test('scenario search normalizes full-width input and whitespace without treating it as a pattern',()=>{
 assert.deepEqual(ids('  ＰＡＳＳＫＥＹ  '),['first']);assert.deepEqual(ids('.*'),[]);assert.deepEqual(ids('<script>'),[]);
});
test('empty query preserves authored order and never mutates the model',()=>{
 const before=structuredClone(model);assert.deepEqual(ids(''),['first','second']);assert.deepEqual(ids('  '),['first','second']);ids('missing');assert.deepEqual(model,before);
});
test('scenario search handles empty models and missing optional descriptions safely',()=>{
 assert.deepEqual(matchingScenarios({},'anything'),[]);assert.deepEqual(matchingScenarios({scenarios:{only:{name:{en:'Only'},intent:'missing'}}},'only').map(([id])=>id),['only']);
});
test('scenario search finds exact fixture text among a thousand flows without dropping IDs',()=>{
 const large={...model,scenarios:Object.fromEntries(Array.from({length:1000},(_,i)=>['flow_'+i,{name:{en:`Flow ${i}`,ja:`フロー ${i}`},intent:'signin'}]))};
 assert.equal(matchingScenarios(large,'').length,1000);assert.deepEqual(matchingScenarios(large,'フロー 999').map(([id])=>id),['flow_999']);
});
