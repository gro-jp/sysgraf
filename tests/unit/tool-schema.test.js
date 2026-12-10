import test from 'node:test';
import assert from 'node:assert/strict';
import {validArguments} from '../../static/tool-schema.js';
const schema={type:'object',properties:{revision:{type:'string'},changes:{type:'object',additionalProperties:{type:['string','null']}}},required:['revision','changes'],additionalProperties:false};
test('source maps accept strings and explicit deletions; reject malformed arguments',()=>{
  assert.equal(validArguments(schema,{revision:'base',changes:{'a.k':'source','b.k':null}}),true);
  for(const args of [null,[],{revision:'base'}, {revision:'base',changes:[]},{revision:'base',changes:null},{revision:'base',changes:{'a.k':42}},{revision:'base',changes:{'a.k':{}}},{revision:'base',changes:{},typo:true}])assert.equal(validArguments(schema,args),false);
});
test('required fields must be own properties; finite numbers and enums are enforced',()=>{
  assert.equal(validArguments(schema,Object.create({revision:'base',changes:{}})),false);
  const number={type:'number'};
  assert.equal(validArguments(number,1),true);
  for(const value of [NaN,Infinity,'1'])assert.equal(validArguments(number,value),false);
  assert.equal(validArguments({type:'string',enum:['en','ja']},'xx'),false);
  assert.equal(validArguments({type:'unsupported'},'value'),false);
});
