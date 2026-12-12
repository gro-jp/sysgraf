import {test,expect,chromium} from '@playwright/test';

for(const native of [false,true])test(`automation notices are localized and reads stay quiet (${native?'native WebMCP':'browser facade'})`,async({baseURL,request})=>{
 test.setTimeout(90000);const browser=await chromium.launch({args:native?['--enable-features=WebMCP,WebMCPTesting']:[]});
 try{
  const page=await browser.newPage({viewport:{width:390,height:844},reducedMotion:'reduce'});await page.goto(baseURL+'/projects/demo');await page.waitForFunction(()=>Boolean(window.sysgraf));
  if(native)await expect.poll(()=>page.evaluate(()=>window.sysgraf.native)).toBe(true);
  const before=await(await request.get('/api/projects/demo/workspace')).json();
  const call=async(name,args={})=>page.evaluate(async({name,args,native})=>{
   if(!native)return window.sysgraf.call(name,args);
   const context=document.modelContext||navigator.modelContext;const tool=(await context.getTools()).find(x=>x.name===name);return JSON.parse(await context.executeTool(tool,args));
  },{name,args,native});
  for(const locale of ['en','ja','en-ja','ja-en']){
   await page.locator('#locale').selectOption(locale);await expect(page.locator('#toast')).not.toBeVisible({timeout:10000});
   await call('browser_state');expect(await page.locator('#toast').isVisible()).toBe(false);
   await call('browser_control',{action:'state'});expect(await page.locator('#toast').isVisible()).toBe(false);
   const client=await page.evaluate(()=>window.sysgraf.client);
   const bridge=await request.post('/api/projects/demo/tools/call',{data:{name:'browser_state',arguments:{client}}});expect(bridge.ok()).toBe(true);expect(await page.locator('#toast').isVisible()).toBe(false);
   await call('browser_view',{value:'list'});await expect(page.locator('#outline')).toBeVisible();
   await expect(page.locator('#toast')).toHaveText(locale.startsWith('ja')?'外部からの操作を受け付けました。':'External action accepted.');
   await expect(page.locator('#toast')).toHaveAttribute('role','status');
   await call('workspace_get');await expect(page.locator('#toast')).not.toContainText(/browser_|workspace_get/);
   await expect(page.locator('#toast')).not.toBeVisible({timeout:10000});
   const failure=await page.evaluate(async()=>{try{await window.sysgraf.call('browser_view',{client:'wrong-tab',value:'graph'});return false;}catch{return true;}});expect(failure).toBe(true);expect(await page.locator('#toast').isVisible()).toBe(false);
  }
  expect(await(await request.get('/api/projects/demo/workspace')).json()).toEqual(before);
 }finally{await browser.close();}
});
