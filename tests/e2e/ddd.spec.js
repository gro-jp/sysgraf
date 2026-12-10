import {test,expect} from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import {readFileSync} from 'node:fs';
const source=readFileSync(new URL('../../docs/examples/shipping-events.k',import.meta.url),'utf8');
async function project(request){
 const created=await (await request.post('/api/projects',{data:{name:'DDD shipping example'}})).json();
 const base=`/api/projects/${created.id}`;
 const empty=await (await request.get(base+'/workspace')).json();
 const save=await request.post(base+'/changes/save',{data:{revision:empty.revision,changes:{'workspace.k':source}}});
 expect(save.ok(),await save.text()).toBe(true);
 return {id:created.id,base,snapshot:await save.json()};
}
test('DDD roles share bilingual views, selection, automation and offline storage',async({page,request})=>{
 const p=await project(request);
 await page.setViewportSize({width:390,height:844});
 await page.goto(`/projects/${p.id}`);
 await page.waitForFunction(()=>Boolean(window.sysgraf));
 await page.evaluate(()=>window.sysgraf.call('browser_context',{value:'all'}));
 for(const mode of ['en','ja','en-ja','ja-en']){
  await page.locator('#locale').selectOption(mode);
  for(const [view,region] of [['graph','#graph-world'],['swimlane','#swimlanes'],['tree','#tree'],['cards','#cards']]){
   await page.evaluate(value=>window.sysgraf.call('browser_view',{value}),view);
   for(const [id,en,ja] of [['handler','Event handler','イベントハンドラー'],['address','Value object','値オブジェクト'],['carrier','External system','外部システム']]){
    const type=page.locator(`${region} [data-id="${id}"] .node-type`);
    for(const lang of mode.split('-')) await expect(type).toContainText(lang==='ja'?ja:en);
   }
  }
 }
 await page.evaluate(()=>window.sysgraf.call('browser_select',{value:'handler'}));
 await expect(page.locator('#detail-content')).toContainText('Shipment requested');
 await page.evaluate(()=>window.sysgraf.call('browser_details_close'));
 const axe=await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze();
 expect(axe.violations).toEqual([]);
 expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(391);
 await page.locator('#list-tab').click();
 await expect(page.locator('#outline')).toContainText('イベントハンドラー');
 expect((await (await request.get(p.base+'/workspace')).json()).revision).toBe(p.snapshot.revision);
 await page.evaluate(()=>navigator.serviceWorker.ready);
 await page.waitForFunction(()=>Boolean(navigator.serviceWorker.controller));
 await page.context().setOffline(true);await page.reload();
 await expect(page.locator('#outline')).toContainText('イベントハンドラー');
 await page.context().setOffline(false);
});
test('removing a handler subscription fails validation without replacing source',async({request})=>{
 const p=await project(request),model=structuredClone(p.snapshot.model);
 delete model.links.subscription;
 const response=await request.post(p.base+'/changes/preview',{data:{revision:p.snapshot.revision,changes:{'workspace.k':`model: Project ${JSON.stringify(model)}`}}});
 expect(response.ok()).toBe(false);
 expect((await response.json()).error).toBe('invalid_event_handler');
 const after=await (await request.get(p.base+'/workspace')).json();
 expect(after.revision).toBe(p.snapshot.revision);
 expect(after.files).toEqual(p.snapshot.files);
});

test('legend explains only visible DDD roles after filtering and scenario changes',async({page,request})=>{
 const p=await project(request);
 await page.goto(`/projects/${p.id}`);
 await page.waitForFunction(()=>Boolean(window.sysgraf));
 await page.evaluate(()=>window.sysgraf.call('browser_context',{value:'all'}));
 await expect(page.locator('#model-legend .legend-item')).toHaveCount(6);
 await expect(page.locator('#model-legend')).toContainText('Value object');
 await page.locator('#search').fill('value_object');
 await expect(page.locator('#model-legend .legend-item')).toHaveCount(1);
 await expect(page.locator('#model-legend')).toContainText('Value object');
 await page.evaluate(()=>window.sysgraf.call('browser_scenario',{value:'handoff'}));
 await expect(page.locator('#model-legend .legend-item')).toHaveCount(0);
 await page.locator('#search').fill('');
 await expect(page.locator('#model-legend .legend-item')).toHaveCount(4);
 await expect(page.locator('#model-legend')).not.toContainText('Value object');
 await page.locator('#locale').selectOption('ja-en');
 await expect(page.locator('#model-legend')).toContainText('イベントハンドラー');
 await page.evaluate(()=>window.sysgraf.call('browser_view',{value:'cards'}));
 await expect(page.locator('#model-legend .legend-item')).toHaveCount(6);
 await expect(page.locator('#model-legend')).toContainText('値オブジェクト');
});
