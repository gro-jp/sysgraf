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

test('proposal acceptance clears only matching submitted or accepted drafts from its base revision',async()=>{
 const {clearProposalDrafts}=await import('../../static/changes.js');
 const drafts={
  'same.k':{source:'submitted',revision:'base'},
  'reviewed.k':{source:'accepted',revision:'base'},
  'newer.k':{source:'newer',revision:'base'},
  'revision.k':{source:'submitted',revision:'new-base'},
  'deleted.k':{source:'old',deleted:true,revision:'base'},
 };
 clearProposalDrafts(drafts,{revision:'base',drafts:{'same.k':'submitted','newer.k':'old','revision.k':'submitted','deleted.k':null},changes:{'reviewed.k':'accepted','deleted.k':null}});
 assert.deepEqual(Object.keys(drafts),['newer.k','revision.k']);
});

test('proposal source review supports old single-file records and explicit multi-file deletions',async()=>{
 const {proposalChanges}=await import('../../static/changes.js');
 const old={file:'story.k',source:'model: Project {}',changes:{}};
 assert.deepEqual(proposalChanges(old),{'story.k':'model: Project {}'});
 assert.deepEqual(proposalChanges({...old,changes:undefined}),{'story.k':'model: Project {}'});
 const modern={...old,changes:{'one.k':'one','old.k':null}};
 assert.deepEqual(proposalChanges(modern),{'one.k':'one','old.k':null});
 assert.deepEqual(old.changes,{});
});
