import {test,expect} from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';

test('preferences and session override route separately, while a discussion retains visible focus',async({page,request})=>{
  test.setTimeout(90000);
  await page.goto('/workspace');
  await page.waitForFunction(()=>Boolean(window.sysgraf));
  await page.locator('#open-preferences').click();
  await expect(page.locator('#preferred-engine')).toHaveValue('codex');
  await page.locator('#preferred-engine').selectOption('agy');
  await page.locator('#save-preferences').click();
  await expect(page.locator('#preferences-status')).toContainText('Saved');
  try {
    await page.locator('#close-preferences').click();
    const workspace=await (await request.get('/api/workspace')).json();
    const intent=Object.entries(workspace.model.nodes).find(([,node])=>node.kind==='intent'&&node.context==='identity')[0];
    await page.evaluate(value=>window.sysgraf.call('browser_intent',{value}),intent);
    await page.locator('#open-chat').click();
    await expect(page.locator('#assistant-engine')).toHaveValue('agy');
    await expect(page.locator('#refine-scope-kind')).toHaveValue('intent');
    await expect(page.locator('#refine-scope-target')).toHaveValue(intent);
    await expect(page.locator('#chat-panel')).toHaveAttribute('data-scope-mode','context');
    await page.locator('#assistant-engine').selectOption('claude');
    await page.locator('#chat-input').fill('Explain this flow without changing it');
    await page.locator('#send-chat').click();
    await expect(page.locator('#chat-messages')).toContainText('Response from claude',{timeout:25000});
    const conversation=await page.locator('#refinement-conversation').inputValue();
    const record=await (await request.get(`/api/refinements/${conversation}`)).json();
    expect(record.turns.at(-1).engine).toBe('claude');
    expect((await (await request.get('/api/preferences')).json()).engine).toBe('agy');
    await page.reload();
    await page.waitForFunction(()=>Boolean(window.sysgraf));
    await page.locator('#open-chat').click();
    await expect(page.locator('#assistant-engine')).toHaveValue('claude');
    await page.locator('#story-mode').click();
    await expect(page.locator('#assistant-engine')).toHaveValue('agy');
    await page.locator('#refine-mode').click();
    await expect(page.locator('#assistant-engine')).toHaveValue('claude');
    await page.evaluate(()=>window.sysgraf.call('browser_context',{value:'scheduling'}));
    await expect(page.locator('#scope-mismatch')).toBeVisible();
    await expect(page.locator('#refine-scope-target')).toHaveValue(intent);
    await page.locator('#new-context-discussion').click();
    await expect(page.locator('#refinement-conversation')).toHaveValue('');
    await expect(page.locator('#refine-scope-kind')).toHaveValue('context');
    await expect(page.locator('#refine-scope-target')).toHaveValue('scheduling');
    await expect(page.locator('#assistant-engine')).toHaveValue('agy');
    await page.locator('#refine-scope-kind').selectOption('project');
    await expect(page.locator('#chat-panel')).toHaveAttribute('data-scope-mode','project');
    await expect(page.locator('#chat-context')).toContainText('Whole project');
    for(const locale of ['en','ja','en-ja','ja-en']) {
      await page.evaluate(value=>window.sysgraf.call('browser_locale',{value}),locale);
      await expect(page.locator('#assistant-engine')).toHaveValue('agy');
    }
    await page.setViewportSize({width:390,height:844});
    expect((await page.locator('#assistant-engine').boundingBox()).height).toBeGreaterThanOrEqual(44);
    expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
  } finally {
    const preferences=await (await request.get('/api/preferences')).json();
    await request.post('/api/preferences',{data:{engine:'codex',revision:preferences.revision}});
  }
});

test('the user-story interview sends the session engine and restores it on reload',async({page,request})=>{
  const project=await (await request.post('/api/projects',{data:{name:'Engine interview fixture'}})).json();
  await page.goto(`/projects/${project.id}`);await page.waitForFunction(()=>Boolean(window.sysgraf));
  await page.locator('#new-story').click();
  await expect(page.locator('#assistant-engine')).toHaveValue('codex');
  await page.locator('#assistant-engine').selectOption('claude');
  const submitted=page.waitForRequest(req=>req.url().endsWith('/interviews')&&req.method()==='POST');
  await page.locator('#chat-input').fill('A patient books an appointment');
  await page.locator('#send-chat').click();
  expect((await submitted).postDataJSON().engine).toBe('claude');
  await expect(page.locator('#interview-options')).toBeVisible({timeout:25000});
  const records=await (await request.get(`/api/projects/${project.id}/interviews`)).json();
  expect(records.interviews[0].engine).toBe('claude');
  await page.reload();await page.waitForFunction(()=>Boolean(window.sysgraf));
  await expect(page.locator('#assistant-engine')).toHaveValue('claude');
  await expect(page.locator('#interview-options')).toBeVisible();
});

test('opening the assistant keeps its heading and close control visible on touch screens',async({page})=>{
  await page.setViewportSize({width:390,height:844});
  await page.goto('/workspace');await page.waitForFunction(()=>Boolean(window.sysgraf));
  await page.locator('#open-chat').click();
  await expect(page.getByRole('heading',{name:'Architecture assistant',exact:true})).toBeInViewport();
  await expect(page.locator('#close-chat')).toBeInViewport();
  await expect(page.locator('#assistant-engine')).toBeInViewport();
  await expect(page.locator('#chat-input')).toBeInViewport();
  await expect(page.locator('#send-chat')).toBeInViewport();
  await page.setViewportSize({width:844,height:390});
  await expect(page.locator('#chat-panel')).toHaveCSS('overflow-y','auto');
  await page.locator('#send-chat').scrollIntoViewIfNeeded();
  await expect(page.locator('#send-chat')).toBeInViewport();
});

test('a fresh discussion follows updated preferences but an explicit session choice stays pinned',async({page,request})=>{
  async function preference(engine){const current=await(await request.get('/api/preferences')).json();expect((await request.post('/api/preferences',{data:{engine,revision:current.revision}})).ok()).toBe(true);}
  await preference('codex');
  try{
    await page.goto('/workspace');await page.waitForFunction(()=>Boolean(window.sysgraf));
    await page.locator('#open-chat').click();await expect(page.locator('#assistant-engine')).toHaveValue('codex');
    await page.locator('#close-chat').click();await preference('agy');
    await page.locator('#open-chat').click();await expect(page.locator('#assistant-engine')).toHaveValue('agy');
    await page.locator('#assistant-engine').selectOption('claude');
    await page.locator('#close-chat').click();await preference('codex');
    await page.locator('#open-chat').click();await expect(page.locator('#assistant-engine')).toHaveValue('claude');
  }finally{await preference('codex');}
});

test('a pinned discussion explains when its engine differs from a changed default',async({page,request})=>{
  async function preference(engine){const current=await(await request.get('/api/preferences')).json();expect((await request.post('/api/preferences',{data:{engine,revision:current.revision}})).ok()).toBe(true);}
  await preference('codex');
  try{
    await page.goto('/workspace');await page.waitForFunction(()=>Boolean(window.sysgraf));
    await page.locator('#open-chat').click();await expect(page.locator('#assistant-engine')).toHaveValue('codex');
    await page.locator('#chat-input').fill('Explain without changing the model');await page.locator('#send-chat').click();
    await expect(page.locator('#chat-messages')).toContainText('Answered without changes',{timeout:25000});
    await page.locator('#close-chat').click();await preference('agy');await page.locator('#open-chat').click();
    await expect(page.locator('#assistant-engine')).toHaveValue('codex');
    await expect(page.locator('#assistant-engine-note')).toContainText('your default remains AGY CLI');
  }finally{await preference('codex');}
});

test('a background interview cannot overwrite the visible refinement engine',async({page,request})=>{
  const project=await(await request.post('/api/projects',{data:{name:'Background engine fixture'}})).json();
  let release;const gate=new Promise(resolve=>{release=resolve;});let intercepted;const polling=new Promise(resolve=>{intercepted=resolve;});
  await page.route('**/interviews/*',async route=>{
    if(route.request().method()!=='GET')return route.continue();
    const response=await route.fetch();intercepted();await gate;await route.fulfill({response});
  });
  await page.goto(`/projects/${project.id}`);await page.waitForFunction(()=>Boolean(window.sysgraf));
  await page.locator('#new-story').click();await page.locator('#assistant-engine').selectOption('claude');
  await page.locator('#chat-input').fill('A patient books an appointment');await page.locator('#send-chat').click();
  await polling;
  await page.locator('#refine-mode').click();await page.locator('#assistant-engine').selectOption('agy');
  release();
  await expect.poll(async()=>{const data=await(await request.get(`/api/projects/${project.id}/interviews`)).json();return data.interviews[0].status;}).toBe('question');
  await page.waitForTimeout(1600);
  await expect(page.locator('#assistant-engine')).toHaveValue('agy');
  await page.locator('#story-mode').click();await expect(page.locator('#assistant-engine')).toHaveValue('claude');
});

test('selecting another concept immediately updates the discussion mismatch cue',async({page})=>{
  await page.goto('/workspace');await page.waitForFunction(()=>Boolean(window.sysgraf));
  await page.evaluate(()=>window.sysgraf.call('browser_scope',{value:'intent',id:'sign_in'}));
  await page.evaluate(()=>window.sysgraf.call('browser_select',{value:'patient'}));
  await expect(page.locator('#scope-mismatch')).toBeHidden();
  await page.evaluate(()=>window.sysgraf.call('browser_select',{value:'book'}));
  await expect(page.locator('#scope-mismatch')).toBeVisible();
});
