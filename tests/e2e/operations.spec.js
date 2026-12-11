import {test,expect} from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';

test('validation cancellation stays reachable inside the source dialog and retains keyboard focus',async({page})=>{
  await page.goto('/workspace');await page.waitForFunction(()=>Boolean(window.sysgraf));
  let phase='queued';
  await page.route('**/api/projects/demo/tools/call',async route=>{
    const input=route.request().postDataJSON();
    if(input.name==='operation_start'&&input.arguments.tool.endsWith('_preview'))return route.fulfill({json:{id:'modal-validation',tool:input.arguments.tool,status:'queued',can_cancel:true}});
    if(input.arguments.id==='modal-validation'){
      if(input.name==='operation_cancel')phase='cancelled';
      return route.fulfill({json:{id:'modal-validation',tool:'model_changes_preview',status:phase,can_cancel:phase!=='cancelled'}});
    }
    await route.continue();
  });
  await page.locator('#open-source').click();
  await page.locator('#kcl-editor').fill((await page.locator('#kcl-editor').inputValue())+'\n# cancellation fixture');
  await page.locator('#validate-source').click();
  const row=page.locator('#source-dialog #model-operations [data-operation-id="modal-validation"]');
  await expect(row).toBeVisible();
  const dialog=await page.locator('#source-dialog').boundingBox();
  const notice=await page.locator('#source-dialog #model-operations').boundingBox();
  expect(notice.x).toBeGreaterThanOrEqual(dialog.x);
  expect(notice.x+notice.width).toBeLessThanOrEqual(dialog.x+dialog.width);
  const cancel=row.getByRole('button',{name:'Cancel',exact:true});
  await cancel.focus();phase='running';
  await expect(row).toContainText('Working in the background');
  expect(await page.evaluate(async()=>{try{await window.sysgraf.call('browser_operation_dismiss',{id:'modal-validation'});return false;}catch{return true;}})).toBe(true);
  await expect(cancel).toBeFocused();
  await page.keyboard.press('Enter');
  await expect(row).toContainText('Cancelled');
  await expect(page.locator('#validate-source')).toBeEnabled();
});

test('WebMCP model calls use one project-scoped background operation',async({page,request})=>{
  const snapshot=await(await request.get('/api/workspace')).json();
  await page.goto('/workspace');await page.waitForFunction(()=>Boolean(window.sysgraf));
  const submitted=[];
  await page.route('**/api/projects/demo/tools/call',async route=>{
    submitted.push(route.request().postDataJSON());await route.continue();
  });
  const result=await page.evaluate(()=>window.sysgraf.call('workspace_get',{project:'demo'}));
  expect(result.revision).toBe(snapshot.revision);
  const starts=submitted.filter(input=>input.name==='operation_start');
  expect(starts).toHaveLength(1);
  expect(starts[0].arguments).toEqual({project:'demo',tool:'workspace_get',arguments:{}});
  expect(submitted.some(input=>input.name==='workspace_get')).toBe(false);
});

test('background validation keeps the cached model visible and can be cancelled',async({page,request})=>{
  const snapshot=await(await request.get('/api/workspace')).json();
  await page.addInitScript(value=>localStorage.setItem('sysgraf.project.demo.snapshot',JSON.stringify(value)),snapshot);
  let cancelled=false,starts=0;
  await page.route('**/api/projects/demo/tools/call',async route=>{
    const input=route.request().postDataJSON();
    if(input.name==='operation_start'&&input.arguments.tool==='workspace_get'){
      starts++;return route.fulfill({json:{id:'pending-model',tool:'workspace_get',status:'queued',can_cancel:true}});
    }
    if(input.name==='operation_get')return route.fulfill({json:{id:'pending-model',tool:'workspace_get',status:cancelled?'cancelled':'running',can_cancel:!cancelled}});
    if(input.name==='operation_cancel'){cancelled=true;return route.fulfill({json:{id:'pending-model',tool:'workspace_get',status:'cancelled',can_cancel:false}});}
    if(input.name==='operation_list')return route.fulfill({json:{operations:[]}});
    await route.continue();
  });
  await page.goto('/workspace');
  await expect(page.locator('#model-operations')).toBeVisible();
  await expect(page.locator('#workspace-name')).toHaveText(snapshot.model.name.en);
  await expect(page.locator('#model-operations')).toContainText('Validating model');
  const notice=await page.locator('#model-operations').boundingBox();
  const canvas=await page.locator('#canvas').boundingBox();
  expect(notice.y+notice.height).toBeLessThanOrEqual(canvas.y);
  for(const locale of ['ja','en-ja','ja-en','en']) {
    await page.locator('#locale').selectOption(locale);
    const japanese=locale.startsWith('ja');
    await expect(page.locator('#model-operations')).toContainText(japanese?'モデルを検証中':'Validating model');
    await expect(page.locator('#model-operations').getByRole('button',{name:japanese?'キャンセル':'Cancel',exact:true})).toBeVisible();
  }
  await page.setViewportSize({width:390,height:844});
  const cancel=page.locator('#model-operations button').filter({hasText:'Cancel'});
  await expect(cancel).toBeInViewport();
  expect((await cancel.boundingBox()).height).toBeGreaterThanOrEqual(44);
  await cancel.click();
  await expect(page.locator('#model-operations')).toContainText('Cancelled');
  expect(starts).toBe(1);
  expect(cancelled).toBe(true);
  expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
});

test('automation can inspect and dismiss completed notices without deleting operation results',async({page,request})=>{
  await page.goto('/workspace');await page.waitForFunction(()=>Boolean(window.sysgraf));
  const row=page.locator('#model-operations [data-operation-id]').last();
  await expect(row).toContainText('Completed');
  const id=await row.getAttribute('data-operation-id');
  const state=await page.evaluate(()=>window.sysgraf.call('browser_state'));
  expect(state.operations).toEqual(expect.arrayContaining([expect.objectContaining({id,status:'succeeded'})]));
  await page.evaluate(id=>window.sysgraf.call('browser_operation_dismiss',{id}),id);
  await expect(page.locator(`#model-operations [data-operation-id="${id}"]`)).toHaveCount(0);
  expect((await page.evaluate(()=>window.sysgraf.call('browser_state'))).operations.some(record=>record.id===id)).toBe(false);
  const result=await(await request.post('/api/projects/demo/tools/call',{data:{name:'operation_get',arguments:{id}}})).json();
  expect(result.status).toBe('succeeded');
  expect(result.result.revision).toBeTruthy();
  expect(await page.evaluate(async id=>{try{await window.sysgraf.call('browser_operation_dismiss',{id});return false;}catch{return true;}},id)).toBe(true);
});

test('completed mobile operation notices leave space for the model and retain touch controls',async({page})=>{
  await page.setViewportSize({width:390,height:844});
  await page.goto('/workspace');await page.waitForFunction(()=>Boolean(window.sysgraf));
  const panel=page.locator('#model-operations');
  await expect(panel.locator('[role=status]')).toHaveText('Completed');
  for(const locale of ['en','ja','en-ja','ja-en']){
    await page.locator('#locale').selectOption(locale);
    const box=await panel.boundingBox();
    expect(box.height,'one completed notice fits beside its touch-sized dismissal control').toBeLessThanOrEqual(56);
    const dismiss=panel.getByRole('button');
    expect((await dismiss.boundingBox()).height).toBeGreaterThanOrEqual(44);
    await expect(panel).toContainText(locale.startsWith('ja')?'完了':'Completed');
    expect(await panel.locator('[role=status]').evaluate(el=>el.scrollHeight<=el.clientHeight)).toBe(true);
  }
  expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
});

test('repeated completed model loads replace their notice without losing results or keyboard focus',async({page,request})=>{
  await page.setViewportSize({width:390,height:844});
  await page.goto('/workspace');await page.waitForFunction(()=>Boolean(window.sysgraf));
  const panel=page.locator('#model-operations');
  await expect(panel.locator('[role=status]')).toHaveText('Completed');
  const original=await panel.locator('[data-operation-id]').getAttribute('data-operation-id');
  let phase='running';
  await page.route('**/api/projects/demo/tools/call',async route=>{
    if(route.request().postDataJSON().name==='operation_list')return route.fulfill({json:{operations:[{id:'follow-up-load',tool:'workspace_get',status:phase,can_cancel:phase==='running'}]}});
    await route.continue();
  });
  const latest=panel.locator('[data-operation-id="follow-up-load"]');
  await expect(latest).toContainText('Working in the background');
  await panel.locator(`[data-operation-id="${original}"] button`).focus();
  phase='succeeded';
  await expect(latest).toContainText('Completed');
  await expect(panel.locator('[data-operation-id]')).toHaveCount(1);
  await expect(panel).toBeFocused();
  for(const locale of ['en','ja','en-ja','ja-en']){
    await page.locator('#locale').selectOption(locale);
    expect((await panel.boundingBox()).height).toBeLessThanOrEqual(56);
    expect((await latest.getByRole('button').boundingBox()).height).toBeGreaterThanOrEqual(44);
  }
  const state=await page.evaluate(()=>window.sysgraf.call('browser_state'));
  expect(state.operations.map(record=>record.id)).toEqual(['follow-up-load']);
  const saved=await(await request.post('/api/projects/demo/tools/call',{data:{name:'operation_get',arguments:{id:original}}})).json();
  expect(saved.status).toBe('succeeded');expect(saved.result.revision).toBeTruthy();
  expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
});
