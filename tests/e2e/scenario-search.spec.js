import {test,expect} from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';

async function openFixture(page,request){
 const before=await (await request.get('/api/projects/demo/workspace')).json();
 const scenario=i=>({name:{en:`${i===999?'Recovery':'Access'} flow ${i}${i===999?' <img>':''}`,ja:`認証フロー ${i}`},description:{en:i===999?'Recover a lost passkey <script>':'Ordinary flow',ja:i===999?'紛失したパスキーを復旧':'通常の流れ'},intent:'sign_in',steps:{first:{node:'authenticate',order:1,description:{en:'Submit',ja:'送信'}}},transitions:{}});
 const scenarios=Object.fromEntries(Array.from({length:1000},(_,i)=>[`flow_${i}`,scenario(i)]));
 await page.route('**/api/projects/demo/tools/call',route=>{
  const call=route.request().postDataJSON();
  if(call.name==='operation_start'&&call.arguments?.tool==='workspace_get')return route.fulfill({json:{id:'scenario-search-fixture',tool:'workspace_get',status:'succeeded',can_cancel:false,result:{...before,model:{...before.model,scenarios}}}});
  return route.continue();
 });
 await page.goto('/projects/demo');await page.waitForFunction(()=>Boolean(window.sysgraf));
 await page.evaluate(()=>window.sysgraf.call('browser_scenario',{value:'flow_0'}));
 return before;
}

test('search a thousand bilingual scenarios without changing the current flow or saved model',async({page,request})=>{
 test.setTimeout(60000);
 const before=await openFixture(page,request);
 const current=await page.evaluate(()=>window.sysgraf.call('browser_state'));
 const picker=page.locator('#scenario');
 await page.locator('#scenario-search-toggle').click();
 await expect(page.locator('#scenario-search')).toBeFocused();
 for(const locale of ['en','ja','en-ja','ja-en']){
  await page.locator('#locale').selectOption(locale);
  await page.locator('#scenario-search').fill('紛失');
  await expect(picker.locator('option')).toHaveCount(3);
  await expect(picker).toHaveValue('flow_0');
  await expect(page.locator('#scenario-search-status')).toHaveText(locale.startsWith('ja')?'1000件中1件のシナリオ':'1 of 1000 scenarios');
  const state=await page.evaluate(()=>window.sysgraf.call('browser_state'));
  expect(state.scenarioSearchOpen).toBe(true);expect(state.scenarioSearch).toBe('紛失');expect(state.scenarioMatches).toEqual(['flow_999']);
  for(const key of ['scenario','context','intent','selected','search','revision'])expect(state[key]).toEqual(current[key]);
  await expect(page.locator('.swimlane-card')).toHaveCount(1);
 }
 await page.locator('#scenario-search').fill('no-such-flow');
 await expect(picker.locator('option')).toHaveCount(2);await expect(picker).toHaveValue('flow_0');
 await page.locator('#scenario-search').fill('<script>');await expect(picker.locator('option')).toHaveCount(3);
 await expect(page.locator('#scenario-controls script,#scenario-controls img')).toHaveCount(0);
 await page.locator('#locale').selectOption('en');await expect(picker.locator('option[value=flow_999]')).toContainText('<img>');
 await page.locator('#scenario-search').press('Escape');await expect(page.locator('#scenario-search-toggle')).toBeFocused();
 await expect(page.locator('#scenario-search-panel')).toBeHidden();await expect(picker.locator('option')).toHaveCount(1001);
 const result=await page.evaluate(()=>window.sysgraf.call('browser_scenario_search',{value:'ＦＬＯＷ＿９９９'}));
 expect(result.scenarioMatches).toEqual(['flow_999']);await expect(page.locator('#scenario-search-panel')).toBeVisible();
 await picker.focus();await page.keyboard.press('r');await page.keyboard.press('Enter');
 await expect(picker).toHaveValue('flow_999');
 await page.reload();await expect(picker).toHaveValue('flow_999');
 await expect(page.locator('#scenario-search-panel')).toBeHidden();
 expect(await (await request.get('/api/projects/demo/workspace')).json()).toEqual(before);
});

test('scenario search supports touch, localization, accessibility and offline cached models',async({page,request})=>{
 test.setTimeout(60000);
 await page.setViewportSize({width:390,height:844});await openFixture(page,request);
 await page.locator('#scenario-search-toggle').click();
 for(const locale of ['en','ja','en-ja','ja-en']){
  await page.locator('#locale').selectOption(locale);await page.locator('#scenario-search').fill('flow_999');
  await expect(page.locator('#scenario-search')).toHaveAccessibleName(locale.startsWith('ja')?'シナリオを検索':'Find a scenario');
  for(const id of ['scenario-search-toggle','scenario-search','scenario-search-clear','scenario']){
   const box=await page.locator('#'+id).boundingBox();expect(box.height).toBeGreaterThanOrEqual(44);expect(box.x).toBeGreaterThanOrEqual(0);expect(box.x+box.width).toBeLessThanOrEqual(391);
  }
  expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(391);
  expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
 }
 await page.locator('#scenario-search-clear').click();await expect(page.locator('#scenario-search')).toBeFocused();await expect(page.locator('#scenario-search')).toHaveValue('');
 await page.evaluate(()=>navigator.serviceWorker.ready);await page.waitForFunction(()=>navigator.serviceWorker.controller);
 await page.unrouteAll();await page.context().setOffline(true);await page.reload();
 await page.locator('#scenario-search-toggle').click();await page.locator('#scenario-search').fill('紛失');
 await expect(page.locator('#scenario option')).toHaveCount(3);await expect(page.locator('#scenario')).toHaveValue('flow_0');
 await page.context().setOffline(false);
});

test('CLI, MCP and native WebMCP search the connected scenario picker',async({request,baseURL})=>{
 test.setTimeout(60000);
 const {chromium}=await import('@playwright/test');
 const {execFile,spawn}=await import('node:child_process');
 const {promisify}=await import('node:util');
 const {createInterface}=await import('node:readline');
 const browser=await chromium.launch({args:['--enable-features=WebMCP,WebMCPTesting']});
 let child,lines;const pending=new Map();let sequence=0;
 try{
  const page=await browser.newPage({baseURL});await openFixture(page,request);
  await expect.poll(()=>page.evaluate(()=>window.sysgraf?.native)).toBe(true);
  const client=await page.evaluate(()=>window.sysgraf.client);
  const cli=await promisify(execFile)('./target/debug/sgf',['--url',baseURL,'browser_scenario_search','--json',JSON.stringify({client,value:'flow_998'})]);
  expect(JSON.parse(cli.stdout).scenarioMatches).toEqual(['flow_998']);await expect(page.locator('#scenario-search')).toHaveValue('flow_998');
  const closedCli=await promisify(execFile)('./target/debug/sgf',['--url',baseURL,'browser_scenario_search_close','--json',JSON.stringify({client})]);
  expect(JSON.parse(closedCli.stdout).scenarioSearchOpen).toBe(false);await expect(page.locator('#scenario-search-panel')).toBeHidden();
  child=spawn('./target/debug/sgf',['--url',baseURL,'mcp'],{stdio:['pipe','pipe','pipe']});
  lines=createInterface({input:child.stdout});lines.on('line',line=>{const value=JSON.parse(line);pending.get(value.id)?.finish(value);});
  const rpc=(method,params)=>new Promise((resolve,reject)=>{
   const id=++sequence;const timer=setTimeout(()=>{pending.delete(id);reject(new Error('MCP response deadline'));},15000);
   pending.set(id,{timer,finish:value=>{clearTimeout(timer);pending.delete(id);value.error?reject(new Error(JSON.stringify(value.error))):resolve(value.result);}});
   child.stdin.write(JSON.stringify({jsonrpc:'2.0',id,method,params})+'\n');
  });
  await rpc('initialize',{protocolVersion:'2025-11-25',capabilities:{},clientInfo:{name:'scenario-search-test',version:'1'}});
  child.stdin.write(JSON.stringify({jsonrpc:'2.0',method:'notifications/initialized'})+'\n');
  const result=await rpc('tools/call',{name:'browser_scenario_search',arguments:{client,value:'flow_997'}});
  expect(result.isError).not.toBe(true);expect((result.structuredContent??JSON.parse(result.content[0].text)).scenarioMatches).toEqual(['flow_997']);
  await expect(page.locator('#scenario-search')).toHaveValue('flow_997');
  const closedMcp=await rpc('tools/call',{name:'browser_scenario_search_close',arguments:{client}});
  expect(closedMcp.isError).not.toBe(true);expect((closedMcp.structuredContent??JSON.parse(closedMcp.content[0].text)).scenarioSearch).toBe('');
  await expect(page.locator('#scenario-search-panel')).toBeHidden();
  const native=JSON.parse(await page.evaluate(async()=>{
   const api=document.modelContext||navigator.modelContext;
   return api.executeTool((await api.getTools()).find(t=>t.name==='browser_scenario_search'),{value:'紛失'});
  }));
  expect(native.isError).not.toBe(true);expect(JSON.parse(native.content[0].text).scenarioMatches).toEqual(['flow_999']);
  await expect(page.locator('#scenario')).toHaveValue('flow_0');
  await page.locator('#locale').selectOption('en-ja');
  await expect(page.locator('#toast')).not.toBeVisible({timeout:10000});
  await page.screenshot({path:'docs/screenshots/scenario-search.png'});
  await page.locator('#scenario-search').focus();
  const closedNative=JSON.parse(await page.evaluate(async()=>{
   const api=document.modelContext||navigator.modelContext;
   return api.executeTool((await api.getTools()).find(t=>t.name==='browser_scenario_search_close'),{});
  }));
  expect(closedNative.isError).not.toBe(true);const closed=JSON.parse(closedNative.content[0].text);
  expect(closed.scenarioSearchOpen).toBe(false);expect(closed.scenarioMatches).toHaveLength(1000);expect(closed.scenario).toBe('flow_0');
  await expect(page.locator('#scenario-search-toggle')).toBeFocused();
 }finally{
  for(const item of pending.values())clearTimeout(item.timer);
  lines?.close();child?.stdin.end();child?.kill();await browser.close();
 }
});
