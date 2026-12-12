import {element,createNodeCard,createSketch,createLinks,visibleNodes} from './graph.js';
import {swimlaneLayout,scenarioLayout} from './projections.js';
import {t,locale} from './i18n.js';

export function createSwimlanes({onSelect}) {
  const root=document.querySelector('#swimlanes');
  let current=null,lastAxis=140;
  const axisWidth=()=>root.clientWidth>0&&root.clientWidth<=700?90:140;
  function select(id) {
    if(current)current[3]=id;
    for(const card of root.querySelectorAll('.swimlane-card')) {
      const selected=card.dataset.id===id;
      card.classList.toggle('selected',selected);
      card.setAttribute('aria-pressed',String(selected));
    }
  }
  function render(model,filters,diff,selected,scenario='') {
    current=[model,filters,diff,selected,scenario];lastAxis=axisWidth();
    root.style.setProperty('--timeline-axis',`${lastAxis}px`);
    const visible=visibleNodes(model,scenario?{...filters,intent:''}:filters);
    const project=spacing=>scenario?scenarioLayout(model,visible,scenario,locale,lastAxis,spacing):swimlaneLayout(model,visible,locale,lastAxis,spacing);
    let layout=project();
    const left=root.scrollLeft,top=root.scrollTop;
    root.replaceChildren();
    if(!layout.nodes.length) {
      root.append(element('p','swimlane-empty',t('empty')));
      return {nodes:0,links:0};
    }
    // Measure the actual localized SVG text before inserting card descendants.
    // Reserve gutters for complete labels rather than clipping their content.
    const labelOffsets=new Map();
    if(document.querySelector('#show-labels').checked) {
      const {layer,links}=createLinks(layout.links?{links:layout.links}:model,layout.nodes,layout.card,{markerId:'swimlane-measure'});
      layer.style.visibility='hidden';root.append(layer);
      let columnGap=48,rowGap=24;
      const placed=new Map(layout.nodes);
      try {
        for(const [index,text] of [...layer.querySelectorAll('.link-label')].entries()) {
          const box=text.getBBox(),[id,link]=links[index];
          const a=placed.get(link.from),b=placed.get(link.to);
          if(!box.width&&!box.height)continue;
          if(Math.abs(a.y-b.y)<90)columnGap=Math.max(columnGap,Math.ceil(box.width)+64);
          else {
            rowGap=Math.max(rowGap,Math.ceil(box.height)+12);
            labelOffsets.set(id,8-box.height/2-(box.y-Number(text.getAttribute('y'))));
          }
        }
      } finally {layer.remove();}
      layout=project({columnGap,rowGap});
    }
    const content=element('div','swimlane-content');
    content.style.width=`${layout.width}px`;
    const header=element('div','timeline-header');
    const corner=element('span','timeline-corner',t('type_time'));
    corner.style.width=`${layout.axisWidth}px`;
    corner.title=t(scenario?'scenario_timeline_help':'timeline_help');header.append(corner);
    for(let i=0;i<layout.columns;i++) {
      const step=element('span','timeline-step',t('timeline_step',{n:layout.columnLabels?.[i]??i+1}));
      step.id=`swimlane-step-${i}`;
      step.style.left=`${layout.axisWidth+layout.columnInset+i*layout.columnWidth}px`;
      step.style.width=`${layout.card.width}px`;header.append(step);
    }
    content.append(header);
    const {layer,links}=createLinks(layout.links?{links:layout.links}:model,layout.nodes,layout.card,{markerId:'swimlane-arrow',showLabels:document.querySelector('#show-labels').checked,labelOffsets});
    layer.setAttribute('width',layout.width);layer.setAttribute('height',layout.height);
    for(const [index,lane] of layout.lanes.entries()) {
      const background=document.createElementNS('http://www.w3.org/2000/svg','rect');
      for(const [name,value] of Object.entries({x:0,y:lane.y,width:layout.width,height:lane.height,fill:index%2?'#f4f5ef':'#fcfcf7',stroke:'#dce1d5'}))background.setAttribute(name,String(value));
      layer.insertBefore(background,layer.firstChild);
      const row=element('section','swimlane-row');row.dataset.kind=lane.id;
      row.style.height=`${lane.height}px`;
      const title=element('h2','swimlane-title',t(lane.id==='principal'?'lane_actors':lane.id==='view'?'lane_ui':lane.id));
      title.id=`swimlane-title-${lane.id}`;title.style.width=`${layout.axisWidth}px`;
      row.setAttribute('aria-labelledby',title.id);row.append(title);
      for(const [id,node] of layout.nodes.filter(([,node])=>node.kind===lane.id)) {
        const card=createNodeCard(node.concept??id,{...node,y:node.y-lane.y},{metrics:{...layout.card,height:node.cardHeight??layout.card.height},selected,diff,onSelect});
        card.classList.remove('graph-node');card.classList.add('swimlane-card');
        if(node.sketch){card.classList.add('with-sketch');card.append(createSketch(node.sketch,{preview:true}));}
        if(scenario)card.dataset.occurrence=id;
        const column=Math.round((node.x-layout.axisWidth-layout.columnInset)/layout.columnWidth);
        card.dataset.step=String(node.order??column+1);
        card.setAttribute('aria-describedby',`swimlane-step-${column}`);
        row.append(card);
      }
      content.append(row);
    }
    content.prepend(layer);root.append(content);
    root.scrollLeft=left;root.scrollTop=top;
    return {nodes:layout.nodes.length,links:links.length};
  }
  new ResizeObserver(()=>{
    if(!current||!root.clientWidth||axisWidth()===lastAxis)return;
    const focused=root.contains(document.activeElement)?{id:document.activeElement.dataset.id,occurrence:document.activeElement.dataset.occurrence}:null;
    render(...current);
    if(focused)[...root.querySelectorAll('.swimlane-card')].find(card=>card.dataset.id===focused.id&&card.dataset.occurrence===focused.occurrence)?.focus({preventScroll:true});
  }).observe(root);
  return {render,select,clear(){current=null;root.replaceChildren();},reset(){root.scrollTo({left:0,top:0});},pan(x,y){root.scrollBy({left:x,top:y});}};
}
