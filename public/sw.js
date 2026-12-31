const CACHE = "voice-local-shell-vfb502bd011c1";
const ASSETS = "voice-local-assets-v2b5f89760eb3";
// Only the tiny app shell is precached. The Rune canvas bundle and formatter are
// fetched on demand and kept in ASSETS (shared with the page), so a browser that
// never uses one never downloads it.
const shell = ["./", "./styles.css?v=2e57b04d9c04", "./manifest.webmanifest", "./icon.svg", "./apple-touch-icon.png", "./packs/sizes.json"];
const scope = new URL(self.registration.scope);

self.addEventListener("install", event => {
  event.waitUntil((async () => {
    const cache = await caches.open(CACHE);
    await Promise.all(shell.map(async path => {
      try {
        const url = new URL(path, scope).href;
        const res = await fetch(new Request(url, { cache: "no-cache" }));
        if (res.ok && res.status === 200) await cache.put(url, res);
      } catch {}
    }));
    await self.skipWaiting();
  })());
});
self.addEventListener("activate", event => {
  event.waitUntil((async () => {
    for (const key of await caches.keys()) {
      if (((key.startsWith("voice-local-shell-") && key !== CACHE) ||
           (key.startsWith("voice-local-assets-") && key !== ASSETS))) await caches.delete(key);
    }
    await self.clients.claim();
  })());
});
self.addEventListener("fetch", event => {
  const req = event.request;
  if (req.method !== "GET" || !req.url.startsWith(scope.href)) return;
  const url = new URL(req.url);
  const path = url.pathname.slice(scope.pathname.length);
  if (req.mode === "navigate" || path === "" || path === "index.html") {
    event.respondWith((async () => {
      const cache = await caches.open(CACHE);
      const shellUrl = new URL("./", scope).href;
      const hit = await cache.match(shellUrl);
      if (hit) return hit;
      try {
        const res = await fetch(req);
        if (res.ok) await cache.put(shellUrl, res.clone()).catch(() => {});
        return res;
      } catch (err) {
        return hit || Response.error();
      }
    })());
    return;
  }
  const isShell = shell.some(item => new URL(item, scope).pathname === url.pathname);
  const isAsset = path.startsWith("runtime/") || path.startsWith("formatter/") || path.startsWith("rune/");
  if (!isShell && !isAsset) return;
  // The page streams assets through fetchAsset() and writes them to ASSETS, which keeps
  // download progress live; the worker serves cache hits and otherwise stays out of the way.
  const streamedByPage = isAsset;
  event.respondWith((async () => {
    const cache = await caches.open(isAsset ? ASSETS : CACHE);
    const hit = await cache.match(req);
    if (hit) return hit;
    if (streamedByPage) return fetch(req);
    try {
      const res = await fetch(req);
      if (res.ok && res.status === 200 && res.type === "basic") {
        await cache.put(req, res.clone()).catch(() => {});
      }
      return res;
    } catch (err) {
      return hit || Response.error();
    }
  })());
});
