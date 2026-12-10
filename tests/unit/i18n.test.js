import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { messages, t, label, setLocale, translate } from "../../static/i18n.js";
globalThis.document = { documentElement: { lang: "" } };
globalThis.localStorage = { setItem() {} };
test("every interface key has complete English and Japanese text", () => {
  for (const [k, v] of Object.entries(messages)) {
    assert.equal(v.length, 2, k);
    assert.ok(
      v.every((s) => typeof s === "string" && s.length > 0),
      k,
    );
  }
  const ui = readFileSync(new URL("../../src/ui.rs", import.meta.url), "utf8");
  for (const match of ui.matchAll(
    /(?:\bt\(|data-i18n(?:-aria|-placeholder)?=)"([a-z_]+)"/g,
  ))
    assert.ok(messages[match[1]], match[1]);
});
test("locales, substitutions and model fallback are deterministic", () => {
  setLocale("ja");
  assert.equal(t("save"), "モジュールを保存");
  assert.equal(label({ en: "Fallback" }), "Fallback");
  assert.equal(label({ en: "English", ja: "日本語" }), "日本語");
  assert.equal(label("literal"), "literal");
  assert.equal(label(null), "");
  assert.equal(t("elements", { n: 2, l: 1 }), "要素 2 · 接続 1");
  assert.equal(t("unknown"), "unknown");
  setLocale("unsupported");
  assert.equal(t("save"), "Save module");
  assert.equal(document.documentElement.lang, "en");
});
test("translation updates text, placeholders, and accessible labels without HTML", () => {
  const text = { dataset: { i18n: "save" } },
    placeholder = { dataset: { i18nPlaceholder: "search" } },
    aria = {
      dataset: { i18nAria: "details" },
      setAttribute(k, v) {
        this[k] = v;
      },
    };
  const root = {
    querySelectorAll(s) {
      return s === "[data-i18n]"
        ? [text]
        : s === "[data-i18n-placeholder]"
          ? [placeholder]
          : [aria];
    },
  };
  translate(root);
  assert.equal(text.textContent, "Save module");
  assert.equal(placeholder.placeholder, "Find in this model…");
  assert.equal(aria["aria-label"], "Element details");
});
test("document title follows the selected interface language", () => {
  setLocale("ja");
  assert.equal(document.title, "SysGraf · 意図から描くアーキテクチャ");
  setLocale("en");
  assert.equal(document.title, "SysGraf · Architecture, with intent");
});
