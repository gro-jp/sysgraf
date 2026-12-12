import {test,expect} from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';
const text=(en,ja)=>({en,ja});
async function project(request, scenarioName){
  const seed=await (await request.get('/api/workspace')).json();
  const created=await (await request.post('/api/projects',{data:{name:'Repeated scenario steps'}})).json();
  const base=`/api/projects/${created.id}`;
  const empty=await (await request.get(base+'/workspace')).json();
  const scenario={name:scenarioName??text('Sign-in journey','ログインの流れ'),description:text('One screen before and after sign in','ログイン前後の同じ画面'),intent:'sign_in',steps:{before:{node:'portal',order:1,description:text('Enter credentials','認証情報を入力')},submit:{node:'authenticate',order:2},event:{node:'signed_in',order:3},read:{node:'identity_read',order:4},after:{node:'portal',order:5,description:text('Show signed-in session','ログイン済みの状態を表示')}},transitions:{send:{from:'before',to:'submit',label:text('Sends','送信')},store:{from:'submit',to:'event',label:text('Records','記録')},project:{from:'event',to:'read',label:text('Updates','更新')},display:{from:'read',to:'after',label:text('Displays','表示')}}};
  const node={kind:'read_model',name:text('Session projection','セッションの読み取りモデル'),description:text('Current sign-in state','現在のログイン状態'),context:'identity',intent:'sign_in',x:0,y:0,properties:{}};
  const source='model: Project '+JSON.stringify({nodes:{identity_read:node},scenarios:{repeated_journey:scenario}});
  const changes=Object.fromEntries(Object.entries(seed.files).filter(([file])=>file!=='schema.k'));changes['scenarios.k']=source;
  const saved=await request.post(base+'/changes/save',{data:{revision:empty.revision,changes}});
  expect(saved.ok(),await saved.text()).toBe(true);
  return {id:created.id,base,snapshot:await saved.json()};
}
test('authored scenarios repeat screens across time while every view shares one concept',async({page,request})=>{
  const {id,base,snapshot}=await project(request);
  await page.goto(`/projects/${id}`);
  await page.locator('#swimlane-tab').click();
  await page.locator('#scenario').selectOption('repeated_journey');
  await expect(page.locator('.swimlane-card')).toHaveCount(5);
  await expect(page.locator('.swimlane-card[data-id="portal"]')).toHaveCount(2);
  await expect(page.locator('[data-occurrence="before"]')).toContainText('Enter credentials');
  await expect(page.locator('[data-occurrence="after"]')).toHaveAttribute('data-step','5');
  await expect(page.locator('[data-occurrence="after"]')).toHaveAccessibleDescription('Step 5');
  await expect(page.locator('#swimlanes .link-path')).toHaveCount(4);
  await page.locator('[data-occurrence="after"]').click();
  await expect(page.locator('#detail-content')).toContainText('Patient portal');
  await page.locator('#graph-tab').click();
  await expect(page.locator('.graph-node[data-id="portal"]')).toHaveCount(1);
  await expect(page.locator('.graph-node[data-id="portal"]')).toHaveAttribute('aria-pressed','true');
  await page.locator('#swimlane-tab').click();await page.reload();
  await expect(page.locator('#scenario')).toHaveValue('repeated_journey');
  await expect(page.locator('.swimlane-card')).toHaveCount(5);
  expect((await (await request.get(base+'/workspace')).json()).revision).toBe(snapshot.revision);
  await page.locator('#search').fill('Patient portal');
  await expect(page.locator('.swimlane-card')).toHaveCount(2);
  await expect(page.locator('#swimlanes .link-path')).toHaveCount(0);
});
test('scenario controls support bilingual touch, keyboard, automation and offline reload',async({page,request})=>{
  const {id}=await project(request);
  await page.setViewportSize({width:390,height:844});
  await page.goto(`/projects/${id}`);await page.waitForFunction(()=>window.sysgraf);
  await page.evaluate(()=>window.sysgraf.call('browser_scenario',{value:'repeated_journey'}));
  expect((await page.evaluate(()=>window.sysgraf.call('browser_state'))).scenario).toBe('repeated_journey');
  for(const locale of ['en','ja','en-ja','ja-en']){
    await page.locator('#locale').selectOption(locale);
    expect((await page.locator('#scenario').boundingBox()).height).toBeGreaterThanOrEqual(44);
    const bounds=await page.evaluate(()=>({count:document.querySelector('#model-count').getBoundingClientRect().bottom,controls:document.querySelector('#scenario-controls').getBoundingClientRect().top}));
    expect(bounds.count).toBeLessThanOrEqual(bounds.controls);
  }
  const card=await page.locator('[data-occurrence="before"]').boundingBox();
  expect(card.x+card.width).toBeLessThanOrEqual(391);
  await page.locator('[data-occurrence="before"]').focus();await page.keyboard.press('Enter');
  await expect(page.locator('#detail-content')).toContainText('患者ポータル');
  await expect(page.evaluate(()=>window.sysgraf.call('browser_scenario',{value:'missing'}))).rejects.toThrow();
  expect((await page.evaluate(()=>window.sysgraf.call('browser_state'))).scenario).toBe('repeated_journey');
  expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
  expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1)).toBe(true);
  await page.evaluate(()=>navigator.serviceWorker.ready);await page.waitForFunction(()=>navigator.serviceWorker.controller);
  await page.context().setOffline(true);await page.reload();
  await expect(page.locator('#scenario')).toHaveValue('repeated_journey');
  await expect(page.locator('.swimlane-card')).toHaveCount(5);
  await page.context().setOffline(false);
});

test('scenario occurrence edits change time and referenced concepts without copying domain nodes',async({page,request})=>{
  const {id,base,snapshot}=await project(request);
  await page.goto(`/projects/${id}`);
  await page.locator('#swimlane-tab').click();
  await page.locator('#scenario').selectOption('repeated_journey');
  await page.locator('[data-occurrence="after"]').click();
  await page.locator('[data-edit-step="after"]').click();
  const dialog=page.locator('#model-edit-dialog');
  await dialog.getByLabel('Step order',{exact:true}).fill('2');
  await dialog.getByLabel('Step element',{exact:true}).selectOption('identity_read');
  await dialog.getByRole('button',{name:'Validate changes',exact:true}).click();
  await expect(dialog.getByRole('button',{name:'Save changes',exact:true})).toBeEnabled();
  await dialog.getByRole('button',{name:'Save changes',exact:true}).click();
  await expect(dialog).not.toBeVisible();
  await expect(page.locator('[data-occurrence="after"]')).toHaveAttribute('data-step','2');
  await expect(page.locator('[data-occurrence="after"]')).toHaveAttribute('data-id','identity_read');
  await expect(page.locator('[data-occurrence="before"]')).toHaveAttribute('data-step','1');
  const saved=await (await request.get(base+'/workspace')).json();
  expect(saved.model.nodes).toEqual(snapshot.model.nodes);
  expect(saved.model.scenarios.repeated_journey.steps.before).toEqual(snapshot.model.scenarios.repeated_journey.steps.before);
  expect(saved.model.scenarios.repeated_journey.steps.after.description).toEqual(snapshot.model.scenarios.repeated_journey.steps.after.description);
  await page.reload();
  await expect(page.locator('[data-occurrence="after"]')).toHaveAttribute('data-step','2');
});

test('scenario transitions connect occurrences rather than shared concept IDs',async({page,request})=>{
  const {id,base,snapshot}=await project(request);
  await page.goto(`/projects/${id}`);
  await page.locator('#swimlane-tab').click();
  await page.locator('#scenario').selectOption('repeated_journey');
  await page.locator('[data-occurrence="after"]').click();
  await page.locator('[data-edit-transition="display"]').click();
  const dialog=page.locator('#model-edit-dialog');
  await dialog.getByLabel('To occurrence',{exact:true}).selectOption('before');
  await dialog.getByLabel('Relationship label · English',{exact:true}).fill('Return to the same screen');
  await dialog.getByRole('button',{name:'Validate changes',exact:true}).click();
  await expect(dialog.getByRole('button',{name:'Save changes',exact:true})).toBeEnabled();
  await dialog.getByRole('button',{name:'Save changes',exact:true}).click();
  await expect(dialog).not.toBeVisible();
  const after=await (await request.get(base+'/workspace')).json();
  expect(after.model.scenarios.repeated_journey.transitions.display.to).toBe('before');
  expect(after.model.scenarios.repeated_journey.steps).toEqual(snapshot.model.scenarios.repeated_journey.steps);
  expect(after.model.nodes).toEqual(snapshot.model.nodes);
  expect(after.model.links).toEqual(snapshot.model.links);
  await expect(page.locator('#swimlanes')).toContainText('Return to the same screen');
});

test('scenario edit automation rejects invalid orders and exposes occurrence options on touch screens',async({page,request})=>{
  const {id,base,snapshot}=await project(request);
  await page.setViewportSize({width:390,height:844});
  await page.goto(`/projects/${id}`);await page.waitForFunction(()=>window.sysgraf);
  const form=await page.evaluate(()=>window.sysgraf.call('browser_step_edit_open',{id:'repeated_journey',value:'after'}));
  const order=form.fields.find(field=>field.path.at(-1)==='order');
  for(const value of ['0','100001','1.5','']){
    await page.evaluate(args=>window.sysgraf.call('browser_card_edit_set',args),{id:order.id,value});
    await expect(page.evaluate(()=>window.sysgraf.call('browser_card_edit_validate'))).rejects.toThrow();
  }
  expect((await (await request.get(base+'/workspace')).json()).revision).toBe(snapshot.revision);
  await page.evaluate(args=>window.sysgraf.call('browser_card_edit_set',args),{id:order.id,value:'2'});
  await page.evaluate(()=>window.sysgraf.call('browser_locale',{value:'ja-en'}));
  await expect(page.locator('#model-edit-dialog').getByLabel('ステップの順序',{exact:true})).toHaveValue('2');
  expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
  await page.locator('#model-edit-dialog').screenshot({path:'/tmp/sysgraf-step-editor-touch.png'});
  await page.evaluate(()=>window.sysgraf.call('browser_card_edit_validate'));
  await page.evaluate(()=>window.sysgraf.call('browser_card_edit_save'));
  const transition=await page.evaluate(()=>window.sysgraf.call('browser_transition_edit_open',{id:'repeated_journey',value:'display'}));
  const endpoint=transition.fields.find(field=>field.path.at(-1)==='to');
  expect(endpoint.options.map(option=>option.value)).toContain('before');
  expect(endpoint.options.map(option=>option.value)).toContain('after');
  await expect(page.evaluate(args=>window.sysgraf.call('browser_card_edit_set',args),{id:endpoint.id,value:'portal'})).rejects.toThrow();
  await page.evaluate(args=>window.sysgraf.call('browser_card_edit_set',args),{id:endpoint.id,value:'before'});
  expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
  await page.evaluate(()=>window.sysgraf.call('browser_card_edit_validate'));
  await page.evaluate(()=>window.sysgraf.call('browser_card_edit_save'));
  const after=await (await request.get(base+'/workspace')).json();
  expect(after.model.scenarios.repeated_journey.steps.after.order).toBe(2);
  expect(after.model.scenarios.repeated_journey.transitions.display.to).toBe('before');
  expect(after.model.nodes).toEqual(snapshot.model.nodes);
});


test('occurrence descriptions are bilingual, editable and independent of shared concepts',async({page,request})=>{
  const {id,base,snapshot}=await project(request);
  await page.setViewportSize({width:390,height:844});
  await page.goto(`/projects/${id}`);await page.waitForFunction(()=>window.sysgraf);
  await page.evaluate(()=>window.sysgraf.call('browser_scenario',{value:'repeated_journey'}));
  for(const step of ['before','submit']){
    const form=await page.evaluate(value=>window.sysgraf.call('browser_step_edit_open',{id:'repeated_journey',value}),step);
    const english=form.fields.find(field=>field.path.slice(-2).join('/')==='description/en');
    const japanese=form.fields.find(field=>field.path.slice(-2).join('/')==='description/ja');
    expect(english).toBeTruthy();expect(japanese).toBeTruthy();
    await page.evaluate(args=>window.sysgraf.call('browser_card_edit_set',args),{id:english.id,value:`State for ${step} <script>literal</script>`});
    await page.evaluate(args=>window.sysgraf.call('browser_card_edit_set',args),{id:japanese.id,value:`状態 ${step}`});
    await page.evaluate(()=>window.sysgraf.call('browser_locale',{value:'ja-en'}));
    expect(await page.locator('#model-edit-values textarea').evaluateAll(items=>items.map(item=>item.lang))).toEqual(['ja','en']);
    expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
    await page.evaluate(()=>window.sysgraf.call('browser_card_edit_validate'));
    expect((await (await request.get(base+'/workspace')).json()).model.scenarios.repeated_journey.steps[step]).toEqual(snapshot.model.scenarios.repeated_journey.steps[step]);
    await page.evaluate(()=>window.sysgraf.call('browser_card_edit_save'));
    await expect(page.locator(`[data-occurrence="${step}"]`)).toContainText(`状態 ${step}`);
    await expect(page.locator(`[data-occurrence="${step}"]`)).toContainText('<script>literal</script>');
  }
  await page.reload();
  await page.waitForFunction(()=>window.sysgraf);
  await expect(page.locator('[data-occurrence="before"]')).toContainText('State for before');
  const saved=await (await request.get(base+'/workspace')).json();
  expect(saved.model.nodes).toEqual(snapshot.model.nodes);
  expect(saved.model.links).toEqual(snapshot.model.links);
  expect(saved.model.scenarios.repeated_journey.steps.after).toEqual(snapshot.model.scenarios.repeated_journey.steps.after);
  expect(saved.model.scenarios.repeated_journey.steps.submit.description).toEqual({en:'State for submit <script>literal</script>',ja:'状態 submit'});
  const form=await page.evaluate(()=>window.sysgraf.call('browser_step_edit_open',{id:'repeated_journey',value:'before'}));
  for(const field of form.fields.filter(field=>field.path.at(-2)==='description'))await page.evaluate(id=>window.sysgraf.call('browser_card_edit_set',{id,value:''}),field.id);
  await page.evaluate(()=>window.sysgraf.call('browser_card_edit_validate'));
  await page.evaluate(()=>window.sysgraf.call('browser_card_edit_save'));
  await expect(page.locator('[data-occurrence="before"]')).toContainText(snapshot.model.nodes.portal.description.en);
  await expect(page.locator('[data-occurrence="submit"]')).toContainText('State for submit');

});

test('timeline scrolling keeps focused cards clear of sticky row and time labels',async({page,request})=>{
  const {id,base,snapshot}=await project(request);
  await page.goto(`/projects/${id}`);await page.waitForFunction(()=>Boolean(window.sysgraf));
  await page.evaluate(()=>window.sysgraf.call('browser_scenario',{value:'repeated_journey'}));
  for(const width of [390,1440]){
    await page.setViewportSize({width,height:1000});
    for(const mode of ['en','ja','en-ja','ja-en']){
      await page.evaluate(value=>window.sysgraf.call('browser_locale',{value}),mode);
      const card=page.locator('[data-occurrence="after"]');
      await card.evaluate(el=>el.scrollIntoView({block:'start',inline:'start'}));
      await card.focus();
      const bounds=await card.evaluate(el=>{
        const b=el.getBoundingClientRect(),root=document.querySelector('#swimlanes').getBoundingClientRect(),label=el.closest('.swimlane-row').querySelector('.swimlane-title').getBoundingClientRect(),header=document.querySelector('.timeline-header').getBoundingClientRect();
        return {left:b.left,right:b.right,top:b.top,labelRight:label.right,headerBottom:header.bottom,rootRight:root.right,rootBottom:root.bottom,hit:el.contains(document.elementFromPoint(b.left+3,b.top+3))};
      });
      expect(bounds.left).toBeGreaterThanOrEqual(bounds.labelRight+2);
      expect(bounds.right).toBeLessThanOrEqual(bounds.rootRight);
      expect(bounds.top).toBeGreaterThanOrEqual(bounds.headerBottom+2);
      expect(bounds.hit).toBe(true);
      await expect(card).toBeFocused();
      await page.locator('[data-occurrence="before"]').focus();
      await page.keyboard.press('Tab');await expect(card).toBeFocused();
      const keyboard=await card.evaluate(el=>{
        const b=el.getBoundingClientRect(),label=el.closest('.swimlane-row').querySelector('.swimlane-title').getBoundingClientRect(),header=document.querySelector('.timeline-header').getBoundingClientRect();
        return {left:b.left,labelRight:label.right,top:b.top,headerBottom:header.bottom,hit:el.contains(document.elementFromPoint(b.left+3,b.top+3))};
      });
      expect(keyboard.left).toBeGreaterThanOrEqual(keyboard.labelRight+2);
      expect(keyboard.top).toBeGreaterThanOrEqual(keyboard.headerBottom+2);
      expect(keyboard.hit).toBe(true);
      if(width===390&&mode==='ja-en'){
        await expect(page.locator('#toast')).toBeHidden({timeout:8000});
        await page.locator('#swimlanes').screenshot({path:'/tmp/sysgraf-timeline-focus-touch.png'});
      }
    }
  }
  expect((await (await request.get(base+'/workspace')).json()).revision).toBe(snapshot.revision);
});

test('workspace heading follows the visible scenario, intent and context in every language',async({page,request})=>{
  const {id,base,snapshot}=await project(request);
  await page.goto(`/projects/${id}`);await page.waitForFunction(()=>window.sysgraf);
  await page.evaluate(()=>window.sysgraf.call('browser_scenario',{value:'repeated_journey'}));
  const names={en:['Sign-in journey','Sign in securely'],ja:['ログインの流れ','安全にログイン'],'en-ja':['Sign-in journey / ログインの流れ','Sign in securely / 安全にログイン'],'ja-en':['ログインの流れ / Sign-in journey','安全にログイン / Sign in securely']};
  for(const [locale,[scenario,intent]] of Object.entries(names)){
    await page.locator('#locale').selectOption(locale);
    for(const view of ['swimlane','graph','list','tree','cards']){
      await page.evaluate(value=>window.sysgraf.call('browser_view',{value}),view);
      await expect(page.locator('#context-title')).toHaveText(view==='swimlane'?scenario:intent);
      if(locale==='en-ja'&&view==='swimlane'){
        for(const button of await page.locator('#model-operations button').all())if(await button.isVisible())await button.click();
        await page.locator('#toast').waitFor({state:'hidden'});
        await page.screenshot({path:test.info().outputPath('focused-workspace.png')});
      }
    }
  }
  await page.locator('#locale').selectOption('en');
  await page.evaluate(()=>window.sysgraf.call('browser_view',{value:'swimlane'}));
  await expect(page.locator('#context-description')).toHaveText('One screen before and after sign in');
  await page.reload();await expect(page.locator('#context-title')).toHaveText('Sign-in journey');
  await page.locator('#scenario').selectOption('');
  await expect(page.locator('#context-title')).toHaveText('Sign in securely');
  await expect(page.locator('#context-description')).toHaveText('Access the patient portal with confidence.');
  await page.locator('#contexts').getByRole('button',{name:/Identity & access/}).click();
  await expect(page.locator('#context-title')).toHaveText('Identity & access');
  await page.locator('#contexts').getByRole('button',{name:/All contexts/}).click();
  await expect(page.locator('#context-title')).toHaveText('All contexts');
  expect((await (await request.get(base+'/workspace')).json()).revision).toBe(snapshot.revision);
});


test('bilingual mobile headings leave room for the diagram and touch actions',async({page,request})=>{
  const title=text('Review account access and recover a forgotten password','アカウントアクセスの確認と忘れたパスワードの再設定');
  const {id}=await project(request,title);
  await page.setViewportSize({width:390,height:844});
  await page.goto(`/projects/${id}`);await page.waitForFunction(()=>window.sysgraf);
  await page.evaluate(()=>window.sysgraf.call('browser_scenario',{value:'repeated_journey'}));
  for(const locale of ['en','ja','en-ja','ja-en']){
    await page.locator('#locale').selectOption(locale);
    const heading=await page.locator('#context-title').boundingBox();
    expect(heading.width).toBeGreaterThanOrEqual(350);
    for(const button of await page.locator('.heading-actions button').all()){
      const box=await button.boundingBox();expect(box.height).toBeGreaterThanOrEqual(44);
      expect(box.x).toBeGreaterThanOrEqual(0);expect(box.x+box.width).toBeLessThanOrEqual(390);
    }
    const diagram=await page.locator('#swimlanes').boundingBox();expect(diagram.y).toBeLessThan(700);
    await expect(page.locator('#context-title')).toContainText(title[locale.split('-')[0]]);
    expect(await page.evaluate(()=>document.documentElement.scrollWidth)).toBeLessThanOrEqual(390);
  }
  expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
  await expect(page.locator('#toast')).not.toBeVisible({timeout:10000});
  await page.screenshot({path:'docs/screenshots/mobile-workspace.png'});
});
