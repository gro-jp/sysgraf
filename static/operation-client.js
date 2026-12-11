export function operationSummary({id,tool,status,can_cancel,error}) {
  return {id,tool,status,can_cancel,...(error?{error:{error:error.error}}:{})};
}

export function supersededLoadIds(records,incoming) {
  if(incoming.tool!=='workspace_get'||incoming.status!=='succeeded')return [];
  return records.filter(record=>record.id!==incoming.id&&record.tool==='workspace_get'&&record.status==='succeeded').map(record=>record.id);
}

export async function runOperation(call, input, update=()=>{}, delay=()=>new Promise(resolve=>setTimeout(resolve,350))) {
  let record;
  try {
    record=await call('operation_start',input);
    for(;;) {
      update(record);
      if(record.status==='succeeded') return record.result;
      if(record.status==='failed' || record.status==='cancelled') {
        const error=new Error(record.error?.error || 'operation_cancelled');
        error.code=record.error?.error || 'operation_cancelled';
        error.detail=record.error?.detail || '';
        throw error;
      }
      if(!['queued','running'].includes(record.status)) {
        const error=new Error('operation_failed');error.code='operation_failed';throw error;
      }
      await delay();
      record=await call('operation_get',{id:record.id});
    }
  } catch(error) {
    if(record?.id) error.operationId=record.id;
    throw error;
  }
}
