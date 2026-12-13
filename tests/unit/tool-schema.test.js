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
test('direct edit arrays validate nested paths, required values and item limits',()=>{
  const edit={type:'array',minItems:1,maxItems:100,items:{type:'object',properties:{path:{type:'array',minItems:1,items:{type:'string'}},value:{}},required:['path','value'],additionalProperties:false}};
  assert.equal(validArguments(edit,[{path:['name','ja'],value:'日本語'}]),true);
  assert.equal(validArguments(edit,[{path:['nodes','n'],value:{nested:[true,null,42]}}]),true);
  for(const value of [[],{},[{path:[],value:1}],[{path:[1],value:1}],[{path:['name']}],[{path:['name'],value:1,typo:true}],Array.from({length:101},()=>({path:['name'],value:1}))])assert.equal(validArguments(edit,value),false);
});
test('scenario orders accept bounded whole numbers and reject fractional or nonnumeric values',()=>{
  const order={type:'integer',minimum:1,maximum:100000};
  for(const value of [1,1.0,100000])assert.equal(validArguments(order,value),true);
  for(const value of [0,-1,1.5,100001,NaN,Infinity,'1',null])assert.equal(validArguments(order,value),false);
});
test('exclusive set or removal edits validate consistently with the server catalog',()=>{
 const path={type:'array',minItems:1,items:{type:'string'}};
 const edit={oneOf:[
  {type:'object',properties:{path,value:{}},required:['path','value'],additionalProperties:false},
  {type:'object',properties:{path,remove:{type:'boolean',enum:[true]}},required:['path','remove'],additionalProperties:false}
 ]};
 for(const value of [{path:['nodes','screen','sketch'],remove:true},{path:['name'],value:null},{path:['name'],value:'Name'}])assert.equal(validArguments(edit,value),true);
 for(const value of [{path:['name']},{path:['name'],remove:false},{path:['name'],remove:'true'},{path:['name'],remove:true,value:null},{path:[],remove:true}])assert.equal(validArguments(edit,value),false);
 assert.equal(validArguments({oneOf:[{type:'string'},{type:'string'}]},'both'),false);
});
