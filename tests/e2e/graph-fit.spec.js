import {test,expect} from '@playwright/test';

test('fit measures the viewport before card insertion and stays correct after resizing',async({page})=>{
  await page.addInitScript(()=>{
    window.canvasMeasurements=[];
    const descriptor=Object.getOwnPropertyDescriptor(Element.prototype,'clientWidth');
    Object.defineProperty(Element.prototype,'clientWidth',{...descriptor,get(){
      if(this.id==='canvas')window.canvasMeasurements.push(document.querySelectorAll('#graph-world .graph-node').length);
      return descriptor.get.call(this);
    }});
  });
  await page.goto('/workspace');await page.waitForFunction(()=>Boolean(window.sysgraf));
  expect(await page.evaluate(()=>window.canvasMeasurements[0])).toBe(0);
  await page.setViewportSize({width:900,height:700});
  await page.locator('#fit').click();
  const viewport=await page.locator('#canvas').boundingBox();
  for(const node of await page.locator('.graph-node').all()){
    const box=await node.boundingBox();
    expect(box.x).toBeGreaterThanOrEqual(viewport.x);
    expect(box.x+box.width).toBeLessThanOrEqual(viewport.x+viewport.width+1);
  }
});
