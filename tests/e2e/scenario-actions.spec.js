import {test,expect} from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import {readFile} from 'node:fs/promises';

async function project(request){
  const {id}=await (await request.post('/api/projects',{data:{name:'Scenario workshop'}})).json();
  const base=`/api/projects/${id}`;
  const before=await (await request.get(base+'/workspace')).json();
  const source=await readFile(new URL('../../docs/examples/task-scenario.k',import.meta.url),'utf8');
  const result=await request.post(base+'/save',{data:{file:'workspace.k',source,revision:before.revision}});
  expect(result.ok(),await result.text()).toBe(true);
  return {id,base};
}
async function reviewAndSave(page){
  const dialog=page.locator('#model-edit-dialog');
  await dialog.locator('#model-edit-validate').click();
  await expect(dialog.locator('#model-edit-save')).toBeEnabled();
  await dialog.locator('#model-edit-save').click();
  await expect(dialog).not.toBeVisible();
}

test('adds and removes a repeated scenario step and its connections through reviewed source',async({page,request})=>{
  const p=await project(request);const before=await (await request.get(p.base+'/workspace')).json();
  await page.goto(`/projects/${p.id}`);await page.waitForFunction(()=>Boolean(window.sysgraf));
  await page.evaluate(()=>window.sysgraf.call('browser_scenario',{value:'task_lifecycle'}));
  const add=page.getByRole('button',{name:'Add scenario step',exact:true});
  await expect(add).toBeVisible({timeout:3000});await add.click();
  const dialog=page.locator('#model-edit-dialog');await expect(dialog).toBeVisible();
  const form=await page.evaluate(()=>window.sysgraf.call('browser_card_edit_state'));
  expect(form.target.kind).toBe('step_create');expect(form.target.id).toMatch(/^step_[0-9a-f]{32}$/);
  const id=form.target.id;
  await dialog.getByLabel('Step element',{exact:true}).selectOption('board');
  await dialog.getByLabel('Step order',{exact:true}).fill('10');
  await dialog.getByLabel('Description · English',{exact:true}).fill('<img src=x onerror=alert(1)>');
  await dialog.getByLabel('Description · 日本語',{exact:true}).fill('画面を再表示');
  await dialog.locator('#model-edit-validate').click();await expect(dialog.locator('#model-edit-save')).toBeEnabled();
  expect((await (await request.get(p.base+'/workspace')).json()).revision).toBe(before.revision);
  await dialog.locator('#model-edit-save').click();await expect(dialog).not.toBeVisible();
  await expect(page.locator('.swimlane-card')).toHaveCount(10);
  const card=page.locator(`[data-occurrence="${id}"]`);await expect(card).toContainText('<img src=x onerror=alert(1)>');
  await expect(card.locator('img')).toHaveCount(0);
  await card.click();await page.locator(`[data-add-transition="${id}"]`).click();
  await expect(dialog).toBeVisible();
  await dialog.getByLabel('To occurrence',{exact:true}).selectOption('before');
  await dialog.getByLabel('Relationship label · English',{exact:true}).fill('Repeat');
  await dialog.getByLabel('Relationship label · 日本語',{exact:true}).fill('繰り返す');
  await reviewAndSave(page);
  const connected=await (await request.get(p.base+'/workspace')).json();expect(connected.model.nodes).toEqual(before.model.nodes);
  await expect(page.locator('#swimlanes .link-path')).toHaveCount(9);
  await page.reload();await page.waitForFunction(()=>Boolean(window.sysgraf));
  await page.locator(`[data-occurrence="${id}"]`).click();
  await page.locator(`[data-remove-step="${id}"]`).click();await expect(dialog).toBeVisible();
  await expect(dialog).toContainText('1 scenario connection');
  await reviewAndSave(page);
  await expect(page.locator('.swimlane-card')).toHaveCount(9);
  await expect(page.locator('#swimlanes .link-path')).toHaveCount(8);
  expect((await (await request.get(p.base+'/workspace')).json()).model).toEqual(before.model);
});

test('scenario structure controls support bilingual touch, keyboard and browser automation',async({page,request})=>{
  const p=await project(request);
  await page.setViewportSize({width:390,height:844});
  await page.goto(`/projects/${p.id}`);await page.waitForFunction(()=>Boolean(window.sysgraf));
  for(const locale of ['en','ja','en-ja','ja-en']){
    await page.evaluate(value=>window.sysgraf.call('browser_locale',{value}),locale);
    const form=await page.evaluate(()=>window.sysgraf.call('browser_transition_create_open',{id:'task_lifecycle',value:'before'}));
    expect(form.open).toBe(true);expect(form.target.kind).toBe('transition_create');
    if(locale==='ja-en')await page.locator('#model-edit-dialog').screenshot({path:'/tmp/sysgraf-scenario-create-touch.png'});
    const dialog=page.locator('#model-edit-dialog');await expect(dialog).toBeVisible();
    expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
    expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1)).toBe(true);
    await page.keyboard.press('Escape');await expect(dialog).not.toBeVisible();
  }
  const form=await page.evaluate(()=>window.sysgraf.call('browser_transition_remove_open',{id:'task_lifecycle',value:'t1'}));
  expect(form.target.kind).toBe('transition_remove');
  await page.evaluate(()=>window.sysgraf.call('browser_card_edit_validate'));
  await page.evaluate(()=>window.sysgraf.call('browser_card_edit_save'));
  const saved=await (await request.get(p.base+'/workspace')).json();
  expect(saved.model.scenarios.task_lifecycle.transitions.t1).toBeUndefined();
  expect(Object.keys(saved.model.scenarios.task_lifecycle.steps)).toHaveLength(9);
});

test('an empty timeline can regain an occurrence and stale review preserves inputs',async({page,request})=>{
  const p=await project(request);
  const initial=await (await request.get(p.base+'/workspace')).json();
  initial.model.scenarios.task_lifecycle.steps={};initial.model.scenarios.task_lifecycle.transitions={};
  const cleared=await request.post(p.base+'/save',{data:{file:'workspace.k',source:`model: Project ${JSON.stringify(initial.model)}`,revision:initial.revision}});
  expect(cleared.ok(),await cleared.text()).toBe(true);
  await page.goto(`/projects/${p.id}`);await page.waitForFunction(()=>Boolean(window.sysgraf));
  await page.evaluate(()=>window.sysgraf.call('browser_scenario',{value:'task_lifecycle'}));
  await page.getByRole('button',{name:'Add scenario step',exact:true}).click();
  const dialog=page.locator('#model-edit-dialog');await expect(dialog).toBeVisible();
  await dialog.getByLabel('Step element',{exact:true}).selectOption('board');
  await expect(dialog.getByLabel('Step order',{exact:true})).toHaveValue('1');
  await reviewAndSave(page);await expect(page.locator('.swimlane-card')).toHaveCount(1);
  const form=await page.evaluate(()=>window.sysgraf.call('browser_step_create_open',{id:'task_lifecycle',value:'board'}));
  expect(form.target.kind).toBe('step_create');
  await page.evaluate(()=>window.sysgraf.call('browser_card_edit_validate'));
  const description=dialog.getByLabel('Description · English',{exact:true});await description.fill('Keep my input');
  await expect(dialog.locator('#model-edit-save')).toBeDisabled();
  await page.evaluate(()=>window.sysgraf.call('browser_card_edit_validate'));
  const before=await (await request.get(p.base+'/workspace')).json();
  const concurrent=await request.post(p.base+'/edits/save',{data:{revision:before.revision,edits:[{path:['name','en'],value:'Another change'}]}});
  expect(concurrent.ok(),await concurrent.text()).toBe(true);
  await dialog.locator('#model-edit-save').click();
  await expect(dialog.locator('#model-edit-status')).toContainText('The workspace changed');
  await expect(description).toHaveValue('Keep my input');await expect(dialog).toBeVisible();
  const after=await (await request.get(p.base+'/workspace')).json();
  expect(after.model.scenarios).toEqual(before.model.scenarios);expect(after.model.name.en).toBe('Another change');
});
