import {
  t,
  label,
  locale,
  languages,
  primaryLocale,
  tFor,
  localizedEntries,
} from "./i18n.js";
export function visibleNodes(
  model,
  { context = "all", intent = "", search = "" } = {},
) {
  const q = search.toLocaleLowerCase().trim();
  // A use case may reuse concepts owned by another intent. Membership comes
  // from authored occurrences; ownership and source nodes remain unchanged.
  const referenced = new Set();
  if (intent) {
    for (const scenario of Object.values(model.scenarios || {})) {
      if (scenario.intent === intent) {
        for (const step of Object.values(scenario.steps)) referenced.add(step.node);
      }
    }
  }
  return Object.entries(model.nodes).filter(
    ([id, n]) =>
      (context === "all" || n.context === context) &&
      (!intent || n.intent === intent || id === intent || referenced.has(id)) &&
      (!q ||
        [
          id,
          n.kind,
          ...Object.values(n.name || {}),
          ...Object.values(n.description || {}),
        ]
          .join(" ")
          .toLocaleLowerCase()
          .includes(q)),
  );
}
export function diffModels(before, after) {
  const diff = (a = {}, b = {}) => ({
    added: Object.keys(b).filter((k) => !Object.hasOwn(a, k)),
    changed: Object.keys(b).filter(
      (k) =>
        Object.hasOwn(a, k) && JSON.stringify(a[k]) !== JSON.stringify(b[k]),
    ),
    removed: Object.keys(a).filter((k) => !Object.hasOwn(b, k)),
  });
  return {
    nodes: diff(before.nodes, after.nodes),
    links: diff(before.links, after.links),
    scenarios: diff(before.scenarios, after.scenarios),
    behaviors: diff(before.behaviors, after.behaviors),
  };
}
export function cardMetrics(mode = "en") {
  return mode.includes("-")
    ? { width: 280, height: 180, scaleX: 1.3, scaleY: 1.3 }
    : { width: 212, height: 132, scaleX: 1, scaleY: 1 };
}
export function layoutNodes(nodes, context, mode = "en") {
  const metrics = cardMetrics(mode),
    offsets = Object.create(null);
  let offset = 0;
  if (context === "all") {
    for (const c of [...new Set(nodes.map(([, n]) => n.context))]) {
      offsets[c] = offset;
      offset +=
        Math.max(
          ...nodes.filter(([, n]) => n.context === c).map(([, n]) => n.y),
        ) + 260;
    }
  }
  return nodes.map(([id, n]) => [
    id,
    {
      ...n,
      x: n.x * metrics.scaleX,
      y: (n.y + (offsets[n.context] || 0)) * metrics.scaleY,
    },
  ]);
}
export function cardIntersectsViewport(node, metrics, view, padding = 120) {
  if (view.width <= 0 || view.height <= 0) return false;
  const left = view.x + node.x * view.scale;
  const top = view.y + node.y * view.scale;
  return left <= view.width + padding && top <= view.height + padding &&
    left + metrics.width * view.scale >= -padding &&
    top + (node.cardHeight ?? metrics.height) * view.scale >= -padding;
}
export function cardAccessibleName(node) {
  const parts = languages().length === 1
    ? [t(node.kind), label(node.name), label(node.description)]
    : languages().flatMap(lang => [tFor(node.kind, lang),
      node.name?.[lang] ?? tFor("missing_translation", lang), node.description?.[lang] ?? ""]);
  if (node.kind === "read_model")
    parts.push(...Object.entries(node.properties || {}).slice(0, 2).map(([key, value]) => `${key}: ${value}`));
  return parts.filter(Boolean).join(" · ");
}
export function moduleForNode(id, files) {
  const escaped = id.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const re = new RegExp(`(?:"${escaped}"|\\b${escaped})\\s*[:=]\\s*\\{`);
  return (
    Object.keys(files).find(
      (file) => file !== "schema.k" && re.test(files[file]),
    ) ?? null
  );
}
export const icons = {
  principal: "◎",
  intent: "↗",
  command: "⌘",
  event: "ϟ",
  service: "⬡",
  aggregate: "▤",
  entity: "▦",
  api: "⇄",
  view: "▣",
  read_model: "▥",
  policy: "◇",
  value_object: "⬟",
  external_system: "⇥",
  event_handler: "↳",
};
export function element(tag, className, text) {
  const el = document.createElement(tag);
  if (className) el.className = className;
  if (text !== undefined) el.textContent = text;
  return el;
}
const svgNS = "http://www.w3.org/2000/svg";
function svg(tag, attrs = {}) {
  const el = document.createElementNS(svgNS, tag);
  for (const [k, v] of Object.entries(attrs)) el.setAttribute(k, v);
  return el;
}
export function createNodeCard(id, node, {metrics=cardMetrics(locale), selected=null, diff=null, onSelect=()=>{},deferDetails=false}={}) {
  const bilingual=languages().length===2;
  const b = element(
    "button",
    `graph-node ${node.kind}${bilingual ? " bilingual" : ""}`,
  );
  b.style.width = `${metrics.width}px`;
  b.style.height = `${metrics.height}px`;
  b.type = "button";
  b.dataset.id = id;
  b.style.left = `${node.x}px`;
  b.style.top = `${node.y}px`;
  b.setAttribute("aria-pressed", String(id === selected));
  if (id === selected) b.classList.add("selected");
  if (diff?.nodes.added.includes(id)) b.classList.add("added");
  if (diff?.nodes.changed.includes(id)) b.classList.add("changed");
  if (deferDetails) b.setAttribute("aria-label", cardAccessibleName(node));
  else appendNodeDetails(b, node);
  b.addEventListener("click",()=>onSelect(id));
  return b;
}

function appendNodeDetails(b, node) {
  const bilingual = languages().length === 2;
  const kind = element("span", "node-type");
  kind.append(
    element("span", "node-icon", icons[node.kind] || "◇"),
    element("span", "", t(node.kind)),
  );
  b.append(kind);
  if (bilingual) {
    const columns = element("span", "node-columns");
    for (const part of localizedEntries(node.name)) {
      const column = element("span", "node-copy");
      column.lang = part.lang;
      column.append(
        element(
          "span",
          "node-language",
          part.lang === "ja" ? "日本語" : "English",
        ),
      );
      const name = element(
        "span",
        "node-name",
        part.text ?? t("missing_translation"),
      );
      if (part.text === null) {
        name.classList.add("translation-missing");
        name.lang = primaryLocale();
      }
      column.append(name);
      if (node.description?.[part.lang])
        column.append(
          element("span", "node-description", node.description[part.lang]),
        );
      columns.append(column);
    }
    b.append(columns);
    kind.lastChild.textContent = languages()
      .map((lang) => tFor(node.kind, lang))
      .join(" · ");
  } else {
    const name = element("span", "node-name", label(node.name));
    name.lang = node.name?.[primaryLocale()] ? primaryLocale() : "en";
    const description = element(
      "span",
      "node-description",
      label(node.description),
    );
    description.lang = node.description?.[primaryLocale()]
      ? primaryLocale()
      : "en";
    b.append(name, description);
  }
  if(node.kind==='read_model'&&Object.keys(node.properties||{}).length) {
    const data=element('span','node-data');
    for(const [key,value] of Object.entries(node.properties).slice(0,2)) {
      data.append(element('span','node-data-key',key),element('span','node-data-value',value));
    }
    b.append(data);b.classList.add('with-data');
    for(const description of b.querySelectorAll('.node-description'))description.classList.add('sr-only');
  }
}

// Decorative model previews: no authored HTML or interactive form controls.
export function createSketch(sketch,{preview=false}={}) {
  const root=element('span',`ui-sketch${preview?' sketch-preview':''}`);
  const columns=element('span','sketch-columns');
  columns.style.gridTemplateColumns=`repeat(${languages().length},minmax(0,1fr))`;
  for(const lang of languages()){
    const column=element('span','sketch-column');column.lang=lang;
    const title=element('span','sketch-title',sketch.title?.[lang]??tFor('missing_translation',lang));
    title.title=title.textContent;column.append(title);
    const elements=preview?sketch.elements.slice(0,3):sketch.elements;
    for(const item of elements){
      const row=element('span',`sketch-element sketch-${item.kind}`);row.dataset.sketchElement=item.id;
      const label=element('span','sketch-label',item.label?.[lang]??tFor('missing_translation',lang));
      label.title=label.textContent;row.append(label);
      if(item.kind==='field'||item.value?.[lang]){
        const value=element('span','sketch-value',item.value?.[lang]??'');value.title=value.textContent;row.append(value);
      }
      column.append(row);
    }
    if(preview&&sketch.elements.length>3)column.append(element('span','sketch-more',tFor('sketch_more',lang).replace('{n}',String(sketch.elements.length-3))));
    columns.append(column);
  }
  root.append(columns);return root;
}

export function createLinks(model,nodes,metrics,{markerId="arrow",showLabels=true,labelOffsets=null}={}) {
  const bilingual=languages().length===2;
  const nodeMap = new Map(nodes);
  const links = Object.entries(model.links).filter(
    ([, l]) => nodeMap.has(l.from) && nodeMap.has(l.to),
  );
  const layer = svg("svg", {
    class: "links",
    width: 1,
    height: 1,
    "aria-hidden": "true",
  });
  const defs = svg("defs"),
    marker = svg("marker", {
      id: markerId,
      viewBox: "0 0 10 10",
      refX: 9,
      refY: 5,
      markerWidth: 5,
      markerHeight: 5,
      orient: "auto-start-reverse",
    });
  marker.append(svg("path", { d: "M 0 0 L 10 5 L 0 10 z", fill: "#9cab97" }));
  defs.append(marker);
  layer.append(defs);
  for (const [id, link] of links) {
    const a = nodeMap.get(link.from),
      b = nodeMap.get(link.to);
    const ah=a.cardHeight??metrics.height,bh=b.cardHeight??metrics.height;
    let ax, ay, bx, by, d;
    if (link.from === link.to) {
      ax = bx = a.x + metrics.width;
      ay = a.y + ah * 0.3;
      by = a.y + ah * 0.7;
      d = `M${ax},${ay} C${ax + 48},${ay} ${bx + 48},${by} ${bx},${by}`;
    } else if (Math.abs(a.y - b.y) < 90) {
      const forward = b.x > a.x;
      ax = a.x + (forward ? metrics.width : 0);
      ay = a.y + ah / 2;
      bx = b.x + (forward ? 0 : metrics.width);
      by = b.y + bh / 2;
      const mid = (ax + bx) / 2;
      d = `M${ax},${ay} C${mid},${ay} ${mid},${by} ${bx},${by}`;
    } else {
      const down = b.y > a.y;
      ax = a.x + metrics.width / 2;
      ay = a.y + (down ? ah : 0);
      bx = b.x + metrics.width / 2;
      by = b.y + (down ? 0 : bh);
      const mid = (ay + by) / 2;
      d = `M${ax},${ay} C${ax},${mid} ${bx},${mid} ${bx},${by}`;
    }
    layer.append(
      svg("path", { d, class: "link-path", "marker-end": `url(#${markerId})` }),
    );
    if (showLabels) {
      const text = svg("text", {
        x: (ax + bx) / 2 + (link.from === link.to ? 40 : ax === bx ? 9 : 0),
        y: (ay + by) / 2 - 8 + (labelOffsets?.get(id)??0),
        "text-anchor": ax === bx ? "start" : "middle",
        class: "link-label",
      });
      if (bilingual) {
        const entries = localizedEntries(link.label).filter(
          (part) => part.text,
        );
        entries.forEach((part, index) => {
          const line = svg("tspan", {
            x: text.getAttribute("x"),
            dy: index ? 13 : 0,
            lang: part.lang,
          });
          line.textContent = part.text;
          text.append(line);
        });
      } else text.textContent = label(link.label);
      layer.append(text);
    }
  }
  return {layer,links};
}

export function createGraph({ onSelect }) {
  const canvas = document.querySelector("#canvas"),
    world = document.querySelector("#graph-world");
  let metrics = cardMetrics(locale);
  let viewport = null;
  let viewSize = {width: 0, height: 0};
  let cards = [];
  let deferDetails = false;
  let nodes = [],
    scale = 1,
    x = 0,
    y = 0,
    drag = null,
    selected = null;
  const controls = document.querySelector(".zoom-controls");
  controls.replaceChildren();
  const minus = element("button", "", "−"),
    plus = element("button", "", "+"),
    out = element("output");
  minus.id = "zoom-out";
  plus.id = "zoom-in";
  controls.append(minus, out, plus);
  minus.addEventListener("click", () => zoom(0.8));
  plus.addEventListener("click", () => zoom(1.25));
  function transform() {
    world.style.transform = `translate(${x}px,${y}px) scale(${scale})`;
    out.textContent = `${Math.round(scale * 100)}%`;
    updateDetails();
  }
  function updateDetails() {
    if (!deferDetails) return;
    const view = {...viewSize, x, y, scale};
    const focused = document.activeElement;
    for (const card of cards) {
      const wanted = card.id === selected || card.element === focused ||
        cardIntersectsViewport(card.node, metrics, view);
      if (wanted === card.detailed) continue;
      if (wanted) appendNodeDetails(card.element, card.node);
      else {
        card.element.replaceChildren();
        card.element.classList.remove('with-data');
      }
      card.detailed = wanted;
    }
  }
  function revealFocus() {
    const card = cards.find(card => card.element === document.activeElement);
    if (!card || cardIntersectsViewport(card.node, metrics, {...viewSize, x, y, scale}, 0)) return;
    x = viewSize.width / 2 - (card.node.x + metrics.width / 2) * scale;
    y = viewSize.height / 2 - (card.node.y + metrics.height / 2) * scale;
    canvas.scrollLeft = canvas.scrollTop = 0;
    transform();
  }
  function zoom(
    factor,
    cx = canvas.clientWidth / 2,
    cy = canvas.clientHeight / 2,
  ) {
    const next = Math.max(0.15, Math.min(2, scale * factor));
    x = cx - ((cx - x) * next) / scale;
    y = cy - ((cy - y) * next) / scale;
    scale = next;
    transform();
  }
  function fit() {
    if (!nodes.length) return;
    const {width, height} = viewport ?? {width: canvas.clientWidth, height: canvas.clientHeight};
    viewSize = {width, height};
    viewport = null;
    const minX = Math.min(...nodes.map(([, n]) => n.x)),
      minY = Math.min(...nodes.map(([, n]) => n.y));
    const maxX = Math.max(...nodes.map(([, n]) => n.x + metrics.width)),
      maxY = Math.max(...nodes.map(([, n]) => n.y + metrics.height));
    scale = Math.min(
      1.15,
      Math.max(
        0.15,
        Math.min(
          (width - 70) / (maxX - minX),
          (height - 100) / (maxY - minY),
        ),
      ),
    );
    x = (width - (maxX - minX) * scale) / 2 - minX * scale;
    y = (height - (maxY - minY) * scale) / 2 - minY * scale - 12;
    transform();
    revealFocus();
  }
  function select(id) {
    selected = id;
    world.querySelectorAll(".graph-node").forEach((el) => {
      const active = el.dataset.id === id;
      el.classList.toggle("selected", active);
      el.setAttribute("aria-pressed", String(active));
    });
    updateDetails();
  }
  function render(model, filters, diff) {
    metrics = cardMetrics(locale);
    nodes = layoutNodes(visibleNodes(model, filters), filters.context, locale);
    cards = [];
    deferDetails = nodes.length > 250;
    world.replaceChildren();
    // Measure before inserting cards to avoid laying out the unscaled graph.
    viewport = {width: canvas.clientWidth, height: canvas.clientHeight};
    viewSize = viewport;
    minus.setAttribute("aria-label", t("zoom_out"));
    plus.setAttribute("aria-label", t("zoom_in"));
    const {layer,links}=createLinks(model,nodes,metrics,{showLabels:document.querySelector("#show-labels").checked});
    world.append(layer);
    const fragment = document.createDocumentFragment();
    for (const [id,node] of nodes) {
      const element = createNodeCard(id,node,{
        metrics,selected,diff,deferDetails,onSelect:(value)=>{select(value);onSelect(value);}
      });
      const card = {id,node,element,detailed:!deferDetails};
      cards.push(card);
      element.addEventListener('focus',()=>{revealFocus();updateDetails();});
      fragment.append(element);
    }
    world.append(fragment);
    updateDetails();
    document.querySelector("#empty-state").hidden = nodes.length > 0;
    return { nodes: nodes.length, links: links.length };
  }
  canvas.addEventListener("pointerdown", (e) => {
    if (e.target.closest("button")) return;
    drag = { id: e.pointerId, x: e.clientX, y: e.clientY, px: x, py: y };
    canvas.setPointerCapture(e.pointerId);
  });
  canvas.addEventListener("pointermove", (e) => {
    if (!drag) return;
    x = drag.px + e.clientX - drag.x;
    y = drag.py + e.clientY - drag.y;
    transform();
  });
  canvas.addEventListener("pointerup", () => (drag = null));
  canvas.addEventListener("pointercancel", () => (drag = null));
  canvas.addEventListener(
    "wheel",
    (e) => {
      e.preventDefault();
      if (e.ctrlKey || e.metaKey) {
        const r = canvas.getBoundingClientRect();
        zoom(
          Math.exp(-e.deltaY * 0.008),
          e.clientX - r.left,
          e.clientY - r.top,
        );
      } else {
        x -= e.deltaX;
        y -= e.deltaY;
        transform();
      }
    },
    { passive: false },
  );
  canvas.addEventListener("keydown", (e) => {
    if (e.target !== canvas) return;
    const moves = {
      ArrowLeft: [50, 0],
      ArrowRight: [-50, 0],
      ArrowUp: [0, 50],
      ArrowDown: [0, -50],
    };
    if (moves[e.key]) {
      e.preventDefault();
      x += moves[e.key][0];
      y += moves[e.key][1];
      transform();
    }
    if (e.key === "+" || e.key === "=") zoom(1.2);
    if (e.key === "-") zoom(0.8);
    if (e.key === "0") fit();
  });
  new ResizeObserver(() => { viewport = null; fit(); }).observe(canvas);
  return { render, fit, select, clear() {viewport=null;nodes=[];cards=[];world.replaceChildren();}, pan(dx,dy) { x+=dx; y+=dy; transform(); } };
}
