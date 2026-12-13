// Supported catalog schema subset, shared by native WebMCP and browser bridge calls.
export function validArguments(schema,value) {
  if(Array.isArray(schema?.oneOf)){
    if(schema.oneOf.filter(rule=>validArguments(rule,value)).length!==1)return false;
    if(!Object.hasOwn(schema,'type'))return true;
  }
  if(schema&&typeof schema==='object'&&!Array.isArray(schema)&&Object.keys(schema).length===0)return true;
  const types=Array.isArray(schema.type)?schema.type:[schema.type];
  const matches=type=>{
    switch(type){
      case 'array':return Array.isArray(value);
      case 'string':return typeof value==='string';
      case 'boolean':return typeof value==='boolean';
      case 'number':return typeof value==='number'&&Number.isFinite(value);
      case 'integer':return Number.isInteger(value);
      case 'null':return value===null;
      case 'object':return value!==null&&typeof value==='object'&&!Array.isArray(value);
      default:return false;
    }
  };
  if(!types.some(matches)||(schema.enum&&!schema.enum.includes(value)))return false;
  if(typeof value==='number'&&((schema.minimum!==undefined&&value<schema.minimum)||(schema.maximum!==undefined&&value>schema.maximum)))return false;
  if(Array.isArray(value)){
    if((schema.minItems!==undefined&&value.length<schema.minItems)||(schema.maxItems!==undefined&&value.length>schema.maxItems))return false;
    return value.every(item=>validArguments(schema.items,item));
  }
  if(value!==null&&typeof value==='object'){
    if((schema.required||[]).some(key=>!Object.hasOwn(value,key)))return false;
    for(const [key,item] of Object.entries(value)){
      const rule=Object.hasOwn(schema.properties||{},key)?schema.properties[key]:schema.additionalProperties;
      if(!rule||typeof rule!=='object'||!validArguments(rule,item))return false;
    }
  }
  return true;
}
