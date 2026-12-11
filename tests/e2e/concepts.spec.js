import {test,expect} from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';

async function seed(request){
  const original=await (await request.get('/api/workspace')).json();
  const project=await (await request.post('/api/projects',{data:{name:'Concept form'}})).json();
  const base=`/api/projects/${project.id}`;
  const empty=await (await request.get(base+'/workspace')).json();
  const changes=Object.fromEntries(Object.entries(original.files).filter(([file])=>file!=='schema.k'));
  const saved=await request.post(base+'/changes/save',{data:{revision:empty.revision,changes}});
  expect(saved.ok(),await saved.text()).toBe(true);
  return project;
}

test('concept creation through WebMCP refreshes every projection and persists',async({page,request})=>{
  const original=await (await request.get('/api/workspace')).json();
  const project=await (await request.post('/api/projects',{data:{name:'Concept authoring'}})).json();
  const base=`/api/projects/${project.id}`;
  const empty=await (await request.get(base+'/workspace')).json();
  const changes=Object.fromEntries(Object.entries(original.files).filter(([file])=>file!=='schema.k'));
  const seed=await request.post(base+'/changes/save',{data:{revision:empty.revision,changes}});
  expect(seed.ok(),await seed.text()).toBe(true);
  await page.goto(`/projects/${project.id}`);
  await page.waitForFunction(()=>Boolean(window.sysgraf));
  const before=await page.evaluate(()=>window.sysgraf.call('workspace_get'));
  const node={...before.model.nodes.authenticate,kind:'command',intent:'',name:{en:'Verify passkey',ja:'パスキーを検証'}};
  const input={revision:before.revision,id:'verify_passkey',file:'passkeys.k',node,links:{}};
  const preview=await page.evaluate(args=>window.sysgraf.call('concept_create_preview',args),input);
  expect(preview.model.nodes.verify_passkey).toEqual(node);
  await expect(page.locator('.graph-node[data-id="verify_passkey"]')).toHaveCount(0);
  await page.evaluate(args=>window.sysgraf.call('concept_create_save',args),input);
  await expect(page.locator('.graph-node[data-id="verify_passkey"]')).toHaveCount(1);
  for(const view of ['list','swimlane','tree','cards','graph']){
    await page.evaluate(value=>window.sysgraf.call('browser_view',{value}),view);
    const state=await page.evaluate(()=>window.sysgraf.call('browser_state'));
    expect(state).toBeTruthy();
    await expect(page.getByText('Verify passkey',{exact:true}).first()).toBeVisible();
  }
  await page.reload();
  await expect(page.locator('.graph-node[data-id="verify_passkey"]')).toHaveCount(1);
  const after=await (await request.get(base+'/workspace')).json();
  for(const [file,source] of Object.entries(before.files))expect(after.files[file]).toBe(source);
});

test('touch-friendly concept form reviews bilingual content before saving',async({page,request})=>{
  const project=await seed(request);
  await page.goto(`/projects/${project.id}`);
  await page.waitForFunction(()=>Boolean(window.sysgraf));
  await expect(page.getByRole('button',{name:'Add concept',exact:true})).toBeVisible();
  await page.getByRole('button',{name:'Add concept',exact:true}).click();
  const dialog=page.locator('#model-edit-dialog');
  await expect(dialog.getByRole('heading',{name:'Add concept',exact:true})).toBeVisible();
  await dialog.getByLabel('Name · English',{exact:true}).fill('New policy');
  await dialog.getByLabel('Name · 日本語',{exact:true}).fill('新しいポリシー');
  await dialog.getByLabel('Concept type',{exact:true}).selectOption('policy');
  await dialog.getByRole('button',{name:'Validate changes',exact:true}).click();
  await expect(dialog.locator('#model-edit-status')).toContainText('Ready to save');
  await dialog.getByRole('button',{name:'Create concept',exact:true}).click();
  await expect(dialog).not.toBeVisible();
  await expect(page.getByText('New policy',{exact:true}).first()).toBeVisible();
});


test('browser agents create subscribed handlers in bilingual mobile forms',async({page,request})=>{
  const project=await seed(request);
  await page.setViewportSize({width:390,height:844});
  await page.goto(`/projects/${project.id}`);
  await page.waitForFunction(()=>Boolean(window.sysgraf));
  const before=await page.evaluate(()=>window.sysgraf.call('workspace_get'));
  const intent=Object.keys(before.model.nodes).find(id=>before.model.nodes[id].kind==='intent');
  await page.evaluate(value=>window.sysgraf.call('browser_intent',{value}),intent);
  for(const locale of ['en','ja','en-ja','ja-en']){
    await page.evaluate(value=>window.sysgraf.call('browser_locale',{value}),locale);
    let form=await page.evaluate(()=>window.sysgraf.call('browser_concept_create_open'));
    expect(form.fields.find(f=>f.path[0]==='intent').value).toBe(intent);
    expect(form.fields.find(f=>f.path[0]==='context').value).toBe(before.model.nodes[intent].context);
    const set=async(path,value)=>{
      const field=form.fields.find(f=>JSON.stringify(f.path)===JSON.stringify(path));expect(field).toBeTruthy();
      form=await page.evaluate(args=>window.sysgraf.call('browser_card_edit_set',args),{id:field.id,value});
    };
    await set(['kind'],'event_handler');
    await set(['name','en'],'Handle reservation event');await set(['name','ja'],'予約イベントを処理');
    const event=form.fields.find(f=>f.path[0]==='subscription').options.find(o=>o.value);
    await set(['subscription'],event.value);
    await page.evaluate(()=>window.sysgraf.call('browser_card_edit_validate'));
    await expect(page.locator('#model-edit-save')).toBeEnabled();
    const a11y=await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze();expect(a11y.violations).toEqual([]);
    expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(391);
    const columns=await page.locator('#model-edit-values .model-edit-languages').first().locator('[data-lang]').evaluateAll(items=>items.map(x=>x.dataset.lang));
    expect(columns).toEqual(locale.startsWith('ja')?['ja','en']:['en','ja']);
    if(locale==='en-ja'){
      while(await page.locator('#model-edit-dialog .model-operation button').count())await page.locator('#model-edit-dialog .model-operation button').first().click();
      await page.locator('#model-edit-dialog').screenshot({path:'docs/screenshots/concept-authoring.png'});
    }
    await page.evaluate(()=>window.sysgraf.call('browser_card_edit_close'));
    await expect(page.locator('#add-concept')).toBeFocused();
  }
  expect((await page.evaluate(()=>window.sysgraf.call('workspace_get'))).revision).toBe(before.revision);
});
