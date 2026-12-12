import {test,expect} from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
async function seededProject(request){
 const original=await (await request.get('/api/workspace')).json();
 const project=await (await request.post('/api/projects',{data:{name:'Context editing'}})).json();
 const base=`/api/projects/${project.id}`;
 const empty=await (await request.get(base+'/workspace')).json();
 const changes=Object.fromEntries(Object.entries(original.files).filter(([file])=>file!=='schema.k'));
 const saved=await request.post(base+'/changes/save',{data:{revision:empty.revision,changes}});expect(saved.ok(),await saved.text()).toBe(true);
 return {base,id:project.id};
}
test('context names preview and persist without changing IDs, concepts or flows',async({page,request})=>{
 const project=await seededProject(request);await page.goto(`/projects/${project.id}`);await page.waitForFunction(()=>Boolean(window.sysgraf));
 await page.evaluate(()=>window.sysgraf.call('browser_context',{value:'all'}));
 await expect(page.locator('#edit-context')).toHaveCount(0);
 await page.evaluate(()=>window.sysgraf.call('browser_context',{value:'scheduling'}));
 const before=await (await request.get(project.base+'/workspace')).json();
 await page.getByRole('button',{name:'Edit context',exact:true}).click();
 const dialog=page.locator('#model-edit-dialog');await expect(dialog.getByRole('heading',{name:'Edit context',exact:true})).toBeVisible();
 await dialog.getByLabel('Name · English',{exact:true}).fill('Care coordination');
 await dialog.getByLabel('Name · 日本語',{exact:true}).fill('診療の調整');
 await dialog.getByRole('button',{name:'Validate changes',exact:true}).click();await expect(page.locator('#model-edit-save')).toBeEnabled();
 expect((await (await request.get(project.base+'/workspace')).json()).revision).toBe(before.revision);
 while(await dialog.locator('.model-operation button').count())await dialog.locator('.model-operation button').first().click();
 await dialog.screenshot({path:'docs/screenshots/context-editing.png'});
 await dialog.getByRole('button',{name:'Save changes',exact:true}).click();await expect(dialog).not.toBeVisible();
 await expect(page.locator('#edit-context')).toBeFocused();
 const after=await (await request.get(project.base+'/workspace')).json();
 const expected=structuredClone(before.model);expected.contexts.scheduling={...expected.contexts.scheduling,en:'Care coordination',ja:'診療の調整'};expect(after.model).toEqual(expected);
 await expect(page.locator('#contexts')).toContainText('Care coordination');
 await page.reload();await expect(page.locator('#contexts')).toContainText('Care coordination');
 await page.locator('#locale').selectOption('ja');await expect(page.locator('#contexts')).toContainText('診療の調整');
});
test('browser agents edit context names in accessible bilingual touch forms',async({page,request})=>{
 const project=await seededProject(request);await page.setViewportSize({width:390,height:844});await page.goto(`/projects/${project.id}`);await page.waitForFunction(()=>Boolean(window.sysgraf));
 const before=await page.evaluate(()=>window.sysgraf.call('workspace_get'));
 for(const locale of ['en','ja','en-ja','ja-en']){
  await page.evaluate(value=>window.sysgraf.call('browser_locale',{value}),locale);
  let form=await page.evaluate(()=>window.sysgraf.call('browser_context_edit_open',{value:'scheduling'}));expect(form.open).toBe(true);
  const field=form.fields.find(f=>JSON.stringify(f.path)===JSON.stringify(['contexts','scheduling','en']));expect(field).toBeTruthy();
  await page.evaluate(args=>window.sysgraf.call('browser_card_edit_set',args),{id:field.id,value:'<img src=x onerror=alert(1)>'});
  await page.evaluate(()=>window.sysgraf.call('browser_card_edit_validate'));await expect(page.locator('#model-edit-save')).toBeEnabled();
  await expect(page.locator('#model-edit-sources img')).toHaveCount(0);
  expect(await page.locator('#model-edit-values [data-lang]').evaluateAll(items=>items.map(el=>el.dataset.lang))).toEqual(locale.startsWith('ja')?['ja','en']:['en','ja']);
  expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
  expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(391);
  await page.evaluate(()=>window.sysgraf.call('browser_card_edit_close'));await expect(page.locator('#edit-context')).toBeFocused();
  expect((await page.locator('#edit-context').boundingBox()).height).toBeGreaterThanOrEqual(44);
 }
 expect((await page.evaluate(()=>window.sysgraf.call('workspace_get'))).revision).toBe(before.revision);
});
