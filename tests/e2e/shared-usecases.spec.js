import {test,expect} from '@playwright/test';
const text=(en,ja)=>({en,ja});
test('shared scenario concepts remain selectable across every view and offline reload without changing ownership',async({page,request})=>{
 test.setTimeout(60000);
 const seed=await(await request.get('/api/workspace')).json();
 const project=await(await request.post('/api/projects',{data:{name:'Shared use-case projection'}})).json();
 const base=`/api/projects/${project.id}`,empty=await(await request.get(base+'/workspace')).json();
 const intent={kind:'intent',context:'identity',intent:'',name:text('Shared journey','共有フロー'),description:text('Reuse existing concepts','既存概念を再利用'),x:0,y:0,properties:{}};
 const scenario={name:text('Cross-context journey','コンテキスト間のフロー'),description:text('One shared screen appears twice','同じ共有画面が2回登場'),intent:'shared_journey',steps:{start:{node:'portal',order:1},book:{node:'appointment',order:2},end:{node:'portal',order:3}},transitions:{start_book:{from:'start',to:'book',label:text('Next','次へ')},book_end:{from:'book',to:'end',label:text('Return','戻る')}}};
 const changes=Object.fromEntries(Object.entries(seed.files).filter(([file])=>file!=='schema.k'));
 changes['shared-journey.k']='model: Project '+JSON.stringify({nodes:{shared_journey:intent},scenarios:{shared_journey:scenario}});
 const response=await request.post(base+'/changes/save',{data:{revision:empty.revision,changes}});expect(response.ok(),await response.text()).toBe(true);const saved=await response.json();
 await page.goto(`/projects/${project.id}`);await page.waitForFunction(()=>Boolean(window.sysgraf));
 await page.evaluate(()=>window.sysgraf.call('browser_scenario',{value:'shared_journey'}));
 await expect(page.locator('.swimlane-card')).toHaveCount(3);
 await page.locator('[data-occurrence="start"]').click();
 for(const view of ['graph','list','tree','cards']){
  await page.evaluate(value=>window.sysgraf.call('browser_view',{value}),view);
  if(view==='list')await expect(page.locator('#outline').getByRole('button',{name:'Patient portal',exact:true})).toBeVisible();
  else {
   const selector=view==='graph'?'.graph-node':`#${view} .collection-card`;
   await expect(page.locator(selector)).toHaveCount(3);
   await expect(page.locator(selector+'[data-id="portal"]')).toHaveAttribute('aria-pressed','true');
   await expect(page.locator(selector+'[data-id="appointment"]')).toBeVisible();
  }
  if(view==='cards'){await page.locator('#toast').waitFor({state:'hidden'});await page.screenshot({path:test.info().outputPath('shared-usecase.png')});}
  const state=await page.evaluate(()=>window.sysgraf.call('browser_state'));expect(state.selected).toBe('portal');expect(state.intent).toBe('shared_journey');
 }
 await page.setViewportSize({width:390,height:844});await page.evaluate(()=>window.sysgraf.call('browser_locale',{value:'ja-en'}));
 await expect(page.locator('#cards [data-id="portal"]')).toContainText('患者ポータル');
 await expect(page.locator('#cards [data-id="portal"]')).toContainText('Patient portal');
 await page.evaluate(()=>navigator.serviceWorker.ready);await page.waitForFunction(()=>Boolean(navigator.serviceWorker.controller));
 await page.context().setOffline(true);await page.reload();await expect(page.locator('#cards .collection-card')).toHaveCount(3);await page.context().setOffline(false);
 const after=await(await request.get(base+'/workspace')).json();expect(after.revision).toBe(saved.revision);expect(after.model.nodes).toEqual(saved.model.nodes);
});
