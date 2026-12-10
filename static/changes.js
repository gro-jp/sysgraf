export function draftChanges(drafts,revision) {
  if(!Object.keys(drafts).length)throw new Error('empty_changes');
  const changes={};
  for(const [file,draft] of Object.entries(drafts)){
    if(!/^[a-zA-Z0-9][a-zA-Z0-9_.-]*\.k$/.test(file)||file.includes('..')||file.length>=100||['schema.k','sysgraf_contract.k'].includes(file))throw new Error('filename');
    if(draft.revision!==revision)throw new Error('conflict');
    changes[file]=draft.deleted?null:draft.source;
  }
  return {revision,changes};
}
export function clearSavedDrafts(current,sent) {
  for(const [file,draft] of Object.entries(sent)){
    if(JSON.stringify(current[file])===JSON.stringify(draft))delete current[file];
  }
}
