import {test,expect} from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import {readFile} from 'node:fs/promises';

async function reviewedProject(request){
  const project=await(await request.post('/api/projects',{data:{name:'Task generator example'}})).json();
  const base=`/api/projects/${project.id}`;
  const initial=await(await request.get(base+'/workspace')).json();
  const source=await readFile('docs/examples/task-scenario.k','utf8');
  const saved=await(await request.post(base+'/save',{data:{file:'workspace.k',source,revision:initial.revision}})).json();
  expect(saved.revision).toBeTruthy();
  const job=await(await request.post(base+'/specifications',{data:{revision:saved.revision}})).json();
  await expect.poll(async()=> (await(await request.get(`${base}/specifications/${job.id}`)).json()).status,{timeout:20000}).toBe('ready');
  const spec=await(await request.get(`${base}/specifications/${job.id}/bundle`)).json();
  expect((await request.post(`${base}/specifications/${job.id}/review`,{data:{artifact_hash:spec.artifact_hash}})).ok()).toBe(true);
  return {project,base,saved,spec};
}

test('project code generation retains test evidence, reviews and downloads immutable code',async({page,request})=>{
  test.setTimeout(90000);
  const fixture=await reviewedProject(request);
  await page.goto(`/projects/${fixture.project.id}`);
  await expect(page.locator('#open-generations')).toBeVisible();
  await page.locator('#open-generations').click();
  const dialog=page.locator('#generations-dialog');
  await expect(dialog).toBeVisible();
  await page.locator('#generation-generate').click();
  await expect(page.locator('#generation-status')).toContainText('Ready for review',{timeout:30000});
  await expect(page.locator('#generation-cases')).toContainText('renders_task_form');
  expect(await page.locator('#generation-cases script, #generation-summary script').count()).toBe(0);
  await expect(page.locator('#generation-cases')).toContainText('Failed → Passed');
  await expect(page.locator('#generation-download-tar')).toBeDisabled();
  await page.locator('#generation-file-select').selectOption('src/lib.rs');
  await expect(page.locator('#generation-source')).toContainText('pub fn router');
  await page.locator('#generation-review').click();
  await expect(page.locator('#generation-status')).toContainText('Reviewed');
  const pending=page.waitForEvent('download');
  await page.locator('#generation-download-json').click();
  const downloaded=await pending;
  const bundle=JSON.parse(await readFile(await downloaded.path(),'utf8'));
  expect(bundle.evidence.source.source.revision).toBe(fixture.saved.revision);
  expect(bundle.evidence.red.observation.failed).toHaveLength(3);
  expect(bundle.evidence.green.observation.passed).toHaveLength(3);
  expect(bundle.files['tests/acceptance.rs']).toBe(bundle.evidence.plan.files['tests/acceptance.rs']);
  expect(bundle.files['Cargo.lock']).toContain('axum');
  await page.reload();
  await page.locator('#open-generations').click();
  await expect(page.locator('#generation-status')).toContainText('Reviewed');
  const archive=page.waitForEvent('download');
  await page.locator('#generation-download-tar').click();
  expect((await archive).suggestedFilename()).toMatch(/\.tar$/);
  expect((await(await request.get(fixture.base+'/workspace')).json()).files).toEqual(fixture.saved.files);
  await page.keyboard.press('Escape');
  await expect(page.locator('#open-generations')).toBeFocused();
});

test('generation review is bilingual, touch accessible and uses the browser automation controls',async({page,request})=>{
  test.setTimeout(90000);
  const fixture=await reviewedProject(request);
  await page.setViewportSize({width:390,height:844});
  await page.goto(`/projects/${fixture.project.id}`);
  await page.waitForFunction(()=>Boolean(window.sysgraf));
  const tools=(await(await request.get('/api/tools')).json()).tools;
  for(const name of ['browser_generation_state','browser_generation_download'])expect(tools.find(tool=>tool.name===name).annotations.readOnlyHint).toBe(true);

  await page.evaluate(()=>window.sysgraf.call('browser_generations_open',{}));
  await page.evaluate(()=>window.sysgraf.call('browser_generation_generate',{}));
  await expect(page.locator('#generation-status')).toContainText('Ready for review',{timeout:30000});
  for(const mode of ['en','ja','en-ja','ja-en']){
    await page.keyboard.press('Escape');
    await page.locator('#locale').selectOption(mode);
    await page.locator('#open-generations').click();
    const langs=await page.locator('#generation-cases .spec-columns').first().locator('[lang]').evaluateAll(nodes=>nodes.map(node=>node.lang));
    expect(langs).toEqual(mode.split('-'));
    expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
  }
  expect((await page.locator('#generation-review').boundingBox()).height).toBeGreaterThanOrEqual(44);
  expect((await new AxeBuilder({page}).include('#generations-dialog').withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
  const state=await page.evaluate(()=>window.sysgraf.call('browser_generation_state',{}));
  expect(state.open).toBe(true);
  expect(state.selected).toBeTruthy();
  await page.evaluate(()=>window.sysgraf.call('browser_generation_file',{value:'tests/acceptance.rs'}));
  await expect(page.locator('#generation-source')).toContainText('renders_task_form');
  await page.evaluate(()=>window.sysgraf.call('browser_generation_review',{}));
  const pending=page.waitForEvent('download');
  await page.evaluate(()=>window.sysgraf.call('browser_generation_download',{value:'json'}));
  await pending;
});

test('generation protects drafts, reports runtime failures and disables offline writes',async({page,request,context})=>{
  const fixture=await reviewedProject(request);
  await page.goto(`/projects/${fixture.project.id}`);
  await page.waitForFunction(()=>Boolean(window.sysgraf));
  await page.evaluate(()=>window.sysgraf.call('browser_draft_set',{file:'workspace.k',source:'model: Project {}\n# unsaved'}));
  await page.locator('#open-generations').click();
  await expect(page.locator('#generation-generate')).toBeDisabled();
  await expect(page.locator('#generation-notice')).toContainText('unsaved');
  await page.keyboard.press('Escape');
  await page.evaluate(()=>window.sysgraf.call('browser_draft_discard',{file:'workspace.k'}));
  await page.route('**/generations',async route=>{
    if(route.request().method()==='POST')await route.fulfill({status:422,contentType:'application/json',body:JSON.stringify({error:'generation_runtime_unavailable'})});
    else await route.continue();
  });
  await page.locator('#open-generations').click();
  await page.locator('#generation-generate').click();
  await expect(page.locator('#generation-status')).toContainText('container runtime');
  await expect(page.locator('#generation-generate')).toBeEnabled();
  await context.setOffline(true);
  await expect(page.locator('#generation-generate')).toBeDisabled();
  await expect(page.locator('#generation-review')).toBeDisabled();
  await expect(page.locator('#generation-download-tar')).toBeDisabled();
  await context.setOffline(false);
  expect((await(await request.get(fixture.base+'/workspace')).json()).files).toEqual(fixture.saved.files);
});

test('a reviewed specification opens code generation with that exact input',async({page,request})=>{
  const fixture=await reviewedProject(request);
  await page.goto(`/projects/${fixture.project.id}`);
  await page.locator('#open-specifications').click();
  await expect(page.locator('#spec-generate-code')).toBeEnabled();
  await page.locator('#spec-generate-code').click();
  await expect(page.locator('#specifications-dialog')).not.toBeVisible();
  await expect(page.locator('#generations-dialog')).toBeVisible();
  await expect(page.locator('#generation-specification')).toHaveValue(fixture.spec.id);
  await expect(page.locator('#generation-generate')).toBeEnabled();
  await page.keyboard.press('Escape');
  await expect(page.locator('#open-specifications')).toBeFocused();
});

test('rejected provider output remains literal inspection evidence and cannot be reviewed',async({page,request})=>{
  const fixture=await reviewedProject(request);
  const job={id:'fe5c56ef-2247-43cb-83de-a84938647018',status:'failed',created_at:1,generator:'rust-harm-v1',error:'generation_files',revision:fixture.saved.revision,artifact_hash:'rejected',reviewed_at:null};
  const rejected={stage:'test_plan',error:'generation_files',files:['Cargo.toml'],candidate:{files:[{path:'Cargo.toml',content:'<script>window.rejectedOutputExecuted=true</script>'}]},omitted:false};
  await page.route('**/generations',route=>route.fulfill({status:200,contentType:'application/json',body:JSON.stringify({generations:[job]})}));
  await page.route(`**/generations/${job.id}/bundle`,route=>route.fulfill({status:200,contentType:'application/json',body:JSON.stringify({...job,source:{},plan:null,red:null,implementation:null,green:null,rejected})}));
  await page.goto(`/projects/${fixture.project.id}`);
  await page.locator('#open-generations').click();
  await expect(page.locator('#generation-status')).toContainText('unsupported paths');
  await page.locator('.generation-evidence summary').click();
  await expect(page.locator('#generation-evidence')).toContainText('Cargo.toml');
  await expect(page.locator('#generation-evidence')).toContainText('<script>window.rejectedOutputExecuted=true</script>');
  expect(await page.evaluate(()=>window.rejectedOutputExecuted)).toBeUndefined();
  expect(await page.locator('#generation-evidence script').count()).toBe(0);
  await expect(page.locator('#generation-review')).toBeDisabled();
  await expect(page.locator('#generation-download-tar')).toBeDisabled();
  expect((await(await request.get(fixture.base+'/workspace')).json()).files).toEqual(fixture.saved.files);
});

test('compiler and implementation repair attempts remain inspectable as literal source and diagnostics',async({page,request})=>{
  const fixture=await reviewedProject(request);
  const job={id:'2f4ba43b-8d48-416f-84d6-34627d5b6bd9',status:'failed',created_at:1,generator:'rust-harm-v1',error:'generation_compile',revision:fixture.saved.revision,artifact_hash:'compile-failed',reviewed_at:null};
  const planning_attempts=[{plan:{files:{'tests/acceptance.rs':'// original assertion <script>window.attemptExecuted=true</script>'}},execution:{error:'generation_compile',build:{stderr:'error[E0106]: missing lifetime specifier'}}}];
  await page.route('**/generations',route=>route.fulfill({status:200,contentType:'application/json',body:JSON.stringify({generations:[job]})}));
  await page.route(`**/generations/${job.id}/bundle`,route=>route.fulfill({status:200,contentType:'application/json',body:JSON.stringify({...job,source:{},plan:null,red:null,implementation:null,green:null,planning_attempts,implementation_attempts:[{implementation:{files:{'src/lib.rs':'// source after retry'}},execution:{error:'generation_phase'}}]})}));
  await page.goto(`/projects/${fixture.project.id}`);
  await page.locator('#open-generations').click();
  await page.locator('.generation-evidence summary').click();
  await expect(page.locator('#generation-evidence')).toContainText('missing lifetime specifier');
  await expect(page.locator('#generation-evidence')).toContainText('source after retry');
  await expect(page.locator('#generation-evidence')).toContainText('original assertion <script>window.attemptExecuted=true</script>');
  expect(await page.evaluate(()=>window.attemptExecuted)).toBeUndefined();
  await expect(page.locator('#generation-review')).toBeDisabled();
  await expect(page.locator('#generation-download-tar')).toBeDisabled();
});

test('generator profiles preserve explicit selection and submit the selected contract',async({page,request})=>{
  test.setTimeout(90000);
  const fixture=await reviewedProject(request);
  const rust={id:'rust-harm-v1',name:{en:'Rust/HARM',ja:'Rust/HARM'},description:{en:'Rust application',ja:'Rust アプリ'},language:'Rust',toolchain:'1.100.1',frameworks:['Axum','Maud','HTMX']};
  const alternate={id:'sample-v1',name:{en:'Sample generator',ja:'サンプル生成'},description:{en:'<img src=x onerror=alert(1)>',ja:'別の生成方式'},language:'Sample',toolchain:'1',frameworks:[]};
  let profiles=[rust,alternate],submitted;
  await page.route('**/api/projects/*/tools/call',async route=>{
    if(route.request().postDataJSON()?.name==='generation_profiles')await route.fulfill({json:{profiles}});
    else await route.fallback();
  });
  await page.route('**/api/projects/*/generations',async route=>{
    if(route.request().method()==='POST'){submitted=route.request().postDataJSON();await route.fulfill({status:422,json:{error:'generation_runtime_unavailable',detail:'Test runtime unavailable'}});}
    else await route.fallback();
  });
  await page.goto(`/projects/${fixture.project.id}`);
  await page.locator('#open-generations').click();
  await expect(page.locator('#generation-profile')).toHaveValue(rust.id);
  await page.locator('#generation-profile').focus();
  await page.keyboard.press('s');await page.keyboard.press('Tab');
  await expect(page.locator('#generation-profile')).toHaveValue(alternate.id);
  await page.evaluate(()=>window.sysgraf.call('browser_generation_profile',{id:'rust-harm-v1'}));
  await page.evaluate(()=>window.sysgraf.call('browser_generation_profile',{id:'sample-v1'}));
  const invalid=await page.evaluate(async()=>{try{await window.sysgraf.call('browser_generation_profile',{id:'missing'});return false;}catch{return true;}});
  expect(invalid).toBe(true);
  const state=await page.evaluate(()=>window.sysgraf.call('browser_generation_state',{}));
  expect(state.profile).toBe(alternate.id);expect(state.profiles).toEqual(profiles);
  await expect(page.locator('#generation-profile')).toHaveValue(alternate.id);
  await expect(page.locator('#generation-profile-details')).toContainText(alternate.description.en);
  await expect(page.locator('#generation-profile-details img')).toHaveCount(0);
  await page.locator('#generation-generate').click();
  await expect.poll(()=>submitted).toEqual({generator:alternate.id,specification:fixture.spec.id,artifact_hash:fixture.spec.artifact_hash});
  await page.reload();await page.locator('#open-generations').click();
  await expect(page.locator('#generation-profile')).toHaveValue(alternate.id);
  for(const mode of ['en','ja','en-ja','ja-en']){
    await page.keyboard.press('Escape');await page.locator('#locale').selectOption(mode);await page.locator('#open-generations').click();
    expect(await page.locator('#generation-profile-details .spec-columns').first().locator('[lang]').evaluateAll(nodes=>nodes.map(node=>node.lang))).toEqual(mode.split('-'));
  }
  await page.setViewportSize({width:390,height:844});
  expect((await page.locator('#generation-profile').boundingBox()).height).toBeGreaterThanOrEqual(44);
  expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
  expect((await new AxeBuilder({page}).include('#generations-dialog').withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
  profiles=[rust];
  await page.keyboard.press('Escape');await page.locator('#open-generations').click();
  await expect(page.locator('#generation-profile')).toHaveValue('');
  await expect(page.locator('#generation-generate')).toBeDisabled();
  profiles=[];
  await page.keyboard.press('Escape');await page.locator('#open-generations').click();
  await expect(page.locator('#generation-profile')).toBeDisabled();
  await expect(page.locator('#generation-generate')).toBeDisabled();
});
