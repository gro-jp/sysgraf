import { test } from "node:test";
import assert from "node:assert/strict";
import {
  visibleNodes,
  diffModels,
  layoutNodes,
  moduleForNode,
} from "../../static/graph.js";
const model = {
  contexts: { a: { en: "A" }, b: { en: "B" } },
  nodes: {
    p: { name: { en: "Patient" }, context: "a", intent: "login", x: 0, y: 0 },
    login: {
      name: { en: "Sign in" },
      context: "a",
      intent: "login",
      x: 260,
      y: 0,
    },
    book: { name: { en: "Book" }, context: "b", intent: "book", x: 0, y: 0 },
  },
  links: { one: { from: "p", to: "login" } },
};
test("context, intent and search filters compose", () => {
  assert.deepEqual(
    visibleNodes(model, {
      context: "a",
      intent: "login",
      search: "patient",
    }).map(([id]) => id),
    ["p"],
  );
  assert.equal(visibleNodes(model, { context: "all" }).length, 3);
  assert.equal(
    visibleNodes(model, { context: "a", search: "nothing" }).length,
    0,
  );
});
test("diff reports added, changed and removed elements and links", () => {
  const next = structuredClone(model);
  delete next.nodes.book;
  next.nodes.p.x = 5;
  next.nodes.new = { name: { en: "New" } };
  next.links.two = { from: "login", to: "new" };
  const diff = diffModels(model, next);
  assert.deepEqual(diff.nodes, {
    added: ["new"],
    changed: ["p"],
    removed: ["book"],
  });
  assert.deepEqual(diff.links, { added: ["two"], changed: [], removed: [] });
});
test("all-context layout separates boundaries without mutating source", () => {
  const nodes = layoutNodes(visibleNodes(model, { context: "all" }), "all");
  assert.ok(
    nodes.find(([id]) => id === "book")[1].y >
      nodes.find(([id]) => id === "p")[1].y,
  );
  assert.equal(model.nodes.book.y, 0);
});
test("module lookup supports JSON-style and KCL-style identifiers", () => {
  assert.equal(
    moduleForNode("p", { "identity.k": 'nodes: {p: {kind: "principal"}}' }),
    "identity.k",
  );
  assert.equal(
    moduleForNode("login", { "identity.k": '"login": {"kind": "intent"}' }),
    "identity.k",
  );
  assert.equal(moduleForNode("unknown", {}), null);
});
test("model IDs that match JavaScript prototype names remain ordinary IDs", () => {
  const before = { nodes: {}, links: {} };
  const after = {
    nodes: JSON.parse(
      '{"__proto__":{"context":"__proto__","x":0,"y":0},"constructor":{"context":"constructor","x":0,"y":0}}',
    ),
    links: {},
  };
  assert.deepEqual(diffModels(before, after).nodes.added, [
    "__proto__",
    "constructor",
  ]);
  const placed = layoutNodes(Object.entries(after.nodes), "all");
  assert.ok(placed.every(([, node]) => Number.isFinite(node.y)));
});

test("bilingual layout makes room for paired cards without changing saved coordinates", () => {
  const original = structuredClone(model);
  const single = layoutNodes(visibleNodes(model, { context: "a" }), "a", "en");
  const paired = layoutNodes(
    visibleNodes(model, { context: "a" }),
    "a",
    "en-ja",
  );
  assert.ok(
    paired.find(([id]) => id === "login")[1].x >
      single.find(([id]) => id === "login")[1].x,
  );
  assert.deepEqual(
    layoutNodes(visibleNodes(model, { context: "a" }), "a", "ja-en"),
    paired,
  );
  assert.deepEqual(model, original);
});
test("module lookup recognizes KCL assignment as well as union", () => {
  assert.equal(moduleForNode("patient", {"care.k": 'nodes: {patient = {kind = "principal"}}'}), "care.k");
});
