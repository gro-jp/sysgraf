import {test,expect} from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import {readFile} from 'node:fs/promises';

async function project(request){
  const created=await (await request.post('/api/projects',{data:{name:'Relationship workshop'}})).json();
  const base=`/api/projects/${created.id}`;
  const before=await (await request.get(base+'/workspace')).json();
  const source=await readFile(new URL('../../docs/examples/event-modeling.k',import.meta.url),'utf8');
  const saved=await request.post(base+'/save',{data:{file:'workspace.k',source,revision:before.revision}});
  expect(saved.ok(),await saved.text()).toBe(true);
  return {base,id:created.id};
}

test('creates and removes a relationship through reviewed source without changing its concepts',async({page,request})=>{
  const p=await project(request);const before=await (await request.get(p.base+'/workspace')).json();
  await page.goto(`/projects/${p.id}`);await page.waitForFunction(()=>Boolean(window.sysgraf));
  await page.locator('.graph-node[data-id="task_form"]').click();
  await page.getByRole('button',{name:'Add relationship',exact:true}).click();
  const dialog=page.locator('#model-edit-dialog');
  await expect(dialog).toBeVisible();
  const form=await page.evaluate(()=>window.sysgraf.call('browser_card_edit_state'));
  expect(form.open).toBe(true);expect(form.target.kind).toBe('link_create');
  const id=form.target.id;expect(id).toMatch(/^link_[0-9a-f]{32}$/);
  await dialog.getByLabel('To element',{exact:true}).selectOption('add_task');
  await dialog.getByLabel('Relationship label · English',{exact:true}).fill('<img src=x onerror=alert(1)>');
  await dialog.getByLabel('Relationship label · 日本語',{exact:true}).fill('新しい関係');
  await dialog.getByRole('button',{name:'Validate changes',exact:true}).click();
  await expect(dialog.locator('#model-edit-status')).toContainText('Ready to save');
  expect((await (await request.get(p.base+'/workspace')).json()).revision).toBe(before.revision);
  await dialog.getByRole('button',{name:'Create relationship',exact:true}).click();
  await expect(dialog).not.toBeVisible();await expect(page.locator('#add-relationship')).toBeFocused();
  const created=await (await request.get(p.base+'/workspace')).json();
  expect(created.model.links[id].label.ja).toBe('新しい関係');expect(created.model.nodes).toEqual(before.model.nodes);
  await expect(page.locator('#graph-world .link-path')).toHaveCount(Object.keys(before.model.links).length+1);
  await expect(page.locator('#detail-content img')).toHaveCount(0);
  await expect(page.locator('#detail-content')).toContainText('<img src=x onerror=alert(1)>');
  await page.reload();await page.waitForFunction(()=>Boolean(window.sysgraf));
  await page.evaluate(()=>window.sysgraf.call('browser_select',{value:'task_form'}));
  await page.locator(`[data-remove-link="${id}"]`).click();
  await dialog.getByRole('button',{name:'Review removal',exact:true}).click();
  await expect(dialog.locator('#model-edit-save')).toBeEnabled();
  expect((await (await request.get(p.base+'/workspace')).json()).model.links[id]).toBeTruthy();
  await dialog.getByRole('button',{name:'Remove relationship',exact:true}).click();
  await expect(dialog).not.toBeVisible();await expect(page.locator('#add-relationship')).toBeFocused();
  const removed=await (await request.get(p.base+'/workspace')).json();
  expect(removed.model).toEqual(before.model);expect(removed.files['workspace.k']).toBe(before.files['workspace.k']);
});

test('relationship forms and native tools share accessible bilingual touch interactions',async({page,request,baseURL})=>{
  test.setTimeout(60000);
  const p=await project(request);await page.setViewportSize({width:390,height:844});
  await page.goto(`/projects/${p.id}`);await page.waitForFunction(()=>Boolean(window.sysgraf));
  for(const locale of ['en','ja','en-ja','ja-en']){
    await page.evaluate(value=>window.sysgraf.call('browser_locale',{value}),locale);
    await page.evaluate(()=>window.sysgraf.call('browser_relationship_create_open',{value:'task_form'}));
    const form=await page.evaluate(()=>window.sysgraf.call('browser_card_edit_state'));
    expect(form.target.kind).toBe('link_create');
    expect(form.fields.find(f=>f.path.join('/')==='to').options.some(o=>o.value==='add_task')).toBe(true);
    const columns=page.locator('#model-edit-dialog .model-edit-languages>[data-lang]');
    expect(await columns.evaluateAll(items=>items.map(item=>item.dataset.lang))).toEqual(locale.startsWith('ja')?['ja','en']:['en','ja']);
    expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
    expect(await page.locator('#model-edit-dialog').evaluate(el=>el.scrollWidth<=el.clientWidth+1)).toBe(true);
    if(locale==='ja-en')await page.locator('#model-edit-dialog').screenshot({path:'/tmp/sysgraf-relationship-create-touch.png'});
    await page.keyboard.press('Escape');await expect(page.locator('#add-relationship')).toBeFocused();
  }
  const before=await page.evaluate(()=>window.sysgraf.call('workspace_get'));
  const input={revision:before.revision,id:'native_link',file:'relationships.k',from:'task_form',to:'add_task',label:{en:'Native tool',ja:'ネイティブツール'}};
  await page.evaluate(args=>window.sysgraf.call('relationship_create_preview',args),input);
  expect((await (await request.get(p.base+'/workspace')).json()).revision).toBe(before.revision);
  await page.evaluate(args=>window.sysgraf.call('relationship_create_save',args),input);
  await expect(page.locator('#graph-world .link-path')).toHaveCount(Object.keys(before.model.links).length+1);
  await page.evaluate(()=>window.sysgraf.call('browser_relationship_remove_open',{value:'native_link'}));
  await page.evaluate(()=>window.sysgraf.call('browser_card_edit_validate'));
  await page.evaluate(()=>window.sysgraf.call('browser_card_edit_save'));
  expect((await (await request.get(p.base+'/workspace')).json()).model).toEqual(before.model);
  const {execFile}=await import('node:child_process');const {promisify}=await import('node:util');
  const current=await (await request.get(p.base+'/workspace')).json();
  const {stdout}=await promisify(execFile)('./target/debug/sgf',['--url',baseURL,'--project',p.id,'relationship_create_preview','--json',JSON.stringify({...input,revision:current.revision})]);
  expect(JSON.parse(stdout).model.links.native_link.label.en).toBe('Native tool');
  expect((await (await request.get(p.base+'/workspace')).json()).revision).toBe(current.revision);
});


test('relationship review invalidates on changes and a stale save retains the proposed label',async({page,request})=>{
  const p=await project(request);
  await page.goto(`/projects/${p.id}`);await page.waitForFunction(()=>Boolean(window.sysgraf));
  await page.evaluate(()=>window.sysgraf.call('browser_relationship_create_open',{value:'task_form'}));
  const dialog=page.locator('#model-edit-dialog');
  const label=dialog.getByLabel('Relationship label · English',{exact:true});
  await label.fill('First review');
  await page.evaluate(()=>window.sysgraf.call('browser_card_edit_validate'));
  await expect(dialog.locator('#model-edit-save')).toBeEnabled();
  await label.fill('Retain this proposal');
  await expect(dialog.locator('#model-edit-save')).toBeDisabled();
  await page.evaluate(()=>window.sysgraf.call('browser_card_edit_validate'));
  const before=await (await request.get(p.base+'/workspace')).json();
  const changed=await request.post(p.base+'/edits/save',{data:{revision:before.revision,edits:[{path:['name','en'],value:'Concurrent title'}]}});
  expect(changed.ok(),await changed.text()).toBe(true);
  await dialog.locator('#model-edit-save').click();
  await expect(dialog.locator('#model-edit-status')).not.toContainText('Working');
  await expect(dialog).toBeVisible();await expect(label).toHaveValue('Retain this proposal');
  const after=await (await request.get(p.base+'/workspace')).json();
  expect(after.model.links).toEqual(before.model.links);expect(after.model.name.en).toBe('Concurrent title');
});

test('removal summary follows language changes while its review remains open',async({page,request})=>{
  const p=await project(request);
  await page.goto(`/projects/${p.id}`);await page.waitForFunction(()=>Boolean(window.sysgraf));
  const before=await page.evaluate(()=>window.sysgraf.call('workspace_get'));
  const id=Object.entries(before.model.links).find(([,link])=>link.from==='task_form')[0];
  await page.evaluate(value=>window.sysgraf.call('browser_relationship_remove_open',{value}),id);
  const summary=page.locator('#model-edit-values>p').first();
  await expect(summary).toContainText('Task entry');
  await page.evaluate(()=>window.sysgraf.call('browser_locale',{value:'ja'}));
  await expect(summary).toContainText('タスク入力');
  await expect(summary).not.toContainText('Task entry');
  await page.evaluate(()=>window.sysgraf.call('browser_locale',{value:'en-ja'}));
  await expect(summary).toContainText('Task entry / タスク入力');
  await page.evaluate(()=>window.sysgraf.call('browser_card_edit_close'));
  expect((await (await request.get(p.base+'/workspace')).json()).revision).toBe(before.revision);
});
