import {test,expect} from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import {readFileSync} from 'node:fs';
async function project(request){
 const p=await (await request.post('/api/projects',{data:{name:'Behavior examples'}})).json();
 const base=`/api/projects/${p.id}`;
 const empty=await (await request.get(base+'/workspace')).json();
 const changes={'workspace.k':readFileSync('docs/examples/task-scenario.k','utf8'),'behaviors.k':readFileSync('docs/examples/task-behaviors.k','utf8').replace('The task list is empty','<script>unsafe</script>')};
 const save=await request.post(base+'/changes/save',{data:{revision:empty.revision,changes}});
 expect(save.ok(),await save.text()).toBe(true);
 const saved=await save.json();
 return {p,base,saved};
}
test('structured behavior expectations are bilingual, safe, discoverable and available offline',async({page,request})=>{
 const {p,base,saved}=await project(request);
 await page.goto(`/projects/${p.id}`);await page.waitForFunction(()=>Boolean(window.sysgraf));
 await page.evaluate(()=>window.sysgraf.call('browser_behavior_open',{value:'add_task'}));
 await expect(page.locator('[data-behavior-id="add_task"]')).toHaveAttribute('open','');
 for(const mode of ['en','ja','en-ja','ja-en']){
  await page.locator('#locale').selectOption(mode);
  await expect(page.locator('[data-behavior-id]')).toHaveCount(2);
  const columns=page.locator('[data-behavior-id="add_task"] .behavior-column');
  await expect(columns).toHaveCount(mode.split('-').length);
  expect(await columns.evaluateAll(items=>items.map(item=>item.lang))).toEqual(mode.split('-'));
  await expect(page.locator('[data-behavior-id="add_task"]')).toHaveAttribute('open','');
  if(mode.includes('-')){
   const rows=await columns.evaluateAll(items=>items.map(item=>[...item.querySelectorAll('h5')].map(h=>Math.round(h.getBoundingClientRect().top))));
   expect(rows[0]).toEqual(rows[1]);
  }
 }
 await expect(page.locator('[data-behavior-id="add_task"]')).toContainText('<script>unsafe</script>');
 await expect(page.locator('#detail-content script')).toHaveCount(0);
 const closed=await page.evaluate(()=>window.sysgraf.call('browser_behavior_close',{value:'add_task'}));
 expect(closed.openBehaviors).not.toContain('add_task');
 expect(closed.behaviors).toEqual(['add_task','empty_title']);
 await page.evaluate(()=>window.sysgraf.call('browser_behavior_open',{value:'add_task'}));
 await page.evaluate(()=>window.sysgraf.call('browser_behavior_open',{value:'empty_title'}));
 await page.setViewportSize({width:390,height:844});
 expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(391);
 const axe=await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze();expect(axe.violations).toEqual([]);
 expect((await (await request.get(base+'/workspace')).json()).revision).toBe(saved.revision);
 await page.evaluate(()=>navigator.serviceWorker.ready);await page.waitForFunction(()=>Boolean(navigator.serviceWorker.controller));
 await page.context().setOffline(true);await page.reload();
 await page.locator('#list-tab').click();
 await page.locator('#outline button').filter({hasText:'Manage my tasks'}).click();
 await expect(page.locator('[data-behavior-id]')).toHaveCount(2);
 const offlineCase=page.locator('[data-behavior-id="add_task"]');
 await offlineCase.locator('summary').focus();await page.keyboard.press('Enter');
 await expect(offlineCase).toHaveAttribute('open','');
 await page.keyboard.press('Space');await expect(offlineCase).not.toHaveAttribute('open','');
 await page.context().setOffline(false);
});

test('behavior cases use validated edit tools and remain cited specification evidence',async({page,request})=>{
 const {p,base,saved}=await project(request);
 const edit=await request.post('/api/tools/call',{data:{name:'model_edits_preview',arguments:{project:p.id,revision:saved.revision,edits:[{path:['behaviors','add_task','when','en'],value:'Submit another title'}]}}});
 expect(edit.ok(),await edit.text()).toBe(true);
 expect((await edit.json()).model.behaviors.add_task.when.en).toBe('Submit another title');
 const invalid=await request.post(base+'/edits/save',{data:{revision:saved.revision,edits:[{path:['behaviors','add_task','nodes'],value:['missing']}]}});
 expect(invalid.ok()).toBe(false);
 expect((await (await request.get(base+'/workspace')).json()).files).toEqual(saved.files);
 await page.goto(`/projects/${p.id}`);
 await page.locator('#open-specifications').click();await page.locator('#spec-generate').click();
 await expect(page.locator('#spec-status')).toContainText('Unreviewed draft');
 await page.locator('#spec-sections [data-source]').filter({hasText:'Behavior case · add_task'}).click();
 await expect(page.locator('#spec-evidence')).toContainText('The user adds');
 await expect(page.locator('#spec-evidence')).toContainText('proposed');
 await expect(page.locator('#spec-evidence')).toContainText('<script>unsafe</script>');
 await expect(page.locator('#spec-evidence script')).toHaveCount(0);
});
