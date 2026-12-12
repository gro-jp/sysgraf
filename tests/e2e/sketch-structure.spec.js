import {test,expect} from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
import {readFile} from 'node:fs/promises';
test('screen sketch controls create, reorder and remove elements with reviewed source and isolated occurrence overrides',async({page,request})=>{
 test.setTimeout(90000);
 const {id}=await (await request.post('/api/projects',{data:{name:'Sketch structure'}})).json();const base=`/api/projects/${id}`;
 const empty=await (await request.get(base+'/workspace')).json();
 const example=await readFile('docs/examples/task-scenario.k','utf8');const model=JSON.parse(example.slice(example.indexOf('{')));delete model.nodes.board.sketch;
 const saved=await request.post(base+'/changes/save',{data:{revision:empty.revision,changes:{'workspace.k':'# Preserve surrounding source\nmodel: Project '+JSON.stringify(model,null,2)}}});expect(saved.ok()).toBe(true);const initial=await saved.json();
 await page.goto(`/projects/${id}`);await page.waitForFunction(()=>window.sysgraf);
 await page.evaluate(()=>window.sysgraf.call('browser_card_edit_open',{value:'board'}));
 await expect(page.getByRole('button',{name:'Create screen sketch',exact:true})).toBeVisible({timeout:3000});
 await page.getByRole('button',{name:'Create screen sketch',exact:true}).click();
 await page.getByRole('button',{name:'Add sketch element',exact:true}).click();
 const draft=await page.evaluate(()=>window.sysgraf.call('browser_card_edit_state'));expect(draft.sketch.value.elements[0].id).toMatch(/^element_/);
 await expect(page.locator('.sketch-edit-element legend').first()).toHaveText('Element 1');
 const set=async(suffix,value)=>{
  const form=await page.evaluate(()=>window.sysgraf.call('browser_card_edit_state'));const field=form.fields.find(f=>f.path.slice(-suffix.length).join('/')===suffix.join('/'));expect(field).toBeTruthy();
  await page.evaluate(args=>window.sysgraf.call('browser_card_edit_set',args),{id:field.id,value});
 };
 await set(['elements','0','label','en'],'Name <script>literal</script>');await set(['elements','0','label','ja'],'名前');await set(['elements','0','kind'],'field');
 await page.evaluate(()=>window.sysgraf.call('browser_card_edit_sketch',{value:'add',id:'save'}));await set(['elements','1','label','en'],'Save');await set(['elements','1','kind'],'action');
 await page.evaluate(()=>window.sysgraf.call('browser_card_edit_validate'));
 await page.getByRole('button',{name:'Move up',exact:true}).nth(1).focus();await page.keyboard.press('Enter');
 expect((await page.evaluate(()=>window.sysgraf.call('browser_card_edit_state'))).ready).toBe(false);
 await page.evaluate(()=>window.sysgraf.call('browser_card_edit_validate'));await page.evaluate(()=>window.sysgraf.call('browser_card_edit_save'));
 const first=await (await request.get(base+'/workspace')).json();expect(first.model.nodes.board.sketch.elements[1].label.en).toBe('Name <script>literal</script>');expect(await page.locator('#detail-content script').count()).toBe(0);expect(first.model.nodes.board.sketch.elements.map(x=>x.kind)).toEqual(['action','field']);expect(first.files['workspace.k']).toContain('# Preserve surrounding source');
 expect(first.model.scenarios).toEqual(initial.model.scenarios);expect(first.model.links).toEqual(initial.model.links);
 await page.evaluate(()=>window.sysgraf.call('browser_step_edit_open',{id:'task_lifecycle',value:'before'}));
 await page.evaluate(()=>window.sysgraf.call('browser_card_edit_sketch',{value:'create'}));
 const inherited=await page.evaluate(()=>window.sysgraf.call('browser_card_edit_state'));expect(inherited.fields.some(f=>f.path.includes('sketch'))).toBe(true);
 await page.getByRole('button',{name:'Remove element',exact:true}).first().click();
 await page.evaluate(id=>window.sysgraf.call('browser_card_edit_sketch',{value:'remove',id}),first.model.nodes.board.sketch.elements[1].id);
 await page.evaluate(()=>window.sysgraf.call('browser_card_edit_validate'));await page.evaluate(()=>window.sysgraf.call('browser_card_edit_save'));
 await page.reload();await page.waitForFunction(()=>window.sysgraf);
 const final=await (await request.get(base+'/workspace')).json();expect(final.model.scenarios.task_lifecycle.steps.before.sketch.elements).toEqual([]);expect(final.model.nodes).toEqual(first.model.nodes);expect(final.model.scenarios.task_lifecycle.steps.after_finish).toEqual(initial.model.scenarios.task_lifecycle.steps.after_finish);
 await page.evaluate(()=>window.sysgraf.call('browser_card_edit_open',{value:'board'}));
 for(const locale of ['en','ja','en-ja','ja-en']){
  await page.locator('#locale').selectOption(locale);await page.setViewportSize({width:locale.startsWith('ja')?390:1440,height:1000});
  await expect(page.getByRole('button',{name:locale.startsWith('ja')?'スケッチ要素を追加':'Add sketch element',exact:true})).toBeVisible();
  if(locale==='en-ja')await page.locator('#model-edit-dialog').screenshot({path:'/tmp/sysgraf-sketch-structure-en-ja.png'});
  expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
 }
 await page.locator('#model-edit-dialog').screenshot({path:'/tmp/sysgraf-sketch-structure-ja-en.png'});
});
