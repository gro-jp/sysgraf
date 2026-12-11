import {test} from 'node:test';
import assert from 'node:assert/strict';
import {workspaceHeading} from '../../static/projections.js';
const model={contexts:{identity:{en:'Identity',ja:'認証'}},nodes:{login:{kind:'intent',name:{en:'Sign in',ja:'ログイン'},description:{en:'Access your account',ja:'アカウントにアクセス'}},command:{kind:'command',name:{en:'Authenticate'}}},scenarios:{retry:{intent:'login',name:{en:'Retry sign-in',ja:'ログインを再試行'},description:{en:'Retry after failure',ja:'失敗後に再試行'}}}};
test('workspace heading identifies focused intent in every concept view',()=>{
 for(const view of ['graph','list','tree','cards'])assert.deepEqual(workspaceHeading(model,{context:'all',intent:'login',scenario:'retry',view}),{title:model.nodes.login.name,description:model.nodes.login.description});
});
test('swimlane heading identifies the authored scenario and its description',()=>{
 assert.deepEqual(workspaceHeading(model,{context:'all',intent:'login',scenario:'retry',view:'swimlane'}),{title:model.scenarios.retry.name,description:model.scenarios.retry.description});
 assert.deepEqual(workspaceHeading(model,{context:'all',intent:'login',scenario:'',view:'swimlane'}),{title:model.nodes.login.name,description:model.nodes.login.description});
});
test('cleared or stale focus returns the current context instead of a stale flow',()=>{
 for(const intent of ['', 'missing', 'command'])assert.deepEqual(workspaceHeading(model,{context:'identity',intent,scenario:'retry',view:'graph'}),{title:model.contexts.identity,description:null});
 assert.deepEqual(workspaceHeading(model,{context:'all',intent:'',scenario:'',view:'graph'}),{title:null,description:null});
 assert.deepEqual(workspaceHeading(model,{context:'missing',intent:'',view:'list'}),{title:null,description:null});
});
test('unrelated or deleted scenarios never replace the focused intent heading',()=>{
 for(const scenario of ['missing','other'])assert.deepEqual(workspaceHeading({...model,scenarios:{...model.scenarios,other:{intent:'elsewhere',name:{en:'Other'}}}},{context:'all',intent:'login',scenario,view:'swimlane'}),{title:model.nodes.login.name,description:model.nodes.login.description});
});
