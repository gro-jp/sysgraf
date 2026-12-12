// Pure ordered edits; authored source and the caller's snapshot remain untouched.
export function changeSketch(sketch,action,id) {
  const next=structuredClone(sketch),items=next.elements,index=items.findIndex(item=>item.id===id);
  if(action==='add'){
    if(typeof id!=='string'||!id.trim()||new TextEncoder().encode(id).length>120||index!==-1||items.length>=32)throw new Error('invalid_arguments');
    items.push({id,kind:'text',label:{en:'',ja:''},value:{en:'',ja:''}});
  }else if(action==='remove'&&index!==-1)items.splice(index,1);
  else if((action==='up'||action==='down')&&index!==-1){
    const target=index+(action==='up'?-1:1);
    if(target<0||target>=items.length)throw new Error('invalid_arguments');
    [items[index],items[target]]=[items[target],items[index]];
  }else throw new Error('invalid_arguments');
  return next;
}
