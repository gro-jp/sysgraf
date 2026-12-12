import test from 'node:test';
import assert from 'node:assert/strict';
import {changeSketch} from '../../static/sketch-edit.js';
const original={title:{en:'Tasks',ja:'タスク'},elements:[{id:'a',kind:'field',label:{en:'Name',ja:'名前'},value:{en:'Ada',ja:'エイダ'}},{id:'b',kind:'action',label:{en:'Save',ja:'保存'}}]};
test('sketch structure edits preserve input, stable IDs and bilingual content',()=>{
 const saved=structuredClone(original);
 const added=changeSketch(original,'add','c');
 assert.deepEqual(added.elements[2],{id:'c',kind:'text',label:{en:'',ja:''},value:{en:'',ja:''}});
 const moved=changeSketch(added,'up','c');assert.deepEqual(moved.elements.map(x=>x.id),['a','c','b']);
 assert.deepEqual(changeSketch(moved,'down','c'),added);
 assert.deepEqual(changeSketch(added,'remove','c'),original);
 assert.deepEqual(original,saved);
});
test('invalid operations, duplicate IDs and the 32-element limit fail without mutation',()=>{
 for(const [action,id] of [['add','a'],['remove','missing'],['up','a'],['down','b'],['bad','a'],['add','']])assert.throws(()=>changeSketch(original,action,id));
 const full={...original,elements:Array.from({length:32},(_,i)=>({...original.elements[0],id:`e${i}`}))};
 assert.throws(()=>changeSketch(full,'add','extra'));
 assert.equal(changeSketch({title:{en:'Empty'},elements:[original.elements[0]]},'remove','a').elements.length,0);
});
