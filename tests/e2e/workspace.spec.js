import { test, expect } from "@playwright/test";
import AxeBuilder from "@axe-core/playwright";
test.beforeEach(async ({ page }) => {
  await page.goto("/");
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
    page.getByRole("button", { name: "Codex に相談" }),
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
    page.getByRole("dialog", { name: "CUE workspace" }),
  ).toBeVisible();
  await page
    .locator("#cue-editor")
    .fill("package architecture\nmodel: invalid: [");
  await page.getByRole("button", { name: "Validate & preview" }).click();
  await expect(page.locator("#validation-result")).toContainText(
    "CUE validation failed",
  );
  await page.locator("#close-source").click();
  await page.reload();
  await expect(page.locator(".graph-node")).toHaveCount(8);
  await page.locator("#open-source").click();
  await expect(page.locator("#cue-editor")).toHaveValue(
    "package architecture\nmodel: invalid: [",
  );
});
test("keyboard can select nodes and escape assistant; no serious accessibility violations", async ({
  page,
}) => {
  await page.locator(".graph-node").first().focus();
  await page.keyboard.press("Enter");
  await expect(page.locator("#detail-content h3")).toBeVisible();
  await page.locator("#open-chat").click();
  await expect(page.locator("#chat-input")).toBeFocused();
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
  await expect(page.locator("#cue-editor")).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(page.locator("#source-dialog")).not.toBeVisible();
});
test("service worker caches shell but does not cache API writes", async ({
  page,
}) => {
  await page.evaluate(() => navigator.serviceWorker.ready);
  const keys = await page.evaluate(async () => {
    const cache = await caches.open("sysgraf-shell-v1");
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
      .locator("#cue-editor")
      .fill(
        original.files["identity.cue"] + "\n// browser persistence check\n",
      );
    await page.locator("#save-source").click();
    await expect(page.locator("#validation-result")).toContainText(
      "Module saved",
    );
    await page.reload();
    await page.locator("#open-source").click();
    await expect(page.locator("#cue-editor")).toHaveValue(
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
        file: "identity.cue",
        source: original.files["identity.cue"],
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
        file: "identity.cue",
        source: original.files["identity.cue"],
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
  await page.locator("#small-input").fill("billing.cue");
  await page.locator("#small-submit").click();
  await expect(page.locator("#source-file")).toHaveValue("billing.cue");
  await expect(page.locator("#draft-state")).toHaveText("Unsaved draft");
  await page.locator("#source-file").selectOption("schema.cue");
  await expect(page.locator("#cue-editor")).toHaveAttribute("readonly", "");
  await expect(page.locator("#save-source")).toBeDisabled();
});
test("export downloads source, zoom controls change scale and labels toggle", async ({
  page,
}) => {
  const download = page.waitForEvent("download");
  await page.locator("#export").click();
  expect((await download).suggestedFilename()).toBe("identity.cue");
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
});
test("assistant and source dialogs pass automated accessibility checks in Japanese", async ({
  page,
}) => {
  await page.locator("#locale").selectOption("ja");
  await page.locator("#open-chat").click();
  expect(
    (
      await new AxeBuilder({ page })
        .withTags(["wcag2a", "wcag2aa", "wcag21aa"])
        .analyze()
    ).violations,
  ).toEqual([]);
  await page.locator("#close-chat").click();
  await page.locator("#open-source").click();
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
  await page.route("**/api/workspace", async (route) => {
    await new Promise((resolve) => setTimeout(resolve, 900));
    await route.continue();
  });
  await page.reload({ waitUntil: "domcontentloaded" });
  await expect(page.locator("#open-source")).toBeDisabled();
  await page.locator("#open-source").click();
  await expect(
    page.getByRole("dialog", { name: "CUE workspace" }),
  ).toBeVisible();
  await expect(page.locator("#cue-editor")).toHaveValue(/package architecture/);
});
