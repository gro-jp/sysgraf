import {cardMetrics} from './graph.js';

export function workspaceHeading(model,{context,intent,scenario,view}) {
  const focused=model.nodes[intent];
  if(focused?.kind==='intent') {
    const timeline=model.scenarios?.[scenario];
    const content=view==='swimlane'&&timeline?.intent===intent?timeline:focused;
    return {title:content.name,description:content.description};
  }
  return {title:context==='all'?null:model.contexts[context]??null,description:null};
}

const TYPE_ORDER=['principal','external_system','intent','view','api','command','service','policy','event','event_handler','read_model','aggregate','entity','value_object'];
export function typeLanes(nodes) {
  const groups=new Map();
  for(const entry of nodes) {
    const kind=entry[1].kind || 'other';
    if(!groups.has(kind))groups.set(kind,[]);
    groups.get(kind).push(entry);
  }
  const order=[...TYPE_ORDER,...[...groups.keys()].filter(k=>!TYPE_ORDER.includes(k)).sort()];
  return order.filter(id=>groups.has(id)).map(id=>({id,nodes:groups.get(id)}));
}

// Condense strongly connected components before ranking the dependency DAG.
// Iterative traversals also handle very deep workflows without stack recursion.
export function flowRanks(nodes,links) {
  const ids=nodes.map(([id])=>id).sort();
  const forward=new Map(ids.map(id=>[id,[]])),reverse=new Map(ids.map(id=>[id,[]]));
  for(const link of Object.values(links))if(forward.has(link.from)&&forward.has(link.to)) {
    forward.get(link.from).push(link.to);reverse.get(link.to).push(link.from);
  }
  const visited=new Set(),finished=[];
  for(const id of ids) {
    if(visited.has(id))continue;
    visited.add(id);
    const stack=[[id,0]];
    while(stack.length) {
      const frame=stack.at(-1),neighbors=forward.get(frame[0]);
      if(frame[1]<neighbors.length) {
        const next=neighbors[frame[1]++];
        if(!visited.has(next)){visited.add(next);stack.push([next,0]);}
      } else {finished.push(frame[0]);stack.pop();}
    }
  }
  const component=new Map();let count=0;
  for(const id of finished.reverse()) {
    if(component.has(id))continue;
    const stack=[id];component.set(id,count);
    while(stack.length)for(const next of reverse.get(stack.pop()))if(!component.has(next)) {
      component.set(next,count);stack.push(next);
    }
    count++;
  }
  const edges=Array.from({length:count},()=>new Set()),incoming=Array(count).fill(0),rank=Array(count).fill(0);
  for(const [id,neighbors] of forward)for(const next of neighbors) {
    const a=component.get(id),b=component.get(next);
    if(a!==b&&!edges[a].has(b)){edges[a].add(b);incoming[b]++;}
  }
  const queue=incoming.flatMap((value,index)=>value===0?[index]:[]);
  for(let index=0;index<queue.length;index++)for(const next of edges[queue[index]]) {
    rank[next]=Math.max(rank[next],rank[queue[index]]+1);
    if(--incoming[next]===0)queue.push(next);
  }
  return new Map(ids.map(id=>[id,rank[component.get(id)]]));
}

export function swimlaneLayout(model,nodes,mode='en',axisWidth=140,spacing={}) {
  return rankedLayout(nodes,mode,flowRanks(nodes,model.links),axisWidth,spacing);
}
function rankedLayout(nodes,mode,ranks,axisWidth=140,{columnGap=48,rowGap=24}={}) {
  const card={...cardMetrics(mode)},headerHeight=44,columnWidth=card.width+columnGap,columnInset=20;
  let y=headerHeight,maxRank=0;
  const placed=[],lanes=[];
  for(const lane of typeLanes(nodes)) {
    const slots=new Map();let maxDepth=0;
    for(const [id,node] of lane.nodes) {
      const rank=ranks.get(id),offset=slots.get(rank)||0,cardHeight=card.height+(node.sketch?240:0);
      slots.set(rank,offset+cardHeight+rowGap);maxDepth=Math.max(maxDepth,offset+cardHeight+rowGap);maxRank=Math.max(maxRank,rank);
      placed.push([id,{...node,cardHeight,x:axisWidth+columnInset+rank*columnWidth,y:y+rowGap/2+offset}]);
    }
    const height=maxDepth;
    lanes.push({id:lane.id,y,height});y+=height;
  }
  return {nodes:placed,lanes,card,axisWidth,headerHeight,columnWidth,columnInset,columns:nodes.length?maxRank+1:0,width:axisWidth+(maxRank+1)*columnWidth+columnInset,height:y};
}

// Ownership and intent membership, not a second graph or inferred causality.
export function contextTree(model, nodes) {
  const contexts = new Map();
  for (const entry of nodes) {
    const [id, node] = entry;
    const intent = node.kind === 'intent' ? id : node.intent || '';
    if (!contexts.has(node.context)) contexts.set(node.context, new Map());
    const groups = contexts.get(node.context);
    if (!groups.has(intent)) groups.set(intent, []);
    groups.get(intent).push(entry);
  }
  return [...contexts].map(([id, intents]) => ({
    id, key: JSON.stringify([id]), name: model.contexts[id] || {en:id},
    intents: [...intents].map(([intent, entries]) => ({
      id: intent, key: JSON.stringify([id, intent]),
      name: model.nodes[intent]?.name || {en:intent}, nodes: entries,
    })),
  }));
}

// Occurrence IDs identify timeline positions; concept IDs keep shared selection.
export function scenarioLayout(model,visible,scenarioId,mode='en',axisWidth=140,spacing={}) {
  const scenario=Object.hasOwn(model.scenarios||{},scenarioId)?model.scenarios[scenarioId]:null;
  if(!scenario)throw new Error('invalid_scenario');
  const allowed=new Set(visible.map(([id])=>id));
  const nodes=Object.entries(scenario.steps).filter(([,step])=>allowed.has(step.node)).sort(([a,x],[b,y])=>x.order-y.order||a.localeCompare(b)).map(([id,step])=>[id,{...model.nodes[step.node],concept:step.node,order:step.order,sketch:step.sketch??model.nodes[step.node].sketch,description:Object.values(step.description||{}).some(Boolean)?step.description:model.nodes[step.node].description}]);
  const columnLabels=[...new Set(nodes.map(([,node])=>node.order))].sort((a,b)=>a-b);
  const columns=new Map(columnLabels.map((order,index)=>[order,index]));
  const ranks=new Map(nodes.map(([id,node])=>[id,columns.get(node.order)]));
  const ids=new Set(nodes.map(([id])=>id));
  const links=Object.fromEntries(Object.entries(scenario.transitions).filter(([,link])=>ids.has(link.from)&&ids.has(link.to)));
  return {...rankedLayout(nodes,mode,ranks,axisWidth,spacing),columnLabels,links};
}

export function legendKinds(model,nodes,scenarioId='') {
  const scenarioNodes=scenarioId?new Set(Object.values(model.scenarios?.[scenarioId]?.steps||{}).map(step=>step.node)):null;
  return typeLanes(scenarioNodes?nodes.filter(([id])=>scenarioNodes.has(id)):nodes).map(lane=>lane.id);
}

// Build once per render; preserve link order and count a self-link only once.
export function relationshipIndex(links) {
  const index=new Map();
  for(const link of Object.values(links)) {
    const {from,to}=link;
    for(const id of from===to?[from]:[from,to]) {
      if(!index.has(id))index.set(id,[]);
      index.get(id).push(link);
    }
  }
  return index;
}
