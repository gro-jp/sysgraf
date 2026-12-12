import {test,expect} from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
test.use({serviceWorkers:'block'});
test('large graph details follow pan and focus while names, bilingual content and links remain available',async({page,request})=>{
 const snapshot=await (await request.get('/api/projects/demo/workspace')).json();
 const model={...snapshot.model,contexts:{flow:{en:'Flow',ja:'フロー'}},nodes:{},links:{},scenarios:{},behaviors:{}};
 for(let i=0;i<300;i++){
  model.nodes[`n${i}`]={kind:i?'command':'intent',name:{en:`Step ${i} <img>`,ja:`ステップ ${i}`},description:{en:'Literal <script> text',ja:'説明'},context:'flow',intent:i?'n0':'',x:i*400,y:20,properties:{}};
  if(i)model.links[`l${i}`]={from:`n${i-1}`,to:`n${i}`,label:{en:'Next',ja:'次へ'}};
 }
 await page.route('**/api/projects/demo/tools/call',route=>route.fulfill({json:{id:'viewport-fixture',tool:'workspace_get',status:'succeeded',can_cancel:false,result:{...snapshot,model}}}),{times:1});
 await page.goto('/projects/demo');await page.waitForFunction(()=>Boolean(window.sysgraf));
 await expect(page.locator('.graph-node')).toHaveCount(300);await expect(page.locator('#graph-world .link-path')).toHaveCount(299);
 const names=page.locator('#graph-world .node-name');expect(await names.count()).toBeLessThan(100);
 const initial=await names.allTextContents();
 await page.evaluate(()=>window.sysgraf.call('browser_pan',{x:1200,y:0}));
 expect(await names.allTextContents()).not.toEqual(initial);
 const far=page.locator('.graph-node[data-id="n299"]');await expect(far).toHaveAccessibleName(/Step 299/);
 await far.focus();await expect(far).toBeInViewport();await page.keyboard.press('Enter');
 await expect(far).toHaveAttribute('aria-pressed','true');await expect(far.locator('.node-name')).toHaveText('Step 299 <img>');
 await expect(page.locator('#detail-content')).toContainText('Step 299 <img>');
 for(const mode of ['en','ja','en-ja','ja-en']){
  await page.locator('#locale').selectOption(mode);await far.focus();await expect(far).toBeInViewport();
  const expected=mode.split('-').map(lang=>lang==='en'?'Step 299 <img>':'ステップ 299');
  await expect(far.locator('.node-name')).toHaveText(expected);
  await expect(page.locator('#graph-world img,#graph-world script')).toHaveCount(0);
  expect(await names.count()).toBeLessThan(100);
 }
 await page.setViewportSize({width:390,height:844});await far.focus();await expect(far).toBeInViewport();
 await expect(page.locator('.graph-node')).toHaveCount(300);await expect(page.locator('#graph-world .link-path')).toHaveCount(299);
 expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
 expect((await (await request.get('/api/projects/demo/workspace')).json()).revision).toBe(snapshot.revision);
});
