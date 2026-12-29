const CACHE = "voice-local-shell-v393a79e6bf15";
const shell = ["./", "./styles.css", "./manifest.webmanifest", "./icon.svg",
  "./apple-touch-icon.png", "./rune/app.js?v=a3ba2e414423", "./rune/app_bg.wasm?v=a3ba2e414423"];

self.addEventListener("install", event => {
  event.waitUntil((async () => {
    const cache = await caches.open(CACHE);
    // Reuse the browser cache populated by the first navigation.
    await cache.addAll(shell.map(path => new Request(new URL(path,self.registration.scope),{cache:path.includes("?v=") ? "force-cache" : "no-cache"})));
    await self.skipWaiting();
  })());
});
self.addEventListener("activate", event => {
  event.waitUntil((async () => {
    for (const key of await caches.keys()) {
      if (key.startsWith("voice-local-shell-") && key !== CACHE) await caches.delete(key);
    }
    await self.clients.claim();
  })());
});
self.addEventListener("fetch", event => {
  const req=event.request;
  if (req.method !== "GET" || !req.url.startsWith(self.registration.scope)) return;
  const path=req.url.slice(self.registration.scope.length).split("?")[0];
  if (!path.startsWith("runtime/") && !shell.some(item=>item.split("?")[0]==="./"+path) && path!=="index.html") return;
  event.respondWith((async()=>{
    const cache=await caches.open(CACHE);
    const hit=await cache.match(path==="index.html" || !path ? "./" : req);
    if(hit)return hit;
    const res=await fetch(req);
    if(res.ok && res.status===200) {
      try { await cache.put(req,res.clone()); } catch {}
    }
    return res;
  })());
});
