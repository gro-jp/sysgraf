import test from 'node:test';
import assert from 'node:assert/strict';
import {draftChanges,clearSavedDrafts} from '../../static/changes.js';
test('batch preserves source text and explicit deletion, rejects empty and stale drafts',()=>{
 const drafts={'one.k':{source:'# comment',revision:'r'},'two.k':{source:'old',revision:'r',deleted:true}};
 assert.deepEqual(draftChanges(drafts,'r'),{revision:'r',changes:{'one.k':'# comment','two.k':null}});
 assert.throws(()=>draftChanges({},'r'),/empty_changes/);
 assert.throws(()=>draftChanges(drafts,'new'),/conflict/);
 assert.throws(()=>draftChanges({'schema.k':{source:'oops',revision:'r'}},'r'),/filename/);
});
test('save completion never drops newer draft edits or an added draft',()=>{
 const sent={'one.k':{source:'one',revision:'r'},'two.k':{source:'two',revision:'r'}};
 const current={...sent,'one.k':{source:'newer',revision:'r'},'three.k':{source:'three',revision:'r'}};
 clearSavedDrafts(current,sent);
 assert.deepEqual(Object.keys(current),['one.k','three.k']);
 assert.equal(current['one.k'].source,'newer');
});
