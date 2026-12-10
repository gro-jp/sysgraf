import {test,expect} from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';

test('review, validate and save coordinated drafts, then delete a module with history',async({page,request})=>{
  const project=await (await request.post('/api/projects',{data:{name:'Coordinated changes'}})).json();
  await page.goto(`/projects/${project.id}`);
  await page.waitForFunction(()=>Boolean(window.sysgraf));
  await page.evaluate(async()=>{
    await window.sysgraf.call('browser_draft_set',{file:'one.k',source:'model: Project {}\n# one'});
    await window.sysgraf.call('browser_draft_set',{file:'two.k',source:'model: Project {}\n# two'});
    await window.sysgraf.call('browser_source_open',{file:'one.k'});
  });
  await expect(page.locator('#pending-changes')).toContainText('one.k');
  await expect(page.locator('#pending-changes')).toContainText('two.k');
  await page.locator('#validate-changes').click();
  await expect(page.locator('#validation-result')).toContainText('valid');
  let snapshot=await (await request.get(`/api/projects/${project.id}/workspace`)).json();
  expect(snapshot.files['one.k']).toBeUndefined();
  await page.locator('#save-changes').click();
  await expect(page.locator('#validation-result')).toContainText('Saved');
  snapshot=await (await request.get(`/api/projects/${project.id}/workspace`)).json();
  expect(snapshot.files['one.k']).toContain('# one');
  expect(snapshot.files['two.k']).toContain('# two');
  await page.locator('#delete-module').click();
  await expect(page.locator('#kcl-editor')).toHaveJSProperty('readOnly',true);
  await expect(page.locator('#pending-changes')).toContainText('one.k');
  await page.reload();
  await page.locator('#open-source').click();
  await page.locator('#source-file').selectOption('one.k');
  await expect(page.locator('#restore-module')).toBeVisible();
  await page.locator('#save-changes').click();
  await expect(page.locator('#validation-result')).toContainText('Saved');
  const after=await (await request.get(`/api/projects/${project.id}/workspace`)).json();
  expect(after.files['one.k']).toBeUndefined();
  expect(after.files['two.k']).toContain('# two');
  const history=await (await request.get(`/api/projects/${project.id}/history/${snapshot.revision}`)).json();
  expect(history['one.k']).toContain('# one');
  expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
});

test('batch automation rejects stale drafts and supports deletion restore on touch screens',async({page,request})=>{
 const project=await (await request.post('/api/projects',{data:{name:'Batch automation'}})).json();
 await page.setViewportSize({width:390,height:844});
 await page.goto(`/projects/${project.id}`);
 await page.waitForFunction(()=>Boolean(window.sysgraf));
 await page.evaluate(async()=>{
   await window.sysgraf.call('browser_module_create',{file:'extra.k'});
   await window.sysgraf.call('browser_drafts_save');
   await window.sysgraf.call('browser_module_delete',{file:'extra.k'});
 });
 await expect(page.locator('#kcl-editor')).toHaveJSProperty('readOnly',true);
 await page.evaluate(()=>window.sysgraf.call('browser_module_restore',{file:'extra.k'}));
 await expect(page.locator('#kcl-editor')).toHaveJSProperty('readOnly',false);
 await page.evaluate(async()=>{
   await window.sysgraf.call('browser_draft_set',{file:'extra.k',source:'model: Project {}\n# local draft'});
   const current=await window.sysgraf.call('workspace_get');
   await window.sysgraf.call('model_changes_save',{revision:current.revision,changes:{'other.k':'model: Project {}'}});
 });
 await expect(page.evaluate(()=>window.sysgraf.call('browser_drafts_save'))).rejects.toThrow();
 await expect(page.locator('#pending-changes')).toContainText('extra.k');
 const saved=await (await request.get(`/api/projects/${project.id}/workspace`)).json();
 expect(saved.files['extra.k']).not.toContain('local draft');
 for(const locale of ['en','ja','en-ja','ja-en']){
   await page.evaluate(locale=>window.sysgraf.call('browser_locale',{value:locale}),locale);
   expect((await page.locator('#save-changes').boundingBox()).height).toBeGreaterThanOrEqual(44);
 }
 expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
 expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
});
