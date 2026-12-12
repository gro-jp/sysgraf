// Snapshot durability is independent of server publication. A cache failure must
// not turn an accepted server save into an apparent failure or erase old data.
export function createSnapshotCache({read,write,legacy,removeLegacy}) {
  let pending=Promise.resolve();
  const save=value=>{
    let captured;
    try{captured=structuredClone(value);}catch{return Promise.resolve(false);}
    const result=pending.then(async()=>{
      try{await write(captured);}catch{return false;}
      try{removeLegacy();}catch{/* The committed copy remains usable. */}
      return true;
    });
    pending=result.then(()=>{});
    return result;
  };
  const load=async()=>{
    await pending;
    try{const value=await read();if(value)return value;}catch{/* Try the older browser cache. */}
    let value;try{value=legacy();}catch{return null;}
    if(value)await save(value);
    return value??null;
  };
  return {load,save};
}

export function browserSnapshotCache(project,legacy,removeLegacy) {
  let opening;
  function database(){
    if(!opening)opening=new Promise((resolve,reject)=>{
      const request=indexedDB.open('sysgraf-snapshots',1);
      request.onupgradeneeded=()=>request.result.createObjectStore('projects');
      request.onerror=()=>reject(request.error);
      request.onblocked=()=>reject(new Error('Snapshot database upgrade blocked'));
      request.onsuccess=()=>{
        const db=request.result;
        db.onversionchange=()=>{db.close();opening=null;};resolve(db);
      };
    }).catch(error=>{opening=null;throw error;});
    return opening;
  }
  async function transact(mode,value){
    const db=await database();
    return new Promise((resolve,reject)=>{
      const transaction=db.transaction('projects',mode),store=transaction.objectStore('projects');
      const request=mode==='readonly'?store.get(project):store.put(value,project);
      transaction.oncomplete=()=>resolve(request.result??null);
      transaction.onerror=()=>reject(transaction.error);
      transaction.onabort=()=>reject(transaction.error??new Error('Snapshot transaction aborted'));
    });
  }
  return createSnapshotCache({read:()=>transact('readonly'),write:value=>transact('readwrite',value),legacy,removeLegacy});
}
