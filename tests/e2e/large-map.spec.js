import {test,expect} from '@playwright/test';

test.use({serviceWorkers:'block'});

test('a large map reaches a painted, usable state without dropping concepts or relationships',async({page,request})=>{
  // Synthetic rendering fixture only: compiler and persistence are tested separately.
  const snapshot=await (await request.get('/api/projects/demo/workspace')).json();
  const model={...snapshot.model,contexts:{},nodes:{},links:{},scenarios:{},behaviors:{}};
  for(let i=0;i<1000;i++){
    const context=`context_${i%20}`,intent=`case_${i}_intent`;
    model.contexts[context]={en:`Context ${i%20}`,ja:`コンテキスト ${i%20}`};
    const kinds=['intent','principal','view','command','event','read_model'];
    for(const [j,kind] of kinds.entries()){
      const id=`case_${i}_${kind}`;
      model.nodes[id]={kind,name:{en:`${kind} ${i}`,ja:`概念 ${i} ${j}`},description:{en:'Synthetic concept',ja:'合成の概念'},context,intent:j===0?'':intent,x:(i%50)*1400+j*220,y:Math.floor(i/50)*250,properties:{}};
      model.links[id]={from:id,to:`case_${i}_${kinds[(j+1)%kinds.length]}`,label:{en:'Next',ja:'次へ'}};
    }
  }
  // Intercept the one initial model load, not subsequent status polling.
  await page.route('**/api/projects/demo/tools/call',route=>{
    const input=route.request().postDataJSON();
    expect(input.name).toBe('operation_start');
    expect(input.arguments.tool).toBe('workspace_get');
    return route.fulfill({json:{id:'render-fixture',tool:'workspace_get',status:'succeeded',can_cancel:false,result:{...snapshot,model}}});
  },{times:1});
  const started=performance.now();
  await page.goto('/projects/demo');
  await page.waitForFunction(()=>Boolean(window.sysgraf));
  await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
  const elapsed=performance.now()-started;
  test.info().annotations.push({type:"render_ms",description:String(Math.round(elapsed))});
  expect(elapsed,'6,000-concept renderer budget; excludes KCL compilation').toBeLessThan(8000);
  await expect(page.locator('.graph-node')).toHaveCount(6000);
  await expect(page.locator('#graph-world .link-path')).toHaveCount(6000);
  // Offscreen cards remain discoverable before filtering brings them into view.
  const accessibility=await page.context().newCDPSession(page);
  const tree=await accessibility.send('Accessibility.getFullAXTree');
  expect(tree.nodes.some(node=>node.role?.value==='button'&&node.name?.value.includes('command 999'))).toBe(true);
  await accessibility.detach();
  await page.evaluate(()=>window.sysgraf.call('browser_intent',{value:'case_999_intent'}));
  const distant=page.locator('.graph-node[data-id="case_999_command"]');
  await expect(distant).toHaveAccessibleName(/command 999/);
  await distant.focus();await page.keyboard.press('Enter');
  await expect(distant).toHaveAttribute('aria-pressed','true');
  await expect(page.locator('#detail-content')).toContainText('command 999');
  await page.evaluate(()=>window.sysgraf.call('browser_intent',{value:'case_0_intent'}));
  await expect(page.locator('.graph-node')).toHaveCount(6);
  const card=page.locator('.graph-node[data-id="case_0_command"]');
  await card.focus();await page.keyboard.press('Enter');
  await expect(card).toHaveAttribute('aria-pressed','true');
  await expect(page.locator('#detail-content')).toContainText('command 0');
  const transform=await page.locator('#graph-world').getAttribute('style');
  await page.locator('#zoom-in').click();
  await expect(page.locator('#graph-world')).not.toHaveAttribute('style',transform);
  expect((await (await request.get('/api/projects/demo/workspace')).json()).revision).toBe(snapshot.revision);
});
