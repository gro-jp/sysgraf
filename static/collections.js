import {createNodeCard, element, visibleNodes} from './graph.js';
import {contextTree} from './projections.js';
import {label, localizedEntries, languages, primaryLocale, t, tFor} from './i18n.js';

export function createCollections({onSelect, closed = [], onClosedChange = () => {}}) {
  const tree = document.querySelector('#tree');
  const cards = document.querySelector('#cards');
  const collapsed = new Set(closed.filter(key => typeof key === 'string'));
  const remember = detail => {
    if (detail.open) collapsed.delete(detail.dataset.group);
    else collapsed.add(detail.dataset.group);
  };
  const save = () => onClosedChange([...collapsed]);
  function title(text) {
    const result = element('span', 'collection-label');
    const entries = languages().length === 1
      ? [{text:label(text), lang:text?.[primaryLocale()] ? primaryLocale() : 'en'}]
      : localizedEntries(text);
    for (const entry of entries) {
      const part = element('span', '', entry.text ?? t('missing_translation'));
      part.lang = entry.text === null ? primaryLocale() : entry.lang;
      result.append(part);
    }
    return result;
  }
  function group(key, name, count, search) {
    const detail = element('details', 'tree-group');
    detail.dataset.group = key;
    detail.open = search || !collapsed.has(key);
    const summary = element('summary');
    summary.append(title(name), element('span', 'group-count', String(count)));
    detail.append(summary);
    detail.addEventListener('toggle', () => {
      if (!detail.isConnected) return;
      remember(detail); save();
    });
    return detail;
  }
  function grid(nodes, selected, diff) {
    const list = element('ul', 'card-grid');
    list.classList.toggle('meeting-grid', languages().length === 2);
    for (const [id, node] of nodes) {
      const item = element('li');
      const card = createNodeCard(id, node, {selected, diff, onSelect});
      card.classList.remove('graph-node'); card.classList.add('collection-card');
      for (const property of ['left', 'top', 'width', 'height']) card.style.removeProperty(property);
      item.append(card); list.append(item);
    }
    return list;
  }
  function render(view, model, filters, diff, selected) {
    const root = view === 'tree' ? tree : cards;
    const scroll = root.scrollTop;
    tree.replaceChildren(); cards.replaceChildren();
    const nodes = visibleNodes(model, filters);
    if (!nodes.length) root.append(element('p', 'collection-empty', t('empty')));
    else if (view === 'cards') root.append(grid(nodes, selected, diff));
    else for (const context of contextTree(model, nodes)) {
      const count = context.intents.reduce((total, intent) => total + intent.nodes.length, 0);
      const parent = group(context.key, context.name, count, Boolean(filters.search));
      for (const intent of context.intents) {
        const name = intent.id ? intent.name : Object.fromEntries(languages().map(lang => [lang, tFor('shared_elements', lang)]));
        const child = group(intent.key, name, intent.nodes.length, Boolean(filters.search));
        child.append(grid(intent.nodes, selected, diff)); parent.append(child);
      }
      tree.append(parent);
    }
    root.scrollTop = scroll;
  }
  function select(id) {
    for (const root of [tree, cards]) for (const card of root.querySelectorAll('.collection-card')) {
      const selected = card.dataset.id === id;
      card.classList.toggle('selected', selected);
      card.setAttribute('aria-pressed', String(selected));
      if (selected) {
        for (let detail = card.closest('details'); detail; detail = detail.parentElement.closest('details')) {
          detail.open = true; remember(detail);
        }
      }
    }
    save();
  }
  function expand(open, id) {
    const groups = [...tree.querySelectorAll('details')].filter(detail => id === undefined || detail.dataset.group === id);
    if (id !== undefined && !groups.length) throw new Error(t('invalid_arguments'));
    for (const detail of groups) { detail.open = open; remember(detail); }
    save();
  }
  return {render, select, expand,
    clear() {tree.replaceChildren(); cards.replaceChildren();},
    groups() {return [...tree.querySelectorAll('details')].map(detail => ({id:detail.dataset.group, open:detail.open}));},
    pan(view, x, y) {(view === 'tree' ? tree : cards).scrollBy({left:x, top:y});},
  };
}
