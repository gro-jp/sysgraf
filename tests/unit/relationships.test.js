import {test} from 'node:test';
import assert from 'node:assert/strict';
import {relationshipIndex} from '../../static/projections.js';

test('relationship lookup preserves inbound, outbound, parallel and self links in source order',()=>{
  const a={from:'actor',to:'command',label:{en:'Sends',ja:'送信'}};
  const b={from:'command',to:'event',label:{en:'Records'}};
  const c={from:'command',to:'command',label:{en:'Retries'}};
  const d={from:'actor',to:'command',label:{en:'Also sends'}};
  const links={a,b,c,d};const before=JSON.stringify(links);
  const index=relationshipIndex(links);
  assert.deepEqual(index.get('actor'),[a,d]);
  assert.deepEqual(index.get('command'),[a,b,c,d]);
  assert.deepEqual(index.get('event'),[b]);
  assert.equal(index.get('isolated'),undefined);
  assert.equal(JSON.stringify(links),before);
  assert.equal(relationshipIndex({}).size,0);
});

test('relationship lookup treats prototype-like node IDs as ordinary keys',()=>{
  const edge={from:'__proto__',to:'constructor',label:{en:'<img onerror=alert(1)>'}};
  const index=relationshipIndex({edge});
  assert.deepEqual(index.get('__proto__'),[edge]);
  assert.deepEqual(index.get('constructor'),[edge]);
  assert.equal(index.get('toString'),undefined);
});

test('large relationship lookup reads each endpoint once rather than scanning all links for each node',()=>{
  let reads=0;
  const links=Object.fromEntries(Array.from({length:6000},(_,i)=>[String(i),{
    get from(){reads++;return `node_${i}`;},
    get to(){reads++;return `node_${i+1}`;},
  }]));
  const index=relationshipIndex(links);
  for(let i=0;i<=6000;i++)assert.equal(index.get(`node_${i}`).length,i===0||i===6000?1:2);
  assert.equal(reads,12000);
});
