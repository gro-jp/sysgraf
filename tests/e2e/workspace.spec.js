import { test, expect } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";
test.beforeEach(async ({ page }) => {
  await page.goto("/projects/demo");
  await expect(page.locator(".graph-node")).toHaveCount(8);
});
test("explores contexts, details, intent focus and accessible outline", async ({
  page,
}) => {
  await page
    .getByRole("button", { name: "Principal Patient", exact: false })
    .click();
  await expect(page.locator("#detail-content")).toContainText(
    "A person accessing their care.",
  );
  await page
    .locator("#contexts")
    .getByRole("button", { name: /Appointments/ })
    .click();
  await expect(page.locator(".graph-node")).toHaveCount(7);
  await page.getByRole("button", { name: "Outline", exact: true }).click();
  await expect(page.locator("#outline tbody tr")).toHaveCount(7);
  await page.locator("#search").fill("reserve");
  await expect(page.locator("#outline tbody tr")).toHaveCount(3);
  await expect(page.locator("#outline")).toContainText("Book an appointment");
});
test("localizes every UI label and model label, retaining language after reload", async ({
  page,
}) => {
  await page.locator("#locale").selectOption("ja");
  await expect(page.locator("html")).toHaveAttribute("lang", "ja");
  await expect(page.locator("#context-title")).toHaveText("認証とアクセス");
  await expect(
    page.getByRole("button", { name: "アシスタントに相談" }),
  ).toBeVisible();
  await page.reload();
  await expect(page.locator("#locale")).toHaveValue("ja");
  await expect(page.locator(".graph-node")).toHaveCount(8);
});
test("validates invalid source without changing saved graph; retains drafts", async ({
  page,
}) => {
  await page.locator("#open-source").click();
  await expect(
    page.getByRole("dialog", { name: "KCL workspace" }),
  ).toBeVisible();
  await page
    .locator("#kcl-editor")
    .fill("model: Project invalid: [");
  await page.getByRole("button", { name: "Validate & preview" }).click();
  await expect(page.locator("#validation-result")).toContainText(
    "KCL validation failed",
  );
  await page.locator("#close-source").click();
  await page.reload();
  await expect(page.locator(".graph-node")).toHaveCount(8);
  await page.locator("#open-source").click();
  await expect(page.locator("#kcl-editor")).toHaveValue(
    "model: Project invalid: [",
  );
});
test("keyboard can select nodes and escape assistant; no serious accessibility violations", async ({
  page,
}) => {
  await page.locator(".graph-node").first().focus();
  await page.keyboard.press("Enter");
  await expect(page.locator("#detail-content h3")).toBeVisible();
  await page.locator("#open-chat").click();
  await expect(page.locator("#assistant-engine")).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(page.locator("#chat-panel")).toBeHidden();
  const result = await new AxeBuilder({ page })
    .withTags(["wcag2a", "wcag2aa", "wcag21aa"])
    .analyze();
  expect(result.violations).toEqual([]);
});
test("responsive layout fits mobile and source editor remains usable", async ({
  page,
}) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await expect(page.locator("#open-source")).toBeVisible();
  expect(
    await page.evaluate(
      () => document.documentElement.scrollWidth <= window.innerWidth,
    ),
  ).toBe(true);
  await page.locator("#open-source").click();
  await expect(page.locator("#kcl-editor")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.locator("#source-dialog")).not.toBeVisible();
});
test("service worker caches shell but does not cache API writes", async ({
  page,
}) => {
  await page.evaluate(() => navigator.serviceWorker.ready);
  const keys = await page.evaluate(async () => {
    const names = (await caches.keys()).filter(name => name.startsWith("sysgraf-shell-"));
    if(names.length !== 1) throw new Error("Expected one active shell cache");
    const cache = await caches.open(names[0]);
    return (await cache.keys()).map((r) => new URL(r.url).pathname);
  });
  expect(keys).toContain("/static/app.js");
  expect(keys.some((k) => k.startsWith("/api/"))).toBe(false);
});
test("valid source saves, survives reload, and has a restorable history", async ({
  page,
  request,
}) => {
  const original = await (await request.get("/api/workspace")).json();
  try {
    await page.locator("#open-source").click();
    await page
      .locator("#kcl-editor")
      .fill(
        original.files["identity.k"] + "\n# browser persistence check\n",
      );
    await page.locator("#save-source").click();
    await expect(page.locator("#validation-result")).toContainText(
      "Module saved",
    );
    await page.reload();
    await page.locator("#open-source").click();
    await expect(page.locator("#kcl-editor")).toHaveValue(
      /browser persistence check/,
    );
    await page.locator("#history").click();
    await expect(page.locator("#small-content button")).not.toHaveCount(0);
    await page.locator("#small-content button").first().click();
    await expect(page.locator("#draft-state")).toHaveText("Unsaved draft");
  } finally {
    const current = await (await request.get("/api/workspace")).json();
    await request.post("/api/save", {
      data: {
        file: "identity.k",
        source: original.files["identity.k"],
        revision: current.revision,
      },
    });
  }
});
test("proposal previews, applies, persists and redraws links", async ({
  page,
  request,
}) => {
  test.skip(
    !process.env.SYSGRAF_TEST_CODEX,
    "Requires isolated fixture Codex server; real provider smoke is separate.",
  );
  const original = await (await request.get("/api/workspace")).json();
  try {
    await page.locator("#open-chat").click();
    await page.locator("#chat-input").fill("Add a passkey verifier");
    await page.locator("#send-chat").click();
    await expect(page.locator("#proposal-banner")).toBeVisible({
      timeout: 20000,
    });
    await expect(page.locator(".graph-node")).toHaveCount(9);
    await expect(page.locator(".graph-node.added")).toHaveCount(1);
    expect((await (await request.get("/api/workspace")).json()).revision).toBe(
      original.revision,
    );
    await page.locator("#close-chat").click();
    await page.locator("#apply-proposal").click();
    await expect(page.locator("#proposal-banner")).toBeHidden();
    await page.reload();
    await expect(page.locator(".graph-node")).toHaveCount(9);
    await expect(page.locator("#model-count")).toContainText("8 links");
  } finally {
    const current = await (await request.get("/api/workspace")).json();
    await request.post("/api/save", {
      data: {
        file: "identity.k",
        source: original.files["identity.k"],
        revision: current.revision,
      },
    });
  }
});
test("proposal discard leaves disk untouched", async ({ page, request }) => {
  test.skip(!process.env.SYSGRAF_TEST_CODEX, "Requires fixture Codex server");
  const original = await (await request.get("/api/workspace")).json();
  await page.locator("#open-chat").click();
  await page.locator("#chat-input").fill("Add a verifier");
  await page.locator("#send-chat").click();
  await expect(page.locator("#proposal-banner")).toBeVisible({
    timeout: 20000,
  });
  await page.locator("#close-chat").click();
  await page.locator("#discard-proposal").click();
  await expect(page.locator(".graph-node")).toHaveCount(8);
  expect((await (await request.get("/api/workspace")).json()).revision).toBe(
    original.revision,
  );
});
test("new module creates a draft and schema cannot be edited", async ({
  page,
}) => {
  await page.locator("#new-module").click();
  await page.locator("#small-input").fill("billing.k");
  await page.locator("#small-submit").click();
  await expect(page.locator("#source-file")).toHaveValue("billing.k");
  await expect(page.locator("#draft-state")).toHaveText("Unsaved draft");
  await page.locator("#source-file").selectOption("schema.k");
  await expect(page.locator("#kcl-editor")).toHaveAttribute("readonly", "");
  await expect(page.locator("#save-source")).toBeDisabled();
});
test("export downloads source, zoom controls change scale and labels toggle", async ({
  page,
}) => {
  const download = page.waitForEvent("download");
  await page.locator("#export").click();
  expect((await download).suggestedFilename()).toBe("identity.k");
  const initial = await page.locator(".zoom-controls output").textContent();
  await page.locator("#zoom-in").click();
  await expect(page.locator(".zoom-controls output")).not.toHaveText(initial);
  await page.locator("#show-labels").uncheck();
  await expect(page.locator(".link-label")).toHaveCount(0);
  await page.locator("#show-labels").check();
  await expect(page.locator(".link-label")).toHaveCount(7);
});
test("offline reload shows the last loaded graph and disallows saving", async ({
  page,
  context,
}) => {
  await page.evaluate(() => navigator.serviceWorker.ready);
  await page.reload();
  await expect(page.locator(".graph-node")).toHaveCount(8);
  await context.setOffline(true);
  await page.reload();
  await expect(page.locator(".graph-node")).toHaveCount(8);
  await page.locator("#open-source").click();
  await expect(page.locator("#save-source")).toBeDisabled();
  await context.setOffline(false);
  await expect(page.locator("#open-chat")).toBeEnabled();
  await expect.poll(()=>page.evaluate(()=>Boolean(window.sysgraf))).toBe(true);
});
test("assistant and source dialogs pass automated accessibility checks in Japanese", async ({
  page,
}) => {
  await page.locator("#locale").selectOption("ja");
  await page.locator("#open-chat").click();
  await expect(page.locator("#chat-panel")).toBeVisible();
  expect(
    (
      await new AxeBuilder({ page })
        .withTags(["wcag2a", "wcag2aa", "wcag21aa"])
        .analyze()
    ).violations,
  ).toEqual([]);
  await page.locator("#close-chat").click();
  await page.locator("#open-source").click();
  await expect(page.locator("#source-dialog")).toBeVisible();
  expect(
    (
      await new AxeBuilder({ page })
        .withTags(["wcag2a", "wcag2aa", "wcag21aa"])
        .analyze()
    ).violations,
  ).toEqual([]);
});

test("source actions wait for workspace readiness after reload", async ({
  page,
}) => {
  await page.waitForFunction(()=>Boolean(window.sysgraf));
  await page.addInitScript(()=>{
    window.sourceActionsAllowed=false;
    window.prematureSourceActions=[];
    new MutationObserver(()=>{
      if(window.sourceActionsAllowed)return;
      for(const id of ['open-source','new-module','export']){
        const button=document.getElementById(id);
        if(button&&!button.disabled&&!window.prematureSourceActions.includes(id))window.prematureSourceActions.push(id);
      }
    }).observe(document,{subtree:true,childList:true,attributes:true,attributeFilter:['disabled']});
  });
  let release,started;
  const held=new Promise(resolve=>{release=resolve;});
  const requested=new Promise(resolve=>{started=resolve;});
  await page.route("**/api/**/tools/call", async (route) => {
    const input=route.request().postDataJSON();
    if(input.name==='operation_start' && input.arguments.tool==='workspace_get'){started();await held;}
    await route.continue();
  });
  try {
    await page.reload({ waitUntil: "domcontentloaded" });
    await requested;
    await expect(page.locator("#open-source")).toBeDisabled();
    expect(await page.evaluate(()=>window.prematureSourceActions)).toEqual([]);
    await page.evaluate(()=>{window.sourceActionsAllowed=true;});
  } finally {release();}
  await page.locator("#open-source").click();
  await expect(
    page.getByRole("dialog", { name: "KCL workspace" }),
  ).toBeVisible();
  await expect(page.locator("#kcl-editor")).toHaveValue(/model: Project/);
});

test("bilingual meeting views show both languages side by side in the chosen order", async ({
  page,
}) => {
  await page.locator("#locale").selectOption("en-ja");
  const patient = page.locator('.graph-node[data-id="patient"]');
  await expect(patient.locator(".node-language")).toHaveText([
    "English",
    "日本語",
  ]);
  await expect(patient.locator(".node-name")).toHaveText(["Patient", "患者"]);
  const columns = await patient.locator(".node-copy").evaluateAll((nodes) =>
    nodes.map((n) => {
      const r = n.getBoundingClientRect();
      return { x: r.x, y: r.y, width: r.width };
    }),
  );
  expect(columns[1].x).toBeGreaterThan(columns[0].x + columns[0].width);
  expect(Math.abs(columns[0].y - columns[1].y)).toBeLessThan(2);
  await page.locator("#locale").selectOption("ja-en");
  await expect(patient.locator(".node-language")).toHaveText([
    "日本語",
    "English",
  ]);
  await expect(patient.locator(".node-name")).toHaveText(["患者", "Patient"]);
  await expect(page.locator("html")).toHaveAttribute("lang", "ja");
  await page.reload();
  await expect(page.locator("#locale")).toHaveValue("ja-en");
  await expect(page.locator(".graph-node")).toHaveCount(8);
  await expect(patient.locator(".node-name")).toHaveText(["患者", "Patient"]);
  expect(
    (
      await new AxeBuilder({ page })
        .withTags(["wcag2a", "wcag2aa", "wcag21aa"])
        .analyze()
    ).violations,
  ).toEqual([]);
  await page.locator("#locale").selectOption("en");
  await expect(patient.locator(".node-name")).toHaveText(["Patient"]);
});

test('bilingual cards identify missing translations instead of duplicating English', async ({page}) => {
  await page.route('**/api/**/tools/call', async route => {
    if(route.request().postDataJSON().name!=='operation_get')return route.continue();
    const response=await route.fetch();
    const data=await response.json();
    if(data.result?.model?.nodes?.patient){
      data.result.model.nodes.patient.name={en:'Patient'};
      data.result.model.nodes.patient.description={en:'English description only.'};
    }
    await route.fulfill({response,json:data});
  });
  await page.reload();
  await page.locator('#locale').selectOption('en-ja');
  const patient=page.locator('.graph-node[data-id="patient"]');
  await expect(patient.locator('.node-name')).toHaveText(['Patient','Translation not available']);
  await expect(patient.locator('.node-copy[lang="ja"] .node-description')).toHaveCount(0);
  await page.setViewportSize({width:390,height:844});
  expect(await page.evaluate(()=>document.documentElement.scrollWidth<=window.innerWidth)).toBe(true);
});

test('automation catalog controls the actual browser and preserves validation', async ({page, request}) => {
  await expect.poll(()=>page.evaluate(()=>Boolean(window.sysgraf))).toBe(true);
  const call=async(name,args={})=>{
    const response=await request.post('/api/tools/call',{data:{name,arguments:args}});
    expect(response.ok(),await response.text()).toBe(true);
    return response.json();
  };
  const {browsers}=await call('browser_list');
  expect(browsers.length).toBeGreaterThan(0);
  const client=await page.evaluate(()=>window.sysgraf.client);
  await call('browser_control',{client,action:'locale',value:'ja-en'});
  await expect(page.locator('#locale')).toHaveValue('ja-en');
  await call('browser_control',{client,action:'context',value:'scheduling'});
  await expect(page.locator('.graph-node')).toHaveCount(7);
  await call('browser_control',{client,action:'view',value:'list'});
  await expect(page.locator('#outline')).toBeVisible();
  await call('browser_control',{client,action:'source_open',value:'identity.k'});
  await expect(page.locator('#source-dialog')).toBeVisible();
  const before=await call('workspace_get');
  const invalid=await request.post('/api/tools/call',{data:{name:'model_save',arguments:{file:'identity.k',source:'invalid!!',revision:before.revision}}});
  expect(invalid.status()).toBe(422);
  expect((await call('workspace_get')).revision).toBe(before.revision);
  await call('browser_control',{client,action:'source_close'});
  await call('browser_control',{client,action:'draft_set',file:'identity.k',source:before.files['identity.k']+'\n# automation draft'});
  const draft=await call('browser_control',{client,action:'draft_get',file:'identity.k'});
  expect(draft.source).toContain('# automation draft');
  await call('browser_control',{client,action:'draft_discard',file:'identity.k'});
  expect((await call('browser_control',{client,action:'draft_get',file:'identity.k'})).source).toBe(before.files['identity.k']);
  const nativeNames=await page.evaluate(()=>window.sysgraf.tools.map(t=>t.name));
  expect(nativeNames).toEqual((await (await request.get('/api/tools')).json()).tools.map(t=>t.name));
});

test('WebMCP registers the same tools and executes structured browser actions', async ({page}) => {
  await page.addInitScript(()=>{
    window.registeredTools=[];
    Object.defineProperty(document,'modelContext',{value:{registerTool(tool){window.registeredTools.push(tool);return Promise.resolve();}}});
  });
  await page.reload();
  await expect.poll(()=>page.evaluate(()=>window.registeredTools.length)).toBeGreaterThan(5);
  const result=await page.evaluate(async()=>{
    const tool=window.registeredTools.find(t=>t.name==='browser_control');
    return tool.execute({action:'locale',value:'en-ja'},{signal:new AbortController().signal});
  });
  expect(result.isError).not.toBe(true);
  await expect(page.locator('.graph-node[data-id="patient"] .node-name')).toHaveText(['Patient','患者']);
});

test('sgf CLI reads the running workspace and controls its browser', async ({page,baseURL})=>{
  const {execFile}=await import('node:child_process');
  const {promisify}=await import('node:util');
  const execute=promisify(execFile);
  await expect.poll(()=>page.evaluate(()=>Boolean(window.sysgraf))).toBe(true);
  const {stdout}=await execute('./target/debug/sgf',['--url',baseURL,'workspace_get']);
  const workspace=JSON.parse(stdout);
  expect(workspace.files['identity.k']).toContain('model: Project');
  const client=await page.evaluate(()=>window.sysgraf.client);
  await execute('./target/debug/sgf',['--url',baseURL,'browser_locale','--json',JSON.stringify({client,value:'en-ja'})]);
  await expect(page.locator('#locale')).toHaveValue('en-ja');
});

test('native Chromium WebMCP accepts the full tool catalog', async ({baseURL})=>{
  const {chromium}=await import('@playwright/test');
  const browser=await chromium.launch({args:['--enable-features=WebMCP,WebMCPTesting']});
  try {
    const page=await browser.newPage();
    await page.goto(baseURL+'/projects/demo');
    await expect.poll(()=>page.evaluate(()=>window.sysgraf?.native)).toBe(true);
    expect(await page.evaluate(()=>Boolean(document.modelContext||navigator.modelContext))).toBe(true);
    expect(await page.evaluate(async()=>(await document.modelContext.getTools()).length)).toBe(await page.evaluate(()=>window.sysgraf.tools.length));
    const result=await page.evaluate(async()=>{
      const native=document.modelContext||navigator.modelContext;
      const tool=(await native.getTools()).find(tool=>tool.name==='browser_locale');
      return native.executeTool(tool,{value:'ja-en'});
    });
    expect(JSON.parse(result).isError).not.toBe(true);
    await expect(page.locator('#locale')).toHaveValue('ja-en');
    await expect(page.locator('.graph-node[data-id="patient"] .node-name')).toHaveText(['患者','Patient']);
  }finally{await browser.close();}
});

test('automation covers draft authoring, history, proposals, navigation and panels', async ({page})=>{
  test.setTimeout(60000);
  await expect.poll(()=>page.evaluate(()=>Boolean(window.sysgraf))).toBe(true);
  const call=(name,args={})=>page.evaluate(({name,args})=>window.sysgraf.call(name,args),{name,args});
  const before=await call('workspace_get');
  await call('browser_select',{value:'patient'});
  expect((await call('browser_state')).selected).toBe('patient');
  await call('browser_details_close');
  expect((await call('browser_state')).selected).toBe(null);
  const intent=Object.entries(before.model.nodes).find(([,node])=>node.kind==='intent'&&node.context==='identity')[0];
  await call('browser_intent',{value:intent});
  expect((await call('browser_state')).intent).toBe(intent);
  await call('browser_intent',{value:''});
  await call('browser_search',{value:'patient'});
  expect((await call('browser_state')).search).toBe('patient');
  await call('browser_search',{value:''});
  await call('browser_labels',{value:'false'});
  await expect(page.locator('#show-labels')).not.toBeChecked();
  await call('browser_labels',{value:'true'});
  await call('browser_zoom',{value:'in'});
  await call('browser_zoom',{value:'out'});
  await call('browser_pan',{x:40,y:-30});
  await call('browser_fit');
  await call('browser_chat_prompt',{value:'Add WebAuthn'});
  await expect(page.locator('#chat-input')).toHaveValue('Add WebAuthn');
  await call('browser_chat_close');
  await call('browser_chat_open');
  await expect(page.locator('#chat-panel')).toBeVisible();
  await call('browser_chat_close');
  const source=before.files['identity.k']+'\n# automated draft save\n';
  await call('browser_draft_set',{file:'identity.k',source});
  expect((await call('browser_export',{file:'identity.k'})).source).toBe(source);
  await call('browser_draft_validate',{file:'identity.k'});
  await expect(page.locator('#proposal-banner')).toBeVisible();
  await call('browser_proposal_discard');
  const saved=await call('browser_draft_save',{file:'identity.k'});
  expect(saved.revision).not.toBe(before.revision);
  await call('browser_history_open',{file:'identity.k'});
  await expect(page.locator('#small-dialog')).toBeVisible();
  await call('browser_source_close');
  await call('browser_history_restore',{file:'identity.k',revision:before.revision});
  await expect(page.locator('#kcl-editor')).toHaveValue(before.files['identity.k']);
  await call('browser_source_close');
  await call('browser_draft_discard',{file:'identity.k'});
  await call('browser_module_create',{file:'automation.k'});
  expect((await call('browser_draft_get',{file:'automation.k'})).source).toContain('model: Project');
  await call('browser_draft_discard',{file:'automation.k'});
  const proposal=await call('proposal_create',{file:'identity.k',source,revision:saved.revision,prompt:'Add WebAuthn',locale:'en'});
  await expect.poll(async()=>(await call('proposal_get',{id:proposal.id})).status,{timeout:20000}).toBe('ready');
  await call('browser_proposal_preview',{id:proposal.id});
  await expect(page.locator('#proposal-banner')).toBeVisible();
  await call('proposal_discard',{id:proposal.id});
  expect((await call('proposal_get',{id:proposal.id})).status).toBe('discarded');
  await call('browser_proposal_discard');
  await call('browser_refresh');
  expect((await call('model_export')).revision).toBe(saved.revision);
});

for (const [locale, name] of [["en", "Language"], ["ja", "言語"], ["en-ja", "Language"], ["ja-en", "言語"]]) {
  test(`language selector accessible name follows ${locale} and survives reload`, async ({ page }) => {
    await page.locator("#locale").selectOption(locale);
    await expect(page.locator("#locale")).toHaveAccessibleName(name);
    await page.reload();
    await expect(page.locator("#locale")).toHaveValue(locale);
    await expect(page.locator("#locale")).toHaveAccessibleName(name);
  });
}
