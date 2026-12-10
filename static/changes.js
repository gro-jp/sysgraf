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
export function clearProposalDrafts(drafts,proposal) {
  const accepted=proposalChanges(proposal);
  for(const [file,draft] of Object.entries(drafts)){
    if(draft.revision!==proposal.revision)continue;
    const source=draft.deleted?null:draft.source;
    if((Object.hasOwn(proposal.drafts||{},file)&&proposal.drafts[file]===source)||(Object.hasOwn(accepted,file)&&accepted[file]===source))delete drafts[file];
  }
}

export function proposalChanges(proposal) {
  return Object.keys(proposal.changes||{}).length?proposal.changes:{[proposal.file]:proposal.source};
}
