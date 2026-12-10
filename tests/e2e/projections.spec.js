import {test,expect} from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
test('tree and cards preserve the same filtered model, selection and saved revision',async({page,request})=>{
  await page.goto('/projects/demo');
  await expect(page.locator('.graph-node')).toHaveCount(8);
  const before=await (await request.get('/api/workspace')).json();
  await page.locator('.graph-node[data-id="authenticate"]').click();
  await page.getByRole('button',{name:'Tree',exact:true}).click();
  await expect(page.locator('#tree .collection-card')).toHaveCount(8);
  await expect(page.locator('#tree [data-id="authenticate"]')).toHaveAttribute('aria-pressed','true');
  await expect(page.locator('#tree > details > summary')).toContainText('Identity');
  await expect(page.locator('#tree details details > summary')).toContainText('Sign in securely');
  await page.getByRole('button',{name:'Cards',exact:true}).click();
  await expect(page.locator('#cards .collection-card')).toHaveCount(8);
  await expect(page.locator('#cards [data-id="authenticate"]')).toHaveAttribute('aria-pressed','true');
  await page.locator('#search').fill('Verify credentials');
  await expect(page.locator('#cards .collection-card')).toHaveCount(1);
  await page.getByRole('button',{name:'Tree',exact:true}).click();
  await expect(page.locator('#tree .collection-card')).toHaveCount(1);
  expect((await (await request.get('/api/workspace')).json()).revision).toBe(before.revision);
  await page.reload();
  await expect(page.locator('#tree')).toBeVisible();
});
test('tree disclosures support keyboard and discoverable automation without losing hidden members',async({page})=>{
  await page.goto('/projects/demo');
  await page.waitForFunction(()=>Boolean(window.sysgraf));
  await page.evaluate(()=>window.sysgraf.call('browser_view',{value:'tree'}));
  const summary=page.locator('#tree > details > summary');
  await summary.focus();await page.keyboard.press('Enter');
  await expect(page.locator('#tree [data-id="patient"]')).not.toBeVisible();
  const groups=await page.evaluate(async()=>(await window.sysgraf.call('browser_state')).treeGroups);
  const context=groups.find(g=>g.id==='["identity"]');
  expect(context.open).toBe(false);
  await page.evaluate(id=>window.sysgraf.call('browser_tree_expand',{id,value:'true'}),context.id);
  await expect(page.locator('#tree [data-id="patient"]')).toBeVisible();
  const beforeInvalid=await page.evaluate(async()=>(await window.sysgraf.call('browser_state')).treeGroups);
  await expect(page.evaluate(()=>window.sysgraf.call('browser_tree_expand',{id:'missing-group',value:'false'}))).rejects.toThrow();
  expect(await page.evaluate(async()=>(await window.sysgraf.call('browser_state')).treeGroups)).toEqual(beforeInvalid);
  await page.evaluate(()=>window.sysgraf.call('browser_tree_expand',{value:'false'}));
  await page.evaluate(()=>window.sysgraf.call('browser_select',{value:'patient'}));
  await expect(page.locator('#tree [data-id="patient"]')).toBeVisible();
  await expect(page.locator('#tree [data-id="patient"]')).toHaveAttribute('aria-pressed','true');
  await page.evaluate(()=>window.sysgraf.call('browser_tree_expand',{value:'false'}));
  await page.reload();
  await expect(page.locator('#tree [data-id="patient"]')).not.toBeVisible();
  await page.getByRole('button',{name:'Expand all',exact:true}).click();
  await expect(page.locator('#tree [data-id="patient"]')).toBeVisible();
  const report=await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze();
  expect(report.violations).toEqual([]);
});
test('bilingual card and tree views are responsive, accessible and available offline',async({page})=>{
  await page.setViewportSize({width:390,height:844});
  await page.goto('/projects/demo');
  await expect(page.locator('.graph-node')).toHaveCount(8);
  for(const view of ['tree','cards']) {
    await page.locator(`#${view}-tab`).click();
    for(const mode of ['en','ja','en-ja','ja-en']) {
      await page.locator('#locale').selectOption(mode);
      const card=page.locator(`#${view} [data-id="patient"]`);
      await expect(card).toBeVisible();
      if(mode.includes('-')) {
        const langs=await card.locator('.node-copy').evaluateAll(els=>els.map(el=>el.lang));
        expect(langs).toEqual(mode.split('-'));
      }
      const size=await page.evaluate(()=>({viewport:innerWidth,width:document.documentElement.scrollWidth}));
      expect(size.width).toBeLessThanOrEqual(size.viewport+1);
    }
    const report=await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze();
    expect(report.violations).toEqual([]);
  }
  await page.evaluate(()=>navigator.serviceWorker.ready);
  await page.waitForFunction(()=>Boolean(navigator.serviceWorker.controller));
  await page.context().setOffline(true);await page.reload();
  await expect(page.locator('#cards .collection-card')).toHaveCount(8);
  await page.locator('#tree-tab').click();
  await expect(page.locator('#tree .collection-card')).toHaveCount(8);
  await page.context().setOffline(false);
});
test('skip navigation focuses the active presentation, including filtered empty results',async({page})=>{
  await page.goto('/projects/demo');
  await expect(page.locator('.graph-node')).toHaveCount(8);
  for(const [view,region] of [['graph','canvas'],['list','outline'],['swimlane','swimlanes'],['tree','tree'],['cards','cards']]) {
    await page.locator(`#${view}-tab`).click();
    await page.getByRole('link',{name:'Skip to model'}).focus();
    await page.keyboard.press('Enter');
    await expect(page.locator(`#${region}`)).toBeFocused();
  }
  await page.locator('#search').fill('no-such-element-in-the-model');
  for(const view of ['tree','cards']) {
    await page.locator(`#${view}-tab`).click();
    await expect(page.locator(`#${view}`)).toContainText('No matching elements');
    await expect(page.locator(`#${view} .collection-card`)).toHaveCount(0);
  }
});
test('tree labels use monolingual fallback and render untrusted names as literal text',async({page,request})=>{
  const project=await (await request.post('/api/projects',{data:{name:'English-only labels'}})).json();
  const base=`/api/projects/${project.id}`;
  const before=await (await request.get(base+'/workspace')).json();
  const source='model: Project '+JSON.stringify({version:1,
    name:{en:'English-only labels'},description:{en:'Translation fallback example'},
    contexts:{only:{en:'<img src=x onerror=alert(1)>'}},
    nodes:{story:{kind:'intent',name:{en:'Only English'},description:{en:'A simple example'},context:'only',intent:'',x:0,y:0,properties:{}}},links:{},
  },null,4)+'\n';
  const saved=await request.post(base+'/save',{data:{file:'workspace.k',source,revision:before.revision}});
  expect(saved.ok(),await saved.text()).toBe(true);
  await page.goto(`/projects/${project.id}`);
  await page.locator('#tree-tab').click();
  await page.locator('#locale').selectOption('ja');
  await expect(page.locator('#tree > details > summary')).toContainText('<img src=x onerror=alert(1)>');
  await expect(page.locator('#tree details details > summary')).toContainText('Only English');
  await expect(page.locator('#tree .collection-label > span').first()).toHaveAttribute('lang','en');
  await expect(page.locator('#tree img')).toHaveCount(0);
  await page.locator('#locale').selectOption('ja-en');
  await expect(page.locator('#tree .collection-label').first()).toContainText('翻訳がありません');
  await expect(page.locator('#tree .collection-label').first()).toContainText('<img src=x onerror=alert(1)>');
});
