import {test,expect} from '@playwright/test';
import AxeBuilder from '@axe-core/playwright';

test('assistant text keeps full contrast throughout opening motion and respects reduced motion',async({page})=>{
  await page.emulateMedia({reducedMotion:'no-preference'});
  await page.goto('/workspace');
  await page.waitForFunction(()=>Boolean(window.sysgraf));
  await page.locator('#locale').selectOption('ja');
  // Stretch the real CSS animation so the test deterministically inspects intermediate frames.
  await page.locator('#chat-panel').evaluate(panel=>{panel.style.animationDuration='100s';});
  await page.route('**/preferences',async route=>{
    await new Promise(resolve=>setTimeout(resolve,250));
    await route.continue();
  });
  await page.locator('#open-chat').click();
  await expect(page.locator('#chat-panel')).toBeVisible();
  for(const progress of [0,.25,.5,.99]){
    const opacity=await page.locator('#chat-panel').evaluate((panel,progress)=>{
      const animation=panel.getAnimations().find(animation=>animation.animationName==='slide-in');
      if(!animation)throw new Error('Expected the real opening animation');
      animation.pause();animation.currentTime=100000*progress;
      return getComputedStyle(panel).opacity;
    },progress);
    expect(opacity,`panel opacity at ${progress}`).toBe('1');
  }
  expect((await new AxeBuilder({page}).withTags(['wcag2a','wcag2aa','wcag21aa']).analyze()).violations).toEqual([]);
  await page.locator('#close-chat').click();
  await page.emulateMedia({reducedMotion:'reduce'});
  await page.locator('#open-chat').click();
  await expect(page.locator('#chat-panel')).toBeVisible();
  expect(await page.locator('#chat-panel').evaluate(panel=>panel.getAnimations().length)).toBe(0);
  await expect(page.locator('#assistant-engine')).toBeFocused();
});
