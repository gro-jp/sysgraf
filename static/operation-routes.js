// Shared mapping from existing model HTTP operations to the automation catalog.
export function operationFor(path, body) {
  if(path==='/api/workspace' && body===undefined) return {tool:'workspace_get',arguments:{}};
  if(body===undefined) return null;
  const simple={
    '/api/preview':'model_preview','/api/save':'model_save',
    '/api/changes/preview':'model_changes_preview','/api/changes/save':'model_changes_save',
    '/api/edits/preview':'model_edits_preview','/api/edits/save':'model_edits_save',
    '/api/scope':'scope_preview',
    '/api/contexts/create/preview':'context_create_preview','/api/contexts/create/save':'context_create_save',
    '/api/concepts/create/preview':'concept_create_preview','/api/concepts/create/save':'concept_create_save',
    '/api/concepts/remove/preview':'concept_remove_preview','/api/concepts/remove/save':'concept_remove_save',
    '/api/concepts/references':'concept_references',
  };
  let tool=simple[path];
  const relationship=path.match(/^\/api\/relationships\/(create|remove)\/(preview|save)$/);
  if(relationship) tool=`relationship_${relationship[1]}_${relationship[2]}`;
  const scenario=path.match(/^\/api\/scenarios\/(steps|transitions)\/(create|remove)\/(preview|save)$/);
  if(scenario) tool=`scenario_${scenario[1]==='steps'?'step':'transition'}_${scenario[2]}_${scenario[3]}`;
  return tool?{tool,arguments:body}:null;
}
