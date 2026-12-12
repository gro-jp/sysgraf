import {test,expect} from '@playwright/test';

test.use({serviceWorkers:'block'});
for(const kind of ['policy','command'])for(const scenario of [false,true])test(`relationship labels stay clear of ${kind==='policy'?'same-row':'different-row'} cards in ${scenario?'authored':'dependency'} timelines`,async({page,request})=>{
 const snapshot=await (await request.get('/api/projects/demo/workspace')).json();
 const label={en:'Continue after validating the request',ja:'リクエストを検証してから続行'};
 const node=(kind,name)=>({kind,name:{en:name,ja:`日本語 ${name}`},description:{en:'A synthetic card',ja:'テスト用カード'},context:'flow',intent:kind==='intent'?'':'goal',x:0,y:0,properties:{}});
 const model={...snapshot.model,contexts:{flow:{en:'Flow',ja:'フロー'}},nodes:{goal:node('intent','Goal'),a:node('policy','Validate'),b:node(kind,'Continue')},links:{next:{from:'a',to:'b',label}},behaviors:{},scenarios:{flow:{name:{en:'Flow',ja:'フロー'},description:{en:'Two policies',ja:'二つのポリシー'},intent:'goal',steps:{first:{node:'a',order:1,description:{}},second:{node:'b',order:2,description:{}}},transitions:{next:{from:'first',to:'second',label}}}}};
 await page.route('**/api/projects/demo/tools/call',route=>route.fulfill({json:{id:'label-fixture',tool:'workspace_get',status:'succeeded',can_cancel:false,result:{...snapshot,model}}}),{times:1});
 await page.goto('/projects/demo');await page.waitForFunction(()=>Boolean(window.sysgraf));
 await page.evaluate(()=>window.sysgraf.call('browser_view',{value:'swimlane'}));
 if(scenario)await page.evaluate(()=>window.sysgraf.call('browser_scenario',{value:'flow'}));
 for(const width of [1440,390]){
  await page.setViewportSize({width,height:900});
  for(const locale of ['en','ja','en-ja','ja-en']){
   await page.locator('#locale').selectOption(locale);
   await page.evaluate(()=>document.fonts.ready);
   const text=page.locator('#swimlanes .link-label');await expect(text).toHaveCount(1);
   for(const lang of locale.split('-'))await expect(text).toContainText(label[lang]);
   const overlaps=await page.evaluate(()=>{
    const text=document.querySelector('#swimlanes .link-label').getBoundingClientRect();
    return [...document.querySelectorAll('.swimlane-card')].filter(card=>{
     const box=card.getBoundingClientRect();
     return Math.min(text.right,box.right)>Math.max(text.left,box.left)&&Math.min(text.bottom,box.bottom)>Math.max(text.top,box.top);
    }).map(card=>card.dataset.id);
   });
   expect(overlaps,`${locale} at ${width}px: relationship text must not be hidden under cards`).toEqual([]);
   if(kind==='policy'&&scenario&&width===1440&&locale==='en-ja')await page.locator('#swimlanes .swimlane-content').screenshot({path:'docs/screenshots/swimlane-labels.png'});
  }
 }
 expect((await (await request.get('/api/projects/demo/workspace')).json()).revision).toBe(snapshot.revision);
});
