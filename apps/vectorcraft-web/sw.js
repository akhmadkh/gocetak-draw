// GoCetak Draw offline cache: immutable hashed JS/WASM/assets are cache-first; navigations use the
// cached shell immediately and refresh it in the background.
const CACHE = 'gocetak-draw-v1';
const INDEX = '/';

self.addEventListener('install', (event) => {
  event.waitUntil((async () => {
    const cache = await caches.open(CACHE);
    try {
      const response = await fetch(INDEX, { cache: 'reload' });
      if (response.ok) await cache.put(INDEX, response.clone());
    } catch (_) {}
    await self.skipWaiting();
  })());
});

self.addEventListener('activate', (event) => {
  event.waitUntil((async () => {
    const keys = await caches.keys();
    await Promise.all(keys.filter((key) => key !== CACHE).map((key) => caches.delete(key)));
    await self.clients.claim();
  })());
});

self.addEventListener('fetch', (event) => {
  const request = event.request;
  if (request.method !== 'GET') return;
  const url = new URL(request.url);
  if (url.origin !== self.location.origin) return;

  if (request.mode === 'navigate') {
    event.respondWith((async () => {
      const cache = await caches.open(CACHE);
      const cached = await cache.match(INDEX);
      const network = fetch(request)
        .then((response) => {
          if (response.ok) cache.put(INDEX, response.clone());
          return response;
        })
        .catch(() => null);
      if (cached) {
        event.waitUntil(network);
        return cached;
      }
      return (await network) || new Response('Offline', { status: 503, headers: { 'content-type': 'text/plain' } });
    })());
    return;
  }

  const asset = /\.(?:js|wasm|css|png|svg|woff2?|ttf|otf|json)$/.test(url.pathname) || url.pathname.includes('/snippets/');
  if (!asset) return;

  event.respondWith((async () => {
    const cache = await caches.open(CACHE);
    const cached = await cache.match(request);
    if (cached) return cached;
    const response = await fetch(request);
    if (response.ok) cache.put(request, response.clone());
    return response;
  })());
});
