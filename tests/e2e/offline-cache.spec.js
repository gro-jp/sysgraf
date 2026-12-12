import {test,expect} from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';

test('offline status stays visible on touch layouts and clears after reconnecting',async({page,context})=>{
 await page.setViewportSize({width:390,height:844});
 await page.goto('/workspace');await page.waitForFunction(()=>Boolean(window.sysgraf));
 await page.evaluate(()=>navigator.serviceWorker.ready);await page.reload();
 await page.waitForFunction(()=>Boolean(window.sysgraf)&&Boolean(navigator.serviceWorker.controller));
 await context.setOffline(true);await page.reload();
 await expect(page.locator('body')).toHaveClass(/offline/);
 for(const locale of ['en','ja','en-ja','ja-en']){
  await page.locator('#locale').selectOption(locale);
  const status=page.locator('#offline-status');
  await expect(status).toBeVisible();
  await expect(status).toHaveAttribute('role','status');
  await expect(status).toContainText(locale.startsWith('ja')?'オフライン':'Offline');
  expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(391);
  expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
 }
 await page.screenshot({path:'docs/screenshots/mobile-offline.png'});
 await context.setOffline(false);
 await expect(page.locator('body')).not.toHaveClass(/offline/);
 await expect(page.locator('#offline-status')).toBeHidden();
});

test('large snapshots survive offline reload without crossing project boundaries',async({page,request,context})=>{
 const original=await (await request.get('/api/workspace')).json();
 const first=await (await request.post('/api/projects',{data:{name:'Large offline fixture'}})).json();
 const second=await (await request.post('/api/projects',{data:{name:'Separate offline fixture'}})).json();
 const snapshot={...original,files:{...original.files,'large.k':'#'+'x'.repeat(6*1024*1024)}};
 snapshot.model={...original.model,name:{en:'Large cached model',ja:'大きいキャッシュモデル'}};
 await page.route(`**/api/projects/${first.id}/tools/call`,route=>{
  const input=route.request().postDataJSON();
  if(input.name==='operation_start'&&input.arguments.tool==='workspace_get')return route.fulfill({json:{id:'large-fixture',tool:'workspace_get',status:'succeeded',can_cancel:false,result:snapshot}});
  return route.continue();
 });
 await page.goto(`/projects/${first.id}`);await page.waitForFunction(()=>Boolean(window.sysgraf));
 await expect(page.locator('.graph-node')).toHaveCount(Object.values(original.model.nodes).filter(node=>node.context==='identity').length);
 await page.evaluate(()=>navigator.serviceWorker.ready);await page.reload();await page.waitForFunction(()=>Boolean(window.sysgraf));await page.waitForFunction(()=>Boolean(navigator.serviceWorker.controller));
 await page.unroute(`**/api/projects/${first.id}/tools/call`);
 await context.setOffline(true);await page.reload();
 await expect(page.locator('.graph-node')).toHaveCount(Object.values(original.model.nodes).filter(node=>node.context==='identity').length);
 await page.locator('#open-source').click();await expect(page.locator('#kcl-editor')).toBeVisible();
 await page.locator('#source-file').selectOption('large.k');await expect(page.locator('#kcl-editor')).toHaveValue(snapshot.files['large.k']);
 await page.goto(`/projects/${second.id}`);await expect(page.locator('.graph-node')).toHaveCount(0);
});

test('legacy project snapshots migrate while offline and remain project isolated',async({page,request,context})=>{
 const snapshot=await (await request.get('/api/workspace')).json();
 const project=await (await request.post('/api/projects',{data:{name:'Legacy cache'}})).json();
 await page.goto('/workspace');await page.waitForFunction(()=>Boolean(window.sysgraf));await page.evaluate(()=>navigator.serviceWorker.ready);await page.reload();await page.waitForFunction(()=>Boolean(navigator.serviceWorker.controller));
 const key=`sysgraf.project.${project.id}.snapshot`;
 await page.evaluate(({key,snapshot})=>localStorage.setItem(key,JSON.stringify(snapshot)),{key,snapshot});
 await context.setOffline(true);await page.goto(`/projects/${project.id}`);
 await expect(page.locator('.graph-node')).toHaveCount(8);
 await expect.poll(()=>page.evaluate(key=>localStorage.getItem(key),key)).toBe(null);
 const cached=await page.evaluate(id=>new Promise((resolve,reject)=>{
  const request=indexedDB.open('sysgraf-snapshots',1);request.onerror=()=>reject(request.error);request.onsuccess=()=>{
   const db=request.result,tx=db.transaction('projects'),get=tx.objectStore('projects').get(id);tx.oncomplete=()=>{resolve(get.result);db.close();};tx.onerror=()=>reject(tx.error);
  };
 }),project.id);
 expect(cached).toEqual(snapshot);
 await page.reload();await expect(page.locator('.graph-node')).toHaveCount(8);
});

test('unavailable browser storage reports offline limits without losing the online model',async({page,request})=>{
 const before=await (await request.get('/api/workspace')).json();
 await page.addInitScript(()=>{const storage=window.indexedDB;window.denySnapshotStorage=true;Object.defineProperty(window,'indexedDB',{get(){if(window.denySnapshotStorage)throw new DOMException('Storage denied','SecurityError');return storage;}});});
 await page.goto('/workspace');await page.waitForFunction(()=>Boolean(window.sysgraf));
 await expect(page.getByText('This model could not be cached for offline use. Your saved server files are unchanged.',{exact:true})).toBeVisible();
 await expect(page.locator('.graph-node')).toHaveCount(8);
 await page.evaluate(()=>window.sysgraf.call('browser_view',{value:'list'}));
 await expect(page.getByText('This model could not be cached for offline use. Your saved server files are unchanged.',{exact:true})).toBeVisible();
 await page.locator('#offline-cache-warning').screenshot({path:'docs/screenshots/offline-cache-warning.png'});
 await page.setViewportSize({width:390,height:844});
 for(const locale of ['en','ja','en-ja','ja-en']){
  await page.locator('#locale').selectOption(locale);await expect(page.locator('#offline-cache-warning')).toBeVisible();
  expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(391);
  expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
 }
 await page.evaluate(()=>{window.denySnapshotStorage=false;});
 await page.evaluate(()=>window.sysgraf.call('browser_refresh'));
 await expect(page.locator('#offline-cache-warning')).toBeHidden();
 expect((await (await request.get('/api/workspace')).json()).revision).toBe(before.revision);
});
