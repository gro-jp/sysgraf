import test from 'node:test';
import assert from 'node:assert/strict';
import {createSnapshotCache} from '../../static/snapshot-cache.js';
const snapshot=revision=>({revision,files:{'workspace.k':'model: Project {}'},model:{nodes:{}}});
test('migration removes legacy data only after a successful commit',async()=>{
 let legacy=snapshot('old'),stored=null;
 const cache=createSnapshotCache({read:async()=>stored,write:async value=>{stored=value;},legacy:()=>legacy,removeLegacy:()=>{assert.deepEqual(stored,legacy);legacy=null;}});
 assert.deepEqual(await cache.load(),snapshot('old'));assert.equal(legacy,null);assert.deepEqual(await cache.load(),snapshot('old'));
});
test('failed storage preserves legacy and reports failure without claiming persistence',async()=>{
 let legacy=snapshot('old');const cache=createSnapshotCache({read:async()=>{throw Error('denied');},write:async()=>{throw Error('quota');},legacy:()=>legacy,removeLegacy:()=>{legacy=null;}});
 assert.deepEqual(await cache.load(),snapshot('old'));assert.equal(await cache.save(snapshot('new')),false);assert.deepEqual(legacy,snapshot('old'));
});
test('queued writes capture their own value and preserve update order after failures',async()=>{
 let release;const pending=new Promise(resolve=>release=resolve),seen=[];let calls=0;
 const cache=createSnapshotCache({read:async()=>null,write:async value=>{calls++;if(calls===1){await pending;throw Error('first write failed');}seen.push(value);},legacy:()=>null,removeLegacy:()=>{}});
 const first=cache.save(snapshot('one')),value=snapshot('two'),second=cache.save(value);value.revision='changed';release();
 assert.equal(await first,false);assert.equal(await second,true);assert.deepEqual(seen,[snapshot('two')]);
});
test('indexed storage takes priority over legacy and an empty cache stays empty',async()=>{
 const cache=createSnapshotCache({read:async()=>snapshot('current'),write:async()=>{},legacy:()=>snapshot('stale'),removeLegacy:()=>{}});
 assert.deepEqual(await cache.load(),snapshot('current'));
 const empty=createSnapshotCache({read:async()=>null,write:async()=>{},legacy:()=>null,removeLegacy:()=>{}});assert.equal(await empty.load(),null);
});
