import {test,expect} from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';

test('creates projects from the first screen and isolates source and drafts',async({page})=>{
  await page.goto('/');
  await expect(page.getByRole('heading',{name:'Your projects'})).toBeVisible();
  await page.getByLabel('Project name',{exact:true}).fill('Appointments 医療');
  await page.getByLabel('Project description',{exact:true}).fill('Booking and rescheduling');
  await page.getByRole('button',{name:'Create project',exact:true}).click();
  await expect(page).toHaveURL(/\/projects\/[a-f0-9-]+$/);
  const first=page.url();
  await expect(page.locator('#workspace-name')).toHaveText('Appointments 医療');
  await expect(page.locator('#empty-project')).toBeVisible();
  await page.locator('#open-source').click();
  await expect(page.locator('#kcl-editor')).toHaveValue(/Appointments 医療/);
  const source=await page.locator('#kcl-editor').inputValue();
  await page.locator('#kcl-editor').fill(source+'\n# private draft');
  await page.goto('/');
  await page.getByLabel('Project name',{exact:true}).fill('Inventory');
  await page.getByRole('button',{name:'Create project',exact:true}).click();
  await expect(page.locator('#workspace-name')).toHaveText('Inventory');
  await page.locator('#open-source').click();
  await expect(page.locator('#kcl-editor')).not.toHaveValue(/private draft|Appointments/);
  await page.goto(first);
  await page.locator('#open-source').click();
  await expect(page.locator('#kcl-editor')).toHaveValue(/private draft/);
});

test('project entry is localized, keyboard accessible and touch-sized',async({page})=>{
  await page.setViewportSize({width:390,height:844});
  await page.goto('/');
  await page.locator('#locale').selectOption('ja');
  await expect(page.getByRole('heading',{name:'プロジェクト',exact:true})).toBeVisible();
  await expect(page.getByLabel('プロジェクト名',{exact:true})).toBeVisible();
  const size=await page.locator('#create-project').boundingBox();
  expect(size.height).toBeGreaterThanOrEqual(44);
  expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
  expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
});

test('guided story interview asks one question, survives reload, and previews before applying',async({page})=>{
  test.setTimeout(60000);
  await page.goto('/');
  await page.getByLabel('Project name',{exact:true}).fill('Interview project');
  await page.getByRole('button',{name:'Create project',exact:true}).click();
  await expect(page.locator('#empty-project')).toBeVisible();
  await page.locator('#start-story').click();
  await page.locator('#chat-input').fill('As a patient I want to book an appointment.\nI need accessible booking, modeled as a multi-module story.');
  await page.locator('#send-chat').click();
  await expect(page.locator('#interview-question')).toHaveText('Who may book an appointment?');
  await expect(page.locator('#interview-options button')).toHaveCount(2);
  await expect(page.locator('#interview-options [data-recommended="true"]')).toHaveCount(1);
  await expect(page.locator('#interview-options')).toContainText('Keeps ownership clear.');
  await page.reload();
  await expect(page.locator('#interview-question')).toHaveText('Who may book an appointment?');
  await page.locator('#interview-options [data-recommended="true"]').click();
  await expect(page.locator('#proposal-banner')).toBeVisible();
  await expect(page.locator('.graph-node')).toHaveCount(1);
  await expect(page.locator('#chat-input')).toHaveAttribute('placeholder','As a patient, I want to book an appointment…');
  const personalDraft='model: Project {}\n# Keep my unsaved notes';
  await page.evaluate(source=>window.sysgraf.call('browser_draft_set',{file:'booking_nodes.k',source}),personalDraft);
  await page.getByRole('button',{name:'Review proposed KCL',exact:true}).click();
  await expect(page.locator('#proposal-source-dialog')).toBeVisible();
  await expect(page.locator('#proposal-source-file option')).toHaveCount(2);
  await page.locator('#proposal-source-file').selectOption('booking_nodes.k');
  await expect(page.locator('#proposal-after')).toHaveValue(/booking_customer/);
  await expect(page.locator('#proposal-after')).toHaveJSProperty('readOnly',true);
  expect((await page.evaluate(()=>window.sysgraf.call('browser_draft_get',{file:'booking_nodes.k'}))).source).toBe(personalDraft);
  await page.locator('#close-proposal-source').click();
  const interviewId=await page.evaluate(async()=> (await window.sysgraf.call('interview_list')).interviews[0].id);
  await page.evaluate(id=>window.sysgraf.call('browser_story_review',{id}),interviewId);
  await expect(page.locator('#proposal-source-dialog')).toBeVisible();
  await page.evaluate(()=>window.sysgraf.call('browser_proposal_file',{file:'booking_context.k'}));
  await expect(page.locator('#proposal-after')).toHaveValue(/contexts/);
  await page.evaluate(()=>window.sysgraf.call('browser_proposal_review_close'));

  await page.locator('#review-interview').click();
  await page.locator('#open-decisions').click();
  await expect(page.locator('#decisions-dialog')).toBeVisible();
  await expect(page.locator('#decision-list')).toContainText('Who may book an appointment?');
  await expect(page.locator('#decision-list')).toContainText('Supports assisted booking.');
  await expect(page.locator('#decision-list [data-selected="true"]')).toHaveCount(1);
  const decisions=await page.evaluate(()=>window.sysgraf.call('decision_list'));
  expect(decisions.decisions).toHaveLength(1);
  expect(decisions.decisions[0].selected.option_id).toBe('patients');
  const downloadPromise=page.waitForEvent('download');
  await page.locator('#export-decisions').click();
  expect((await downloadPromise).suggestedFilename()).toBe('project-decisions.md');
  expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
  await page.locator('#close-decisions').click();
  const before=await page.evaluate(()=>window.sysgraf.call('workspace_get'));
  expect(Object.keys(before.model.nodes)).toHaveLength(0);
  await page.locator('#apply-proposal').click();
  await expect(page.locator('#proposal-banner')).not.toBeVisible();
  expect((await page.evaluate(()=>window.sysgraf.call('browser_draft_get',{file:'booking_nodes.k'}))).source).toBe(personalDraft);
  await page.reload();
  await expect(page.locator('.graph-node')).toHaveCount(1);
  await expect(page.locator('#use-cases')).toContainText('As a patient');
  await expect(page.locator('#chat-panel')).toBeHidden();
});


test('story actions wait until the interview module is ready',async({page,request})=>{
  const project=await (await request.post('/api/projects',{data:{name:'Delayed startup'}})).json();
  await page.route('**/static/interviews.js',async route=>{await new Promise(resolve=>setTimeout(resolve,1500));await route.continue();});
  await page.goto(`/projects/${project.id}`,{waitUntil:'domcontentloaded'});
  await expect(page.locator('#empty-project')).toBeVisible();
  await expect(page.locator('#start-story')).toBeDisabled();
  await expect(page.locator('#new-story')).toBeDisabled();
  await page.locator('#start-story').click();
  await expect(page.locator('#chat-panel')).toBeVisible();
});

test('project creation and navigation are available to browser agents on the entry screen',async({page,request})=>{
  await page.goto('/');
  await expect.poll(()=>page.evaluate(()=>Boolean(window.sysgraf))).toBe(true);
  const project=await page.evaluate(()=>window.sysgraf.call('project_create',{name:'Agent-created project'}));
  await expect(page.locator('#project-list')).toContainText('Agent-created project');
  const client=await page.evaluate(()=>window.sysgraf.client);
  const response=await request.post('/api/tools/call',{data:{name:'browser_project_open',arguments:{client,value:project.id}}});
  expect(response.ok(),await response.text()).toBe(true);
  await expect(page).toHaveURL(new RegExp(`/projects/${project.id}$`));
  await expect(page.locator('#workspace-name')).toHaveText('Agent-created project');
});

test('interview choices show ordered language columns on touch screens',async({page,request})=>{
  await page.setViewportSize({width:390,height:844});
  const project=await (await request.post('/api/projects',{data:{name:'Bilingual interview'}})).json();
  await page.goto(`/projects/${project.id}`);
  await page.locator('#locale').selectOption('ja-en');
  await page.locator('#start-story').click();
  await page.locator('#chat-input').fill('予約を作成したい');
  await page.locator('#send-chat').click();
  await expect(page.locator('#interview-options button')).toHaveCount(2);
  const choice=page.locator('#interview-options button').first();
  await expect(choice.locator('[lang]')).toHaveCount(2);
  expect(await choice.locator('[lang]').evaluateAll(nodes=>nodes.map(node=>node.lang))).toEqual(['ja','en']);
  const columns=await choice.locator('[lang]').evaluateAll(nodes=>nodes.map(node=>({x:node.getBoundingClientRect().x,y:node.getBoundingClientRect().y})));
  expect(columns[0].x).toBeLessThan(columns[1].x);
  expect(columns[0].y).toBe(columns[1].y);
  expect((await choice.boundingBox()).height).toBeGreaterThanOrEqual(44);
  expect(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth)).toBe(true);
  expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
});


test('navigation releases the previous browser registration',async({page,request})=>{
  await page.goto('/projects/demo');
  await expect.poll(()=>page.evaluate(()=>Boolean(window.sysgraf))).toBe(true);
  const previous=await page.evaluate(()=>window.sysgraf.client);
  await page.goto('/');
  await expect.poll(()=>page.evaluate(()=>Boolean(window.sysgraf))).toBe(true);
  await expect.poll(async()=>{
    const result=await (await request.post('/api/tools/call',{data:{name:'browser_list',arguments:{}}})).json();
    return result.browsers.some(browser=>browser.id===previous);
  }).toBe(false);
});


test('failed interview retries with its diagnostic and preserves answers across reload',async({page,request})=>{
  test.setTimeout(60000);
  const project=await (await request.post('/api/projects',{data:{name:'Retry evidence',description:'Keep this project description'}})).json();
  await page.goto(`/projects/${project.id}`);
  await expect(page.locator('#start-story')).toBeEnabled();
  await page.waitForFunction(()=>Boolean(window.sysgraf));
  const original=await page.evaluate(()=>window.sysgraf.call('workspace_get'));
  await page.locator('#start-story').click();
  await page.locator('#chat-input').fill('diagnostic-aware retry fixture; clarify repair');
  await page.locator('#send-chat').click();
  await expect(page.locator('#interview-question')).toHaveText('Reject blank titles?');
  await page.locator('#interview-options [data-recommended="true"]').click();
  await expect(page.locator('#interview-retry')).toBeVisible();
  expect((await page.evaluate(()=>window.sysgraf.call('workspace_get'))).revision).toBe(original.revision);
  await page.reload();
  await expect(page.locator('#interview-retry')).toBeVisible();
  await page.locator('#interview-retry').click();
  await expect(page.locator('#interview-question')).toHaveText('Trim surrounding whitespace?');
  await page.reload();
  await expect(page.locator('#interview-question')).toHaveText('Trim surrounding whitespace?');
  await page.locator('#interview-options [data-recommended="true"]').click();
  await expect(page.locator('#proposal-banner')).toBeVisible();
  expect((await page.evaluate(()=>window.sysgraf.call('workspace_get'))).revision).toBe(original.revision);
  const decisions=await page.evaluate(()=>window.sysgraf.call('decision_list'));
  expect(decisions.decisions.map(d=>d.selected.option_id)).toEqual(['reject','trim']);
  await page.locator('#review-interview').click();
  await page.locator('#apply-proposal').click();
  await expect(page.locator('#proposal-banner')).toBeHidden();
  await page.reload();
  await expect(page.locator('#start-story')).toBeEnabled();
  await page.waitForFunction(()=>Boolean(window.sysgraf));
  const saved=await page.evaluate(()=>window.sysgraf.call('workspace_get'));
  expect(saved.model.description).toEqual(original.model.description);
  expect(saved.model.contexts.tasks.en).toBe('Tasks');
});

test('project entry preferences support browser automation before opening a project',async({page,request})=>{
  await page.goto('/');
  await page.waitForFunction(()=>Boolean(window.sysgraf));
  const before=await (await request.get('/api/preferences')).json();
  for(const locale of ['en','ja','en-ja','ja-en']) {
    await page.evaluate(value=>window.sysgraf.call('browser_locale',{value}),locale);
    await page.evaluate(()=>window.sysgraf.call('browser_preferences_open'));
    await expect(page.locator('#preferences-dialog')).toBeVisible();
    await expect(page.locator('#preferred-engine')).toHaveValue(before.engine);
    await expect(page.locator('#preferred-engine')).toBeFocused();
    const client=await page.evaluate(()=>window.sysgraf.client);
    const response=await request.post('/api/tools/call',{data:{name:'browser_preferences_close',arguments:{client}}});
    expect(response.ok(),await response.text()).toBe(true);
    await expect(page.locator('#preferences-dialog')).not.toBeVisible();
  }
  // Manual and automated opens share one initialized preference controller.
  await page.locator('#open-preferences').click();
  await expect(page.locator('#preferred-engine')).toHaveValue(before.engine);
  await page.evaluate(()=>window.sysgraf.call('browser_preferences_close'));
  expect(await (await request.get('/api/preferences')).json()).toEqual(before);
  await expect(page).toHaveURL(/\/$/);
});

test('native WebMCP opens project-entry preferences without a selected project',async({baseURL})=>{
  const {chromium}=await import('@playwright/test');
  const browser=await chromium.launch({args:['--enable-features=WebMCP,WebMCPTesting']});
  try {
    const page=await browser.newPage();await page.goto(baseURL+'/');
    await expect.poll(()=>page.evaluate(()=>window.sysgraf?.native)).toBe(true);
    for(const name of ['browser_preferences_open','browser_preferences_close']) {
      const result=await page.evaluate(async name=>{
        const native=document.modelContext||navigator.modelContext;
        const tool=(await native.getTools()).find(tool=>tool.name===name);
        return native.executeTool(tool,{});
      },name);
      expect(JSON.parse(result).isError).not.toBe(true);
      if(name.endsWith('_open'))await expect(page.locator('#preferences-dialog')).toBeVisible();
      else await expect(page.locator('#preferences-dialog')).not.toBeVisible();
    }
    await expect(page).toHaveURL(/\/$/);
  } finally {await browser.close();}
});
