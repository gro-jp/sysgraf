import {test,expect} from '@playwright/test';
import {readFile} from 'node:fs/promises';
import AxeBuilder from '@axe-core/playwright';
const text=(en,ja)=>({en,ja});
test('screen sketches show scenario states, safe bilingual previews and complete accessible details',async({page,request})=>{
  const seed=await (await request.get('/api/workspace')).json();
  const {id}=await (await request.post('/api/projects',{data:{name:'Screen sketches'}})).json();
  const base=`/api/projects/${id}`;
  const empty=await (await request.get(base+'/workspace')).json();
  const sketch={title:text('Sign in','ログイン'),elements:[
    {id:'name',kind:'field',label:text('User name','ユーザー名'),value:text('Ada','エイダ')},
    {id:'help',kind:'text',label:text('<script>literal</script>','説明')},
    {id:'submit',kind:'action',label:text('Continue','続ける')},
    {id:'note',kind:'text',label:text('All fields are required','すべての項目が必須です')}
  ]};
  const after={title:text('Welcome','ようこそ'),elements:[{id:'welcome',kind:'text',label:text('Signed in as Ada','エイダとしてログイン済み')}]};
  const scenario={name:text('Screen states','画面の状態'),description:text('Before and after','前と後'),intent:'sign_in',steps:{before:{node:'portal',order:1},after:{node:'portal',order:2,sketch:after}},transitions:{next:{from:'before',to:'after',label:text('Then','次へ')}}};
  const changes=Object.fromEntries(Object.entries(seed.files).filter(([f])=>f!=='schema.k'));
  changes['sketch.k']='model: Project '+JSON.stringify({nodes:{portal:{sketch}},scenarios:{screens:scenario}});
  const response=await request.post(base+'/changes/save',{data:{revision:empty.revision,changes}});
  expect(response.ok(),await response.text()).toBe(true);
  const saved=await response.json();
  await page.goto(`/projects/${id}`);await page.waitForFunction(()=>window.sysgraf);
  await page.evaluate(()=>window.sysgraf.call('browser_scenario',{value:'screens'}));
  const before=page.locator('[data-occurrence="before"]');
  await expect(before.locator('.ui-sketch')).toContainText('User name');
  await expect(before).toContainText('<script>literal</script>');
  await expect(before.locator('script,input,button,a')).toHaveCount(0);
  await expect(before).toContainText('1 more element');
  await expect(page.locator('[data-occurrence="after"] .ui-sketch')).toContainText('Signed in as Ada');
  await before.click();
  await expect(page.locator('#detail-content')).toContainText('All fields are required');
  await expect(page.locator('#detail-content')).toContainText('Signed in as Ada');
  for(const locale of ['en','ja','en-ja','ja-en']){
    await page.locator('#locale').selectOption(locale);
    const langs=locale.split('-');
    expect(await before.locator('.sketch-column').evaluateAll(nodes=>nodes.map(n=>n.lang))).toEqual(langs);
  }
  await page.setViewportSize({width:390,height:844});
  await expect(before).toBeVisible();
  expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1)).toBe(true);
  expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
  await page.reload();
  await expect(before.locator('.ui-sketch')).toContainText('ユーザー名');
  expect((await (await request.get(base+'/workspace')).json()).revision).toBe(saved.revision);
  await page.evaluate(()=>navigator.serviceWorker.ready);await page.waitForFunction(()=>navigator.serviceWorker.controller);
  await page.context().setOffline(true);await page.reload();
  await expect(before.locator('.ui-sketch')).toContainText('ユーザー名');
  await page.context().setOffline(false);
});


test('public task example renders authored sketches without rewriting existing projects',async({page,request})=>{
  const {id}=await (await request.post('/api/projects',{data:{name:'Task sketch example'}})).json();
  const base=`/api/projects/${id}`;
  const empty=await (await request.get(base+'/workspace')).json();
  const source=await readFile('docs/examples/task-scenario.k','utf8');
  const saved=await request.post(base+'/changes/save',{data:{revision:empty.revision,changes:{'workspace.k':source}}});
  expect(saved.ok(),await saved.text()).toBe(true);
  await page.goto(`/projects/${id}`);await page.waitForFunction(()=>window.sysgraf);
  await page.evaluate(()=>window.sysgraf.call('browser_scenario',{value:'task_lifecycle'}));
  await expect(page.locator('[data-occurrence="before"] .ui-sketch')).toContainText('New task');
  await expect(page.locator('[data-occurrence="after_add"] .ui-sketch')).toContainText('To do');
  await expect(page.locator('[data-occurrence="after_finish"] .ui-sketch')).toContainText('Done');
  const geometry=await page.evaluate(()=>{
    const screen=document.querySelector('[data-occurrence="before"]').getBoundingClientRect();
    const command=document.querySelector('[data-occurrence="submit"]').getBoundingClientRect();
    const path=document.querySelector('#swimlanes .link-path');
    const start=path.getPointAtLength(0).matrixTransform(path.getScreenCTM());
    const end=path.getPointAtLength(path.getTotalLength()).matrixTransform(path.getScreenCTM());
    return {screen:screen.height,command:command.height,from:start.y-screen.bottom,to:end.y-command.top};
  });
  expect(geometry.command).toBe(132);expect(geometry.screen).toBeGreaterThan(geometry.command);
  expect(Math.abs(geometry.from)).toBeLessThan(1);expect(Math.abs(geometry.to)).toBeLessThan(1);
  await page.locator('#swimlane-tab').click();
  await page.screenshot({path:'/tmp/sysgraf-sketch-desktop.png'});
  await page.setViewportSize({width:390,height:844});
  await page.locator('#locale').selectOption('ja-en');
  await page.screenshot({path:'/tmp/sysgraf-sketch-touch.png'});
});

test('inspector edits sketch text and empty example values without changing other occurrences',async({page,request})=>{
  const {id}=await (await request.post('/api/projects',{data:{name:'Edit screen sketches'}})).json();
  const base=`/api/projects/${id}`;
  const empty=await (await request.get(base+'/workspace')).json();
  const source=await readFile('docs/examples/task-scenario.k','utf8');
  const saved=await request.post(base+'/changes/save',{data:{revision:empty.revision,changes:{'workspace.k':source}}});
  expect(saved.ok(),await saved.text()).toBe(true);
  const initial=await saved.json();
  await page.goto(`/projects/${id}`);await page.waitForFunction(()=>window.sysgraf);
  await page.evaluate(()=>window.sysgraf.call('browser_scenario',{value:'task_lifecycle'}));
  await page.setViewportSize({width:390,height:844});
  const form=await page.evaluate(()=>window.sysgraf.call('browser_card_edit_open',{value:'board'}));
  const field=form.fields.find(f=>f.path.join('/')==='nodes/board/sketch/elements/0/value/ja');
  expect(field).toBeTruthy();
  await page.evaluate(args=>window.sysgraf.call('browser_card_edit_set',args),{id:field.id,value:'設計を確認'});
  await page.locator('#locale').selectOption('ja-en');
  await expect(page.locator('#model-edit-dialog').getByLabel('表示例 · 日本語',{exact:true}).first()).toHaveValue('設計を確認');
  expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
  await page.evaluate(()=>window.sysgraf.call('browser_card_edit_validate'));
  await page.locator(`#${field.id}`).scrollIntoViewIfNeeded();
  await page.locator('#model-edit-dialog').screenshot({path:'/tmp/sysgraf-sketch-editor-touch.png'});
  expect((await (await request.get(base+'/workspace')).json()).revision).toBe(initial.revision);
  await page.evaluate(()=>window.sysgraf.call('browser_card_edit_save'));
  await expect(page.locator('[data-occurrence="before"] .ui-sketch')).toContainText('設計を確認');
  const step=await page.evaluate(()=>window.sysgraf.call('browser_step_edit_open',{id:'task_lifecycle',value:'after_finish'}));
  const title=step.fields.find(f=>f.path.slice(-3).join('/')==='sketch/title/en');
  const value=step.fields.find(f=>f.path.slice(-4).join('/')==='elements/0/value/en');
  expect(title).toBeTruthy();expect(value).toBeTruthy();
  await page.evaluate(args=>window.sysgraf.call('browser_card_edit_set',args),{id:title.id,value:'Completed tasks'});
  await page.evaluate(args=>window.sysgraf.call('browser_card_edit_set',args),{id:value.id,value:'Reviewed safely <script>literal</script>'});
  await page.evaluate(()=>window.sysgraf.call('browser_card_edit_validate'));
  await page.evaluate(()=>window.sysgraf.call('browser_card_edit_save'));
  await page.reload();
  await expect(page.locator('[data-occurrence="after_finish"] .ui-sketch')).toContainText('Completed tasks');
  const result=await (await request.get(base+'/workspace')).json();
  expect(result.model.scenarios.task_lifecycle.steps.after_add).toEqual(initial.model.scenarios.task_lifecycle.steps.after_add);
  expect(result.model.links).toEqual(initial.model.links);
  expect(result.model.nodes.board.sketch.elements[1]).toEqual(initial.model.nodes.board.sketch.elements[1]);
  // The action has no authored value map: editing its default must insert one safely.
  await page.waitForFunction(()=>window.sysgraf);
  const action=await page.evaluate(()=>window.sysgraf.call('browser_card_edit_open',{value:'board'}));
  const missing=action.fields.find(f=>f.path.join('/')==='nodes/board/sketch/elements/1/value/en');
  await page.evaluate(args=>window.sysgraf.call('browser_card_edit_set',args),{id:missing.id,value:'Creates a task'});
  await page.evaluate(()=>window.sysgraf.call('browser_card_edit_validate'));
  await page.evaluate(()=>window.sysgraf.call('browser_card_edit_save'));
  const final=await (await request.get(base+'/workspace')).json();
  expect(final.model.nodes.board.sketch.elements[1].value.en).toBe('Creates a task');
});
