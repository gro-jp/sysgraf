import {element,createNodeCard,createLinks,visibleNodes} from './graph.js';
import {swimlaneLayout} from './projections.js';
import {t,locale} from './i18n.js';

export function createSwimlanes({onSelect}) {
  const root=document.querySelector('#swimlanes');
  function select(id) {
    for(const card of root.querySelectorAll('.swimlane-card')) {
      const selected=card.dataset.id===id;
      card.classList.toggle('selected',selected);
      card.setAttribute('aria-pressed',String(selected));
    }
  }
  function render(model,filters,diff,selected) {
    const layout=swimlaneLayout(model,visibleNodes(model,filters),locale);
    const left=root.scrollLeft,top=root.scrollTop;
    root.replaceChildren();
    if(!layout.nodes.length) {
      root.append(element('p','swimlane-empty',t('empty')));
      return {nodes:0,links:0};
    }
    const content=element('div','swimlane-content');
    content.style.width=`${layout.width}px`;
    const header=element('div','timeline-header');
    const corner=element('span','timeline-corner',t('type_time'));
    corner.style.width=`${layout.axisWidth}px`;
    corner.title=t('timeline_help');header.append(corner);
    for(let i=0;i<layout.columns;i++) {
      const step=element('span','timeline-step',t('timeline_step',{n:i+1}));
      step.style.left=`${layout.axisWidth+layout.columnInset+i*layout.columnWidth}px`;
      step.style.width=`${layout.card.width}px`;header.append(step);
    }
    content.append(header);
    const {layer,links}=createLinks(model,layout.nodes,layout.card,{markerId:'swimlane-arrow',showLabels:document.querySelector('#show-labels').checked});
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
        const card=createNodeCard(id,{...node,y:node.y-lane.y},{metrics:layout.card,selected,diff,onSelect});
        card.classList.remove('graph-node');card.classList.add('swimlane-card');
        card.dataset.step=String(Math.round((node.x-layout.axisWidth-layout.columnInset)/layout.columnWidth)+1);
        row.append(card);
      }
      content.append(row);
    }
    content.prepend(layer);root.append(content);
    root.scrollLeft=left;root.scrollTop=top;
    return {nodes:layout.nodes.length,links:links.length};
  }
  return {render,select,clear(){root.replaceChildren();},reset(){root.scrollTo({left:0,top:0});},pan(x,y){root.scrollBy({left:x,top:y});}};
}
