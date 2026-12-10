import { t, label } from "./i18n.js";
export function visibleNodes(
  model,
  { context = "all", intent = "", search = "" } = {},
) {
  const q = search.toLocaleLowerCase().trim();
  return Object.entries(model.nodes).filter(
    ([id, n]) =>
      (context === "all" || n.context === context) &&
      (!intent || n.intent === intent || id === intent) &&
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
  };
}
export function layoutNodes(nodes, context) {
  if (context !== "all") return nodes.map(([id, n]) => [id, { ...n }]);
  let offset = 0;
  const offsets = Object.create(null);
  for (const c of [...new Set(nodes.map(([, n]) => n.context))]) {
    offsets[c] = offset;
    const group = nodes.filter(([, n]) => n.context === c);
    offset += Math.max(...group.map(([, n]) => n.y)) + 260;
  }
  return nodes.map(([id, n]) => [id, { ...n, y: n.y + offsets[n.context] }]);
}
export function moduleForNode(id, files) {
  const escaped = id.replace(/[.*+?^${}()|[\]\\]/g, "\\$&");
  const re = new RegExp(`(?:"${escaped}"|\\b${escaped})\\s*:\\s*\\{`);
  return (
    Object.keys(files).find(
      (file) => file !== "schema.cue" && re.test(files[file]),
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
  policy: "◇",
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
export function createGraph({ onSelect }) {
  const canvas = document.querySelector("#canvas"),
    world = document.querySelector("#graph-world");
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
    const minX = Math.min(...nodes.map(([, n]) => n.x)),
      minY = Math.min(...nodes.map(([, n]) => n.y));
    const maxX = Math.max(...nodes.map(([, n]) => n.x + 212)),
      maxY = Math.max(...nodes.map(([, n]) => n.y + 132));
    scale = Math.min(
      1.15,
      Math.max(
        0.15,
        Math.min(
          (canvas.clientWidth - 70) / (maxX - minX),
          (canvas.clientHeight - 100) / (maxY - minY),
        ),
      ),
    );
    x = (canvas.clientWidth - (maxX - minX) * scale) / 2 - minX * scale;
    y = (canvas.clientHeight - (maxY - minY) * scale) / 2 - minY * scale - 12;
    transform();
  }
  function select(id) {
    selected = id;
    world.querySelectorAll(".graph-node").forEach((el) => {
      const active = el.dataset.id === id;
      el.classList.toggle("selected", active);
      el.setAttribute("aria-pressed", String(active));
    });
  }
  function render(model, filters, diff) {
    nodes = layoutNodes(visibleNodes(model, filters), filters.context);
    world.replaceChildren();
    minus.setAttribute("aria-label", t("zoom_out"));
    plus.setAttribute("aria-label", t("zoom_in"));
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
        id: "arrow",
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
    for (const [, link] of links) {
      const a = nodeMap.get(link.from),
        b = nodeMap.get(link.to);
      let ax, ay, bx, by, d;
      if (Math.abs(a.y - b.y) < 90) {
        const forward = b.x > a.x;
        ax = a.x + (forward ? 212 : 0);
        ay = a.y + 66;
        bx = b.x + (forward ? 0 : 212);
        by = b.y + 66;
        const mid = (ax + bx) / 2;
        d = `M${ax},${ay} C${mid},${ay} ${mid},${by} ${bx},${by}`;
      } else {
        const down = b.y > a.y;
        ax = a.x + 106;
        ay = a.y + (down ? 132 : 0);
        bx = b.x + 106;
        by = b.y + (down ? 0 : 132);
        const mid = (ay + by) / 2;
        d = `M${ax},${ay} C${ax},${mid} ${bx},${mid} ${bx},${by}`;
      }
      layer.append(
        svg("path", { d, class: "link-path", "marker-end": "url(#arrow)" }),
      );
      if (document.querySelector("#show-labels").checked) {
        const text = svg("text", {
          x: (ax + bx) / 2 + (ax === bx ? 9 : 0),
          y: (ay + by) / 2 - 8,
          "text-anchor": ax === bx ? "start" : "middle",
          class: "link-label",
        });
        text.textContent = label(link.label);
        layer.append(text);
      }
    }
    world.append(layer);
    const fragment = document.createDocumentFragment();
    for (const [id, node] of nodes) {
      const b = element("button", `graph-node ${node.kind}`);
      b.type = "button";
      b.dataset.id = id;
      b.style.left = `${node.x}px`;
      b.style.top = `${node.y}px`;
      b.setAttribute("aria-pressed", String(id === selected));
      if (id === selected) b.classList.add("selected");
      if (diff?.nodes.added.includes(id)) b.classList.add("added");
      if (diff?.nodes.changed.includes(id)) b.classList.add("changed");
      const kind = element("span", "node-type");
      kind.append(
        element("span", "node-icon", icons[node.kind] || "◇"),
        element("span", "", t(node.kind)),
      );
      b.append(
        kind,
        element("span", "node-name", label(node.name)),
        element("span", "node-description", label(node.description)),
      );
      b.addEventListener("click", () => {
        select(id);
        onSelect(id);
      });
      fragment.append(b);
    }
    world.append(fragment);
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
  new ResizeObserver(() => fit()).observe(canvas);
  return { render, fit, select };
}
