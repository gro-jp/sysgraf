import {test,expect} from '@playwright/test';
import {readFile} from 'node:fs/promises';
import AxeBuilder from '@axe-core/playwright';
test.use({hasTouch:true});

async function fixture(request){
 const created=await request.post('/api/projects',{data:{name:'Reviewed sketch removal'}});expect(created.ok()).toBe(true);
 const project=await created.json(),base='/api/projects/'+project.id,empty=await(await request.get(base+'/workspace')).json();
 const source='# Preserve surrounding source\n'+await readFile('docs/examples/task-scenario.k','utf8');
 const saved=await request.post(base+'/changes/save',{data:{revision:empty.revision,changes:{'workspace.k':source,'notes.k':'# Preserve unrelated module\n'}}});expect(saved.ok(),await saved.text()).toBe(true);
 return {project,base,before:await saved.json()};
}

test('reviewed removal drops only an authored sketch and rejects stale publication',async({request})=>{
 test.setTimeout(60000);
 const {base,before}=await fixture(request),path=['scenarios','task_lifecycle','steps','after_finish','sketch'];
 expect(before.model.scenarios.task_lifecycle.steps.after_finish.sketch).toBeDefined();
 const input={revision:before.revision,edits:[{path,remove:true}]};
 const response=await request.post(base+'/edits/preview',{data:input});expect(response.ok(),await response.text()).toBe(true);
 const preview=await response.json(),expected=structuredClone(before.model);delete expected.scenarios.task_lifecycle.steps.after_finish.sketch;
 expect(preview.model).toEqual(expected);expect((await(await request.get(base+'/workspace')).json()).files).toEqual(before.files);
 expect(Object.keys(preview.changes)).toEqual(['workspace.k']);expect(preview.changes['workspace.k']).toContain('# Preserve surrounding source');
 const saved=await request.post(base+'/edits/save',{data:input});expect(saved.ok(),await saved.text()).toBe(true);const after=await saved.json();
 expect(after.model).toEqual(expected);expect(after.files['notes.k']).toBe(before.files['notes.k']);expect(after.files['schema.k']).toBe(before.files['schema.k']);
 expect(after.model.nodes.board.sketch).toEqual(before.model.nodes.board.sketch);expect(after.model.scenarios.task_lifecycle.steps.after_add).toEqual(before.model.scenarios.task_lifecycle.steps.after_add);
 const stale=await request.post(base+'/edits/save',{data:input});expect(stale.status()).toBe(409);
 const repeated=await request.post(base+'/edits/save',{data:{...input,revision:after.revision}});expect(repeated.ok()).toBe(false);
 expect((await(await request.get(base+'/workspace')).json()).files).toEqual(after.files);
});

test('reviewed occurrence removal restores inheritance and can be undone before review',async({page,request})=>{
 test.setTimeout(90000);
 const {project,base,before}=await fixture(request);
 await page.goto('/projects/'+project.id);await page.waitForFunction(()=>window.sysgraf);
 await page.evaluate(()=>window.sysgraf.call('browser_step_edit_open',{id:'task_lifecycle',value:'after_finish'}));
 const state=await page.evaluate(()=>window.sysgraf.call('browser_card_edit_state'));
 const title=state.fields.find(field=>field.path.slice(-3).join('/')==='sketch/title/en');expect(title).toBeTruthy();
 await page.evaluate(args=>window.sysgraf.call('browser_card_edit_set',args),{id:title.id,value:'Retain my unsaved title'});
 const remove=page.getByRole('button',{name:'Remove screen sketch',exact:true});
 await expect(remove).toBeVisible({timeout:3000});await remove.click();
 expect((await page.evaluate(()=>window.sysgraf.call('browser_card_edit_state'))).sketch.removing).toBe(true);
 await page.getByRole('button',{name:'Keep screen sketch',exact:true}).click();
 expect((await page.evaluate(()=>window.sysgraf.call('browser_card_edit_state'))).sketch.value.title.en).toBe('Retain my unsaved title');
 await page.evaluate(()=>window.sysgraf.call('browser_card_edit_sketch',{value:'remove_sketch'}));
 expect((await(await request.get(base+'/workspace')).json()).files).toEqual(before.files);
 expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
 await page.evaluate(()=>window.sysgraf.call('browser_card_edit_validate'));
 expect((await page.evaluate(()=>window.sysgraf.call('browser_card_edit_state'))).ready).toBe(true);
 await page.evaluate(()=>window.sysgraf.call('browser_card_edit_save'));
 await page.reload();await page.waitForFunction(()=>window.sysgraf);
 const after=await(await request.get(base+'/workspace')).json(),expected=structuredClone(before.model);
 delete expected.scenarios.task_lifecycle.steps.after_finish.sketch;expect(after.model).toEqual(expected);
 await page.evaluate(()=>window.sysgraf.call('browser_step_edit_open',{id:'task_lifecycle',value:'after_finish'}));
 await expect(page.getByRole('button',{name:'Create screen sketch',exact:true})).toBeVisible();
 await page.evaluate(()=>window.sysgraf.call('browser_card_edit_sketch',{value:'create'}));
 expect((await page.evaluate(()=>window.sysgraf.call('browser_card_edit_state'))).sketch.value).toEqual(before.model.nodes.board.sketch);
});

test('shared sketch removal preserves occurrence overrides and sequential Unicode edits',async({request})=>{
 test.setTimeout(60000);
 const {base,before}=await fixture(request);
 const edits=[
  {path:['nodes','board','name','ja'],value:'更新した画面'},
  {path:['nodes','board','sketch'],remove:true},
  {path:['nodes','board','name','en'],value:'Updated board'}
 ];
 const response=await request.post(base+'/edits/preview',{data:{revision:before.revision,edits}});
 expect(response.ok(),await response.text()).toBe(true);
 const candidate=await response.json(),expected=structuredClone(before.model);
 delete expected.nodes.board.sketch;expected.nodes.board.name.ja='更新した画面';expected.nodes.board.name.en='Updated board';
 expect(candidate.model).toEqual(expected);
 expect((await(await request.get(base+'/workspace')).json()).files).toEqual(before.files);
 for(const invalid of [
  {path:['nodes','board'],remove:true},
  {path:['nodes','board','sketch'],remove:false},
  {path:['nodes','board','sketch'],remove:true,value:null},
  {path:['nodes','board','sketch']}
 ]){
  const result=await request.post(base+'/edits/save',{data:{revision:before.revision,edits:[invalid]}});
  expect(result.ok()).toBe(false);
 }
 expect((await(await request.get(base+'/workspace')).json()).files).toEqual(before.files);
});

test('pending sketch removal supports bilingual touch, keyboard, cancellation and empty drafts',async({page,request})=>{
 test.setTimeout(120000);
 const {project,base,before}=await fixture(request);
 await page.goto('/projects/'+project.id);await page.waitForFunction(()=>window.sysgraf);
 await page.evaluate(()=>window.sysgraf.call('browser_card_edit_open',{value:'board'}));
 for(const locale of ['en','ja','en-ja','ja-en']){
  await page.locator('#locale').selectOption(locale);
  await page.setViewportSize({width:locale.includes('-')?390:1280,height:1000});
  const remove=page.getByRole('button',{name:locale.startsWith('ja')?'画面スケッチを削除':'Remove screen sketch',exact:true});
  await remove.focus();await page.keyboard.press('Enter');
  const state=await page.evaluate(()=>window.sysgraf.call('browser_card_edit_state'));
  expect(state.sketch.removing).toBe(true);
  const title=state.fields.find(field=>field.path.slice(-3).join('/')==='sketch/title/en');
  await expect(page.locator('#'+title.id)).toBeDisabled();
  const rejected=await page.evaluate(async id=>{try{await window.sysgraf.call('browser_card_edit_set',{id,value:'Must not change'});return false;}catch{return true;}},title.id);
  expect(rejected).toBe(true);
  expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
  const keep=page.getByRole('button',{name:locale.startsWith('ja')?'画面スケッチを保持':'Keep screen sketch',exact:true});
  const bounds=await keep.boundingBox();expect(bounds.height).toBeGreaterThanOrEqual(44);
  if(locale==='ja-en')await page.locator('#model-edit-dialog').screenshot({path:'docs/screenshots/sketch-removal-ja-en.png'});
  await keep.tap();await expect(page.locator('#'+title.id)).toBeEnabled();
 }
 await page.evaluate(()=>window.sysgraf.call('browser_card_edit_sketch',{value:'remove_sketch'}));
 await page.evaluate(()=>window.sysgraf.call('browser_card_edit_validate'));
 expect((await page.evaluate(()=>window.sysgraf.call('browser_card_edit_state'))).ready).toBe(true);
 await page.evaluate(()=>window.sysgraf.call('browser_card_edit_sketch',{value:'keep_sketch'}));
 expect((await page.evaluate(()=>window.sysgraf.call('browser_card_edit_state'))).ready).toBe(false);
 await page.evaluate(()=>window.sysgraf.call('browser_card_edit_close'));
 expect((await(await request.get(base+'/workspace')).json()).files).toEqual(before.files);
 await page.evaluate(()=>window.sysgraf.call('browser_step_edit_open',{id:'task_lifecycle',value:'before'}));
 await page.evaluate(()=>window.sysgraf.call('browser_card_edit_sketch',{value:'create'}));
 await page.evaluate(()=>window.sysgraf.call('browser_card_edit_sketch',{value:'remove_sketch'}));
 await expect(page.evaluate(()=>window.sysgraf.call('browser_card_edit_validate'))).rejects.toThrow('値を変更してから検証してください。');
 expect((await page.evaluate(()=>window.sysgraf.call('browser_card_edit_state'))).ready).toBe(false);
 expect((await(await request.get(base+'/workspace')).json()).files).toEqual(before.files);
});
