const CACHE = "aether-v27";
const ASSETS = [
  "./",
  "./index.html",
  "./manifest.webmanifest",
  "./styles.css",
  "./app.js",
  "./i18n.js",
  "./i18n_ui.js",
  "./i18n_sims_1.js",
  "./i18n_sims_2.js",
  "./i18n_sims_3.js",
  "./i18n_sims_4.js",
  "./i18n_sims_5.js",
  "./i18n_sims_6.js",
  "./aether_core.wasm",
  "./favicon.svg",
  "./fonts/newsreader-latin.woff2",
  "./fonts/newsreader-latin-ext.woff2",
  "./fonts/newsreader-italic-latin.woff2",
  "./fonts/newsreader-italic-latin-ext.woff2",
  "./fonts/ibm-plex-sans-latin.woff2",
  "./fonts/ibm-plex-sans-latin-ext.woff2",
  "./fonts/ibm-plex-mono-400-latin.woff2",
  "./fonts/ibm-plex-mono-400-latin-ext.woff2",
  "./fonts/ibm-plex-mono-500-latin.woff2",
  "./fonts/ibm-plex-mono-500-latin-ext.woff2",
];

const NETWORK_FIRST = /\.(?:html?|js|css|wasm)$/i;

self.addEventListener("install", (event) => {
  event.waitUntil(
    caches.open(CACHE)
      .then((cache) => Promise.allSettled(ASSETS.map((url) => cache.add(url))))
      .then(() => self.skipWaiting())
  );
});

self.addEventListener("activate", (event) => {
  event.waitUntil(
    caches.keys()
      .then((keys) => Promise.all(keys.filter((key) => key !== CACHE).map((key) => caches.delete(key))))
      .then(() => self.clients.claim())
  );
});

self.addEventListener("fetch", (event) => {
  const req = event.request;
  if (req.method !== "GET") return;
  const url = new URL(req.url);
  if (url.pathname.endsWith("/credit.json")) return;

  const sameOrigin = url.origin === self.location.origin;
  const isFont = req.destination === "font" || /fonts\.(googleapis|gstatic)\.com/.test(url.hostname);
  const cacheable = sameOrigin || isFont;

  const networkFirst =
    req.mode === "navigate" ||
    req.destination === "document" ||
    req.destination === "script" ||
    req.destination === "style" ||
    NETWORK_FIRST.test(url.pathname);

  const cachePut = (res) => {
    if (!res || !(res.ok || res.type === "opaque") || !cacheable) return res;
    const copy = res.clone();
    caches.open(CACHE).then((cache) => cache.put(req, copy)).catch(() => {});
    return res;
  };

  if (networkFirst) {
    event.respondWith(
      fetch(req)
        .then((res) => {
          if (res.ok || res.type === "opaque") return cachePut(res);
          return caches.match(req, { ignoreSearch: true }).then((hit) => hit || res);
        })
        .catch(async () => {
          const hit = await caches.match(req, { ignoreSearch: true });
          if (hit) return hit;
          if (req.mode === "navigate" || req.destination === "document") {
            const shell = await caches.match("./index.html");
            if (shell) return shell;
          }
          return Response.error();
        })
    );
    return;
  }

  event.respondWith(
    caches.match(req, { ignoreSearch: true }).then((hit) => {
      if (hit) return hit;
      return fetch(req)
        .then(cachePut)
        .catch(async () => (await caches.match("./index.html")) || Response.error());
    })
  );
});
