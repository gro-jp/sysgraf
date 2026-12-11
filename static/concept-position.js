import {cardMetrics} from './graph.js';
// Positions use authored coordinates; graph projections scale cards and spacing together.
export function conceptPosition(nodes,context) {
  const existing=Object.values(nodes).filter(node=>node.context===context);
  if(!existing.length)return {x:40,y:40};
  const bottom=existing.reduce((max,node)=>Math.max(max,node.y),0)+220;
  if(bottom<=100000)return {x:40,y:bottom};
  const metrics=[cardMetrics('en'),cardMetrics('en-ja')];
  const width=Math.max(...metrics.map(m=>m.width/m.scaleX)),height=Math.max(...metrics.map(m=>m.height/m.scaleY));
  const occupied=new Set(),maxColumn=Math.floor((100000-40)/260),maxRow=Math.floor((100000-40)/220);
  for(const node of existing){
    const left=Math.max(0,Math.floor((node.x-width-40)/260)+1),right=Math.min(maxColumn,Math.ceil((node.x+width-40)/260)-1);
    const top=Math.max(0,Math.floor((node.y-height-40)/220)+1),bottom=Math.min(maxRow,Math.ceil((node.y+height-40)/220)-1);
    for(let row=top;row<=bottom;row++)for(let column=left;column<=right;column++)occupied.add(`${column}:${row}`);
  }
  for(let row=0;row<=maxRow;row++)for(let column=0;column<=maxColumn;column++)if(!occupied.has(`${column}:${row}`))return {x:40+column*260,y:40+row*220};
  return null;
}
