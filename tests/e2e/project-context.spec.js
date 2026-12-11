import {test,expect} from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';

test('large project discussions expose actual source reads after reload in every language',async({page,request})=>{
  test.setTimeout(120000);
  const project=await (await request.post('/api/projects',{data:{name:'Large project context'}})).json();
  const base=`/api/projects/${project.id}`;
  const empty=await (await request.get(base+'/workspace')).json();
  const saved=await request.post(base+'/changes/save',{data:{revision:empty.revision,changes:{'large.k':'# '+ 'unrelated '.repeat(210000)}}});
  expect(saved.ok()).toBe(true);
  const before=await (await request.get(base+'/workspace')).json();
  await page.goto(`/projects/${project.id}`);
  await page.waitForFunction(()=>Boolean(window.sysgraf));
  await page.locator('#open-chat').click();
  await page.locator('#refine-mode').click();
  await page.locator('#refine-scope-kind').selectOption('project');
  await page.locator('#chat-input').fill('Explain without changing the model');
  await page.locator('#send-chat').click();
  await expect(page.locator('#chat-messages')).toContainText('Answered without changes',{timeout:30000});
  const id=await page.locator('#refinement-conversation').inputValue();
  await page.reload();
  await page.waitForFunction(()=>Boolean(window.sysgraf));
  await page.evaluate(id=>window.sysgraf.call('browser_refinement_open',{id}),id);
  await page.setViewportSize({width:390,height:844});
  for(const locale of ['en','ja','en-ja','ja-en']){
    await page.evaluate(value=>window.sysgraf.call('browser_locale',{value}),locale);
    const button=page.locator('.inspect-assistant-context');
    await expect(button).toBeVisible();
    await button.focus();
    await page.keyboard.press('Enter');
    const evidence=page.locator('.assistant-context-evidence');
    await expect(evidence).toBeVisible();
    await expect(evidence.locator('details')).toHaveCount(1);
    await expect(button).toBeFocused();
    await evidence.locator('summary').click();
    await expect(evidence).toContainText('schema.k');
    await expect(evidence).toContainText('large.k');
    await expect(evidence).toContainText(before.revision.slice(0,12));
    expect((await button.boundingBox()).height).toBeGreaterThanOrEqual(44);
    expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
  }
  expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
  expect((await (await request.get(base+'/workspace')).json()).revision).toBe(before.revision);
});
