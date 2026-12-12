import {test,expect} from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';

test('an empty project can create a bilingual bounded context, review source and then add concepts',async({page,request})=>{
 const project=await (await request.post('/api/projects',{data:{name:'Context creation'}})).json();
 const base=`/api/projects/${project.id}`;
 const before=await (await request.get(base+'/workspace')).json();
 await page.goto(`/projects/${project.id}`);await page.waitForFunction(()=>Boolean(window.sysgraf));
 await page.getByRole('button',{name:'Add context',exact:true}).click();
 const dialog=page.locator('#model-edit-dialog');
 await expect(dialog.getByRole('heading',{name:'Add context',exact:true})).toBeVisible();
 await dialog.getByLabel('Name · English',{exact:true}).fill('Clinical records');
 await dialog.getByLabel('Name · 日本語',{exact:true}).fill('診療記録');
 await dialog.getByRole('button',{name:'Validate changes',exact:true}).click();
 await expect(page.locator('#model-edit-save')).toBeEnabled();
 await expect(page.locator('#model-edit-sources')).toContainText('Clinical records');
 expect((await (await request.get(base+'/workspace')).json()).revision).toBe(before.revision);
 while(await dialog.locator('.model-operation button').count())await dialog.locator('.model-operation button').first().click();
 await dialog.screenshot({path:'docs/screenshots/context-authoring.png'});
 await dialog.getByRole('button',{name:'Create context',exact:true}).click();
 await expect(dialog).not.toBeVisible();
 const after=await (await request.get(base+'/workspace')).json();
 const id=Object.keys(after.model.contexts).find(id=>after.model.contexts[id].en==='Clinical records');
 expect(id).toBeTruthy();expect(after.model.contexts[id].ja).toBe('診療記録');
 for(const [file,source] of Object.entries(before.files))expect(after.files[file]).toBe(source);
 expect((await page.evaluate(()=>window.sysgraf.call('browser_state'))).context).toBe(id);
 await page.getByRole('button',{name:'Add concept',exact:true}).click();
 await expect(dialog.getByLabel('Bounded context',{exact:true})).toHaveValue(id);
 await page.evaluate(()=>window.sysgraf.call('browser_card_edit_close'));
 await page.reload();await expect(page.locator('#contexts')).toContainText('Clinical records');
 expect((await (await request.get(base+'/workspace')).json()).revision).toBe(after.revision);
});

test('context creation supports browser controls, bilingual touch layouts and safe literal labels',async({page,request})=>{
 const project=await (await request.post('/api/projects',{data:{name:'Context accessibility'}})).json();
 await page.setViewportSize({width:390,height:844});await page.goto(`/projects/${project.id}`);await page.waitForFunction(()=>Boolean(window.sysgraf));
 const before=await page.evaluate(()=>window.sysgraf.call('workspace_get'));
 for(const locale of ['en','ja','en-ja','ja-en']){
  await page.evaluate(value=>window.sysgraf.call('browser_locale',{value}),locale);
  let form=await page.evaluate(()=>window.sysgraf.call('browser_context_create_open'));
  for(const [path,value] of [[['name','en'],'<img src=x onerror=alert(1)>'],[['name','ja'],'記録の境界']]){
   const field=form.fields.find(f=>JSON.stringify(f.path)===JSON.stringify(path));expect(field).toBeTruthy();
   form=await page.evaluate(args=>window.sysgraf.call('browser_card_edit_set',args),{id:field.id,value});
  }
  await page.evaluate(()=>window.sysgraf.call('browser_card_edit_validate'));
  await expect(page.locator('#model-edit-save')).toBeEnabled();
  await expect(page.locator('#model-edit-sources img')).toHaveCount(0);
  const languages=await page.locator('#model-edit-values .model-edit-languages [data-lang]').evaluateAll(items=>items.map(item=>item.dataset.lang));
  expect(languages).toEqual(locale.startsWith('ja')?['ja','en']:['en','ja']);
  expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
  expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(391);
  await page.evaluate(()=>window.sysgraf.call('browser_card_edit_close'));
  await expect(page.locator('#add-context')).toBeFocused();
  expect((await page.locator('#add-context').boundingBox()).height).toBeGreaterThanOrEqual(44);
 }
 expect((await page.evaluate(()=>window.sysgraf.call('workspace_get'))).revision).toBe(before.revision);
});
