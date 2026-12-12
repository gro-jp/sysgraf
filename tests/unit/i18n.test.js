import { test } from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { messages, t, label, setLocale, translate, localizedEntries } from "../../static/i18n.js";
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

test("bilingual modes preserve ordering while interface language follows the first locale", () => {
  setLocale("en-ja");
  assert.equal(document.documentElement.lang, "en");
  assert.equal(t("save"), "Save module");
  assert.equal(label({ en: "Patient", ja: "患者" }), "Patient / 患者");
  setLocale("ja-en");
  assert.equal(document.documentElement.lang, "ja");
  assert.equal(t("save"), "モジュールを保存");
  assert.equal(label({ en: "Patient", ja: "患者" }), "患者 / Patient");
  assert.equal(label({ en: "Only English" }), "Only English");
  setLocale("en");
});

test('bilingual entries preserve absent translations explicitly', () => {
  setLocale('en-ja');
  assert.deepEqual(localizedEntries({en:'Patient'}),[{lang:'en',text:'Patient'},{lang:'ja',text:null}]);
  setLocale('ja-en');
  assert.deepEqual(localizedEntries({en:'Patient',ja:'患者'}),[{lang:'ja',text:'患者'},{lang:'en',text:'Patient'}]);
  setLocale('en');
});

test('all application error codes have localized summaries',()=>{
  for(const file of ['../../src/lib.rs','../../src/automation.rs','../../src/projects.rs','../../src/interviews.rs']) {
    const source=readFileSync(new URL(file,import.meta.url),'utf8');
    for(const match of source.matchAll(/fail\(\s*"([a-z_]+)"/g))assert.ok(messages[match[1]],match[1]);
  }
});

test('DDD concept types and subscription errors have bilingual labels',()=>{
  for(const key of ['value_object','external_system','event_handler','invalid_event_handler']){
    for(const locale of ['en','ja','en-ja','ja-en']){
      setLocale(locale);
      assert.notEqual(t(key),key);
    }
  }
});

test('code generation errors retain complete English and Japanese summaries',()=>{
  const keys=new Set(['spec_review_required']);
  for(const file of ['generation.rs','generation_runtime.rs','generation_jobs.rs']){
    const source=readFileSync(new URL(`../../src/${file}`,import.meta.url),'utf8');
    for(const match of source.matchAll(/"(generation_[a-z_]+)"/g))keys.add(match[1]);
  }
  for(const key of keys)assert.ok(messages[key]?.every(text=>typeof text==='string'&&text.length),key);
});

test('shared assistant actions and explanations do not misidentify the selected provider',()=>{
  for(const key of ['offline_write','assistant_intro','interview_intro','codex_note','spec_generate','spec_output','generation_output','gen_requirements','busy','decision_rationale_note','codex_output']) {
    assert.ok(messages[key]);
    for(const text of messages[key])assert.doesNotMatch(text,/Codex/,key);
  }
});

test("model evaluation size errors explain the limit in both interface languages", () => {
  for (const locale of ["en", "ja", "en-ja", "ja-en"]) {
    setLocale(locale);
    assert.match(t("model_input_limit"), /16 MiB/);
    assert.notEqual(t("model_input_limit"), "model_input_limit");
  }
  setLocale("en");
});
