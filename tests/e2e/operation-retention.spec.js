import {test,expect} from '@playwright/test';

test('a delayed browser can retrieve a saved result after another project loads repeatedly',async({page,request})=>{
 test.setTimeout(90000);
 async function project(name){const r=await request.post('/api/projects',{data:{name}});expect(r.ok()).toBe(true);return(await r.json()).id;}
 const owner=await project('Delayed result'),other=await project('Other workspace');
 async function call(project,name,args={}){
  const r=await request.post(`/api/projects/${project}/tools/call`,{data:{name,arguments:args}});
  expect(r.ok(),await r.text()).toBe(true);return r.json();
 }
 async function waitWithoutRetrieval(project,id){
  await expect.poll(async()=>((await call(project,'operation_list')).operations.find(row=>row.id===id))?.status,{timeout:15000}).toBe('succeeded');
 }
 const before=await(await request.get(`/api/projects/${owner}/workspace`)).json();
 const saved=await call(owner,'operation_start',{tool:'model_edits_save',arguments:{revision:before.revision,edits:[{path:['name','en'],value:'Published once'}]}});
 await waitWithoutRetrieval(owner,saved.id);
 for(let i=0;i<16;i++){
  const read=await call(other,'operation_start',{tool:'workspace_get',arguments:{}});
  await waitWithoutRetrieval(other,read.id);
  expect((await call(other,'operation_get',{id:read.id})).status).toBe('succeeded');
 }
 await page.goto('/projects/'+owner);await page.waitForFunction(()=>window.sysgraf);
 const record=await page.evaluate(id=>window.sysgraf.call('operation_get',{id}),saved.id);
 expect(record.status).toBe('succeeded');expect(record.result.model.name.en).toBe('Published once');
 const expected=structuredClone(before.model);expected.name.en='Published once';expect(record.result.model).toEqual(expected);
 const after=await(await request.get(`/api/projects/${owner}/workspace`)).json();expect(after.model).toEqual(expected);expect(after.revision).toBe(record.result.revision);
 const operations=(await call(owner,'operation_list')).operations;expect(operations.filter(row=>row.tool==='model_edits_save').map(row=>row.id)).toEqual([saved.id]);
});
