import {test,expect} from '@playwright/test';

test('evaluation size errors are localized and preserve the editable draft and saved revision', async ({page,request}) => {
  const project=await (await request.post('/api/projects',{data:{name:'Model size feedback'}})).json();
  const url=`/api/projects/${project.id}/workspace`;
  const before=await (await request.get(url)).json();
  await page.goto(`/projects/${project.id}`);
  await page.waitForFunction(()=>Boolean(window.sysgraf));
  await page.route('**/tools/call',route=>{
    const input=route.request().postDataJSON();
    if(input.name==='operation_start'&&input.arguments.tool.endsWith('_preview'))return route.fulfill({json:{id:'size-fixture',tool:input.arguments.tool,status:'failed',can_cancel:false,error:{error:'model_input_limit',detail:'',status:422}}});
    return route.continue();
  });
  const draft='model: Project {}\n# Keep this draft';
  for (const [locale,message] of [['en','evaluation input exceeds 16 MiB'],['ja','評価入力が 16 MiB を超えています']]) {
    await page.locator('#locale').selectOption(locale);
    await page.locator('#open-source').click();
    await page.locator('#kcl-editor').fill(draft);
    await page.locator('#validate-source').click();
    await expect(page.locator('#validation-result')).toContainText(message);
    await expect(page.locator('#kcl-editor')).toHaveValue(draft);
    await expect(page.locator('#validate-source')).toBeEnabled();
    await page.locator('#close-source').click();
  }
  await page.reload();
  await page.locator('#open-source').click();
  await expect(page.locator('#kcl-editor')).toHaveValue(draft);
  const after=await (await request.get(url)).json();
  expect(after.revision).toBe(before.revision);
  expect(after.files).toEqual(before.files);
});
