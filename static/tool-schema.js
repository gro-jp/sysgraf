// Supported catalog schema subset, shared by native WebMCP and browser bridge calls.
export function validArguments(schema,value) {
  const types=Array.isArray(schema.type)?schema.type:[schema.type];
  const matches=type=>{
    switch(type){
      case 'string':return typeof value==='string';
      case 'number':return typeof value==='number'&&Number.isFinite(value);
      case 'null':return value===null;
      case 'object':return value!==null&&typeof value==='object'&&!Array.isArray(value);
      default:return false;
    }
  };
  if(!types.some(matches)||(schema.enum&&!schema.enum.includes(value)))return false;
  if(value!==null&&typeof value==='object'){
    if((schema.required||[]).some(key=>!Object.hasOwn(value,key)))return false;
    for(const [key,item] of Object.entries(value)){
      const rule=Object.hasOwn(schema.properties||{},key)?schema.properties[key]:schema.additionalProperties;
      if(!rule||typeof rule!=='object'||!validArguments(rule,item))return false;
    }
  }
  return true;
}
