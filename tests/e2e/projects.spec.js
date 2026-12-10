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
  await expect(page.locator('#cue-editor')).toHaveValue(/Appointments 医療/);
  const source=await page.locator('#cue-editor').inputValue();
  await page.locator('#cue-editor').fill(source+'\n// private draft');
  await page.goto('/');
  await page.getByLabel('Project name',{exact:true}).fill('Inventory');
  await page.getByRole('button',{name:'Create project',exact:true}).click();
  await expect(page.locator('#workspace-name')).toHaveText('Inventory');
  await page.locator('#open-source').click();
  await expect(page.locator('#cue-editor')).not.toHaveValue(/private draft|Appointments/);
  await page.goto(first);
  await page.locator('#open-source').click();
  await expect(page.locator('#cue-editor')).toHaveValue(/private draft/);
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
  await page.locator('#chat-input').fill('As a patient I want to book an appointment.\nI need accessible booking.');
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
  const before=await page.evaluate(()=>window.sysgraf.call('workspace_get'));
  expect(Object.keys(before.model.nodes)).toHaveLength(0);
  await page.locator('#review-interview').click();
  await page.locator('#apply-proposal').click();
  await expect(page.locator('#proposal-banner')).not.toBeVisible();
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
