import {test,expect} from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import {readFile} from 'node:fs/promises';

async function project(request,name='Specification example') {
  const created=await (await request.post('/api/projects',{data:{name}})).json();
  const base=`/api/projects/${created.id}`;
  const initial=await (await request.get(base+'/workspace')).json();
  const example=await (await request.get('/api/workspace')).json();
  const changes=Object.fromEntries(Object.entries(example.files).filter(([file])=>file!=='schema.k'));
  const saved=await (await request.post(base+'/changes/save',{data:{revision:initial.revision,changes}})).json();
  return {id:created.id,base,saved};
}

test('generates, reviews and downloads a persistent specification with captured source evidence',async({page,request})=>{
  const fixture=await project(request);
  await page.goto(`/projects/${fixture.id}`);
  await page.locator('#open-specifications').click();
  const dialog=page.locator('#specifications-dialog');
  await expect(dialog).toBeVisible();
  await page.locator('#spec-generate').click();
  await expect(page.locator('#spec-status')).toContainText('Unreviewed draft');
  await expect(page.locator('#spec-sections')).toContainText('Specification details');
  await expect(page.locator('#spec-summaries')).toContainText('Specification details');
  await expect(page.locator('#spec-sections')).toContainText('Requirements');
  expect(await page.locator('#spec-sections script, #spec-sections img').count()).toBe(0);
  const before=await (await request.get(fixture.base+'/workspace')).json();
  expect(before.files).toEqual(fixture.saved.files);
  await page.locator('#spec-sections [data-source]').first().click();
  await expect(page.locator('#spec-evidence')).not.toBeEmpty();
  await page.locator('#spec-review').click();
  await expect(page.locator('#spec-status')).toContainText('Reviewed');
  const downloading=page.waitForEvent('download');
  await page.locator('#spec-download-markdown').click();
  const download=await downloading;
  const markdown=await readFile(await download.path(),'utf8');
  expect(markdown).toContain(fixture.saved.revision);
  expect(markdown).toContain('Captured evidence');
  expect(markdown).toContain('Reviewed');
  await page.reload();
  await page.locator('#open-specifications').click();
  await expect(page.locator('#spec-status')).toContainText('Reviewed');
  const jsonDownload=page.waitForEvent('download');
  await page.locator('#spec-download-json').click();
  const bundle=JSON.parse(await readFile(await (await jsonDownload).path(),'utf8'));
  expect(bundle.source.files).toEqual(fixture.saved.files);
  expect(bundle.status).toBe('reviewed');
  await page.locator('#close-specifications').click();
  await expect(page.locator('#open-specifications')).toBeFocused();
});

test('specification review supports bilingual touch layouts, keyboard and captured historical revisions',async({page,request})=>{
  const fixture=await project(request);
  await page.setViewportSize({width:390,height:844});
  await page.goto(`/projects/${fixture.id}`);
  await page.locator('#locale').selectOption('ja-en');
  await page.locator('#open-specifications').click();
  await page.locator('#spec-generate').click();
  await expect(page.locator('#spec-status')).toContainText('未レビューの草案');
  await expect(page.locator('#spec-sections .spec-columns').first().locator('[lang]').first()).toHaveAttribute('lang','ja');
  await expect(page.locator('#spec-sections .spec-columns').first()).toContainText('仕様の詳細');
  const size=await page.locator('#spec-review').boundingBox();expect(size.height).toBeGreaterThanOrEqual(44);
  expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
  expect((await new AxeBuilder({page}).include('#specifications-dialog').withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
  await page.keyboard.press('Escape');
  await page.locator('#locale').selectOption('en-ja');
  const changed=fixture.saved.files['identity.k']+'\n# later source revision';
  await request.post(fixture.base+'/save',{data:{file:'identity.k',source:changed,revision:fixture.saved.revision}});
  await page.reload();
  await page.locator('#open-specifications').click();
  await expect(page.locator('#spec-notice')).toContainText('earlier saved revision');
  await expect(page.locator('#spec-sections .spec-columns').first().locator('[lang]').first()).toHaveAttribute('lang','en');
});

test('specification generation protects unsaved drafts and reports provider failures',async({page,request})=>{
  const fixture=await project(request);
  await page.goto(`/projects/${fixture.id}`);
  await page.waitForFunction(()=>Boolean(window.sysgraf));
  await page.evaluate(()=>window.sysgraf.call('browser_draft_set',{file:'identity.k',source:'model: Project {}\n# unsaved'}));
  await page.locator('#open-specifications').click();
  await expect(page.locator('#spec-generate')).toBeDisabled();
  await expect(page.locator('#spec-notice')).toContainText('unsaved');
  await page.locator('#close-specifications').click();
  await page.evaluate(()=>window.sysgraf.call('browser_draft_discard',{file:'identity.k'}));
  await page.route('**/specifications',async route=>{
    if(route.request().method()==='POST')await route.fulfill({status:422,contentType:'application/json',body:JSON.stringify({error:'codex_unavailable'})});else await route.continue();
  });
  await page.locator('#open-specifications').click();
  await page.locator('#spec-generate').click();
  await expect(page.locator('#spec-status')).toContainText('Codex');
  await expect(page.locator('#spec-generate')).toBeEnabled();
  expect((await (await request.get(fixture.base+'/workspace')).json()).files).toEqual(fixture.saved.files);
});

test('browser agents use the same specification panel, review and download controls',async({page,request})=>{
  const fixture=await project(request);
  await page.goto(`/projects/${fixture.id}`);
  await page.waitForFunction(()=>Boolean(window.sysgraf));
  const call=(name,args={})=>page.evaluate(({name,args})=>window.sysgraf.call(name,args),{name,args});
  await call('browser_specifications_open');
  await call('browser_specification_generate');
  await expect(page.locator('#spec-status')).toContainText('Unreviewed draft');
  const state=await call('browser_specification_state');
  expect(state.open).toBe(true);expect(state.selected).toBeTruthy();
  expect(state.sections.length).toBeGreaterThan(0);
  expect(state.visibleSections).toBe(state.sections.length);
  const reference=state.sources[0];
  await call('browser_specification_evidence',{value:JSON.stringify([reference.kind,reference.id])});
  await expect(page.locator('#spec-evidence-panel')).toHaveAttribute('open','');
  await call('browser_specification_review');
  await expect(page.locator('#spec-status')).toContainText('Reviewed');
  const downloading=page.waitForEvent('download');
  await call('browser_specification_download',{value:'json'});
  expect((await downloading).suggestedFilename()).toMatch(/specification-.*\.json/);
  await call('browser_specifications_close');
  await expect(page.locator('#specifications-dialog')).not.toBeVisible();
  await call('browser_specifications_open');
  await call('browser_specification_select',{id:state.selected});
  await expect(page.locator('#spec-status')).toContainText('Reviewed');
  expect((await call('specification_get',{id:state.selected})).reviewed_at).toBeGreaterThan(0);
});

test('specification cards have readable spacing, language dividers and reachable touch actions',async({page,request})=>{
  const fixture=await project(request);
  await page.goto(`/projects/${fixture.id}`);
  await page.locator('#locale').selectOption('en-ja');
  await page.locator('#open-specifications').click();
  await page.locator('#spec-generate').click();
  await expect(page.locator('#spec-status')).toContainText('Unreviewed draft');
  const panel=await page.locator('#specifications-dialog').boundingBox();
  const intro=await page.locator('.spec-intro').boundingBox();
  expect(intro.x-panel.x).toBeGreaterThanOrEqual(20);
  expect(await page.locator('.spec-section').first().evaluate(el=>parseFloat(getComputedStyle(el).borderTopWidth))).toBeGreaterThan(0);
  expect(await page.locator('.spec-section .spec-columns > span + span').first().evaluate(el=>parseFloat(getComputedStyle(el).borderInlineStartWidth))).toBeGreaterThan(0);
  for(const viewport of [{width:1440,height:1000},{width:390,height:844}]) {
    await page.setViewportSize(viewport);
    for(const id of ['spec-generate','spec-review','spec-download-markdown','close-specifications'])expect((await page.locator('#'+id).boundingBox()).height).toBeGreaterThanOrEqual(44);
    await expect(page.locator('#spec-review')).toBeInViewport();
  }
});

test('polling preserves citation focus and does not download unchanged captured bundles',async({page,request})=>{
  const fixture=await project(request);
  await page.goto(`/projects/${fixture.id}`);
  await page.locator('#open-specifications').click();
  await page.locator('#spec-generate').click();
  await expect(page.locator('#spec-status')).toContainText('Unreviewed draft');
  await page.locator('#close-specifications').click();
  const jobs=await (await request.get(fixture.base+'/specifications')).json();
  const pending={...jobs.specifications[0],id:'a41ad781-262d-43dd-9502-119e5fa7c541',status:'generating',artifact_hash:'pending',created_at:jobs.specifications[0].created_at+1};
  let polls=0,bundles=0;
  await page.route('**/specifications',async route=>{
    if(route.request().method()==='GET'){
      polls++;await route.fulfill({contentType:'application/json',body:JSON.stringify({specifications:[...jobs.specifications,pending]})});
    }else await route.continue();
  });
  await page.route('**/specifications/*/bundle',async route=>{bundles++;await route.continue();});
  await page.locator('#open-specifications').click();
  const citation=page.locator('#spec-sections [data-source]').first();
  await citation.focus();
  await expect.poll(()=>polls).toBeGreaterThanOrEqual(3);
  await expect(citation).toBeFocused();
  expect(bundles).toBe(0);
});

test('showing more specification sections moves keyboard focus to the newly revealed content',async({page,request})=>{
  const fixture=await project(request);
  const edited=await request.post(fixture.base+'/edits/save',{data:{revision:fixture.saved.revision,edits:[{path:['name','en'],value:'Specification pagination fixture'}]}});
  expect(edited.ok(),await edited.text()).toBe(true);
  await page.goto(`/projects/${fixture.id}`);
  await page.locator('#open-specifications').click();
  await page.locator('#spec-generate').click();
  await expect(page.locator('#spec-status')).toContainText('Unreviewed draft');
  await expect(page.locator('#spec-sections article')).toHaveCount(30);
  await page.locator('#spec-more').focus();
  await page.keyboard.press('Enter');
  await expect(page.locator('#spec-sections article')).toHaveCount(35);
  await expect(page.locator('#spec-sections article').nth(30).locator('h3')).toBeFocused();
  await expect(page.locator('#spec-sections article').nth(30).locator('h3')).toBeInViewport();
  await expect(page.locator('#spec-more')).toBeHidden();
});
