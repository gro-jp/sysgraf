const CACHE = "sysgraf-shell-v47";
const SHELL = [
  "/",
  "/workspace",
  "/static/projects.js",
  "/static/interviews.js",
  "/static/decisions.js",
  "/static/specifications.js",
  "/static/generations.js",
  "/static/style.css",
  "/static/fonts.css",
  "/static/app.js",
  "/static/snapshot-cache.js",
  "/static/operations.js",
  "/static/operation-client.js",
  "/static/operation-routes.js",
  "/static/scenarios.js",
  "/static/behaviors.js",
  "/static/automation.js",
  "/static/tool-schema.js",
  "/static/i18n.js",
  "/static/graph.js",
  "/static/concept-position.js",
  "/static/projections.js",
  "/static/collections.js",
  "/static/swimlanes.js",
  "/static/editor.js",
  "/static/model-editor.js",
  "/static/sketch-edit.js",
  "/static/changes.js",
  "/static/refinement.js",
  "/static/conversations.js",
  "/static/assistant-engines.js",
  "/static/assistant-context.js",
  "/static/vendor/htmx.min.js",
  "/static/icon.svg",
  "/static/manifest.webmanifest",
];
self.addEventListener("install", (event) => {
  event.waitUntil(caches.open(CACHE).then((cache) => cache.addAll(SHELL)));
  self.skipWaiting();
});
self.addEventListener("activate", (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((keys) =>
        Promise.all(
          keys
            .filter((k) => k.startsWith("sysgraf-shell-") && k !== CACHE)
            .map((k) => caches.delete(k)),
        ),
      )
      .then(() => self.clients.claim()),
  );
});
self.addEventListener("fetch", (event) => {
  const url = new URL(event.request.url);
  if (
    event.request.method !== "GET" ||
    url.origin !== self.location.origin ||
    url.pathname.startsWith("/api/") ||
    url.pathname.startsWith("/fragments/")
  )
    return;
  const projectPage = /^\/projects\/[a-z0-9-]+$/.test(url.pathname);
  if (!SHELL.includes(url.pathname) && !projectPage) return;
  event.respondWith(
    fetch(event.request)
      .then((response) => {
        if (response.ok) {
          const copy = response.clone();
          caches.open(CACHE).then((cache) => cache.put(event.request, copy));
        }
        return response;
      })
      .catch(async () => (await caches.match(event.request)) || (projectPage ? caches.match("/workspace") : undefined)),
  );
});
