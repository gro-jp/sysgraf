import {test,expect,chromium} from '@playwright/test';

test('native WebMCP retains conflict codes and operation IDs in every language mode',async({baseURL})=>{
 test.setTimeout(60000);
 const browser=await chromium.launch({args:['--enable-features=WebMCP,WebMCPTesting']});
 try{
  const page=await browser.newPage();await page.goto(baseURL+'/projects/demo');
  await expect.poll(()=>page.evaluate(()=>window.sysgraf?.native),{timeout:30000}).toBe(true);
  const before=await page.evaluate(()=>window.sysgraf.call('workspace_get'));
  for(const locale of ['en','ja','en-ja','ja-en']){
   await page.evaluate(value=>window.sysgraf.call('browser_locale',{value}),locale);
   const result=JSON.parse(await page.evaluate(async()=>{
    const native=document.modelContext||navigator.modelContext;
    const tool=(await native.getTools()).find(tool=>tool.name==='model_changes_save');
    return native.executeTool(tool,{revision:'0'.repeat(64),changes:{'unused.k':'model: Project {}\n'}});
   }));
   expect(result.isError).toBe(true);
   expect(result.structuredContent).toEqual({error:'conflict',detail:'',operation_id:expect.any(String)});
   expect(result.content[0].text).toContain(locale.startsWith('ja')?'変更':'workspace changed');
   const operation=await page.evaluate(id=>window.sysgraf.call('operation_get',{id}),result.structuredContent.operation_id);
   expect(operation.status).toBe('failed');expect(operation.error.error).toBe('conflict');
   expect(await page.evaluate(()=>window.sysgraf.call('workspace_get'))).toEqual(before);
  }
 }finally{await browser.close();}
});
