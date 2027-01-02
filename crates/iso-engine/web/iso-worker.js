// Keeps the files of a game in the browser from one version to the next. It is served as sw.js.
//
// tools/iso_web writes asset-hashes.json, { "/path": "<hash of its content>" }, for every file of the site. Each is
// kept under "<path>?h=<hash>", so a new version only downloads what changed and the rest never touches the
// network. The pages, the worker and the manifest are never kept: they are what announces a change.

const CACHE = "iso-files";
// Where the site begins: "/", or "/game/" when it shares its address with others.
const ROOT = new URL(self.registration.scope).pathname;
const HASHES = `${ROOT}asset-hashes.json`;

let hashes = null;

async function loadHashes() {
  if (hashes) {
    return hashes;
  }
  hashes = (async () => {
    try {
      const response = await fetch(HASHES, { cache: "no-cache" });
      if (response.ok) {
        const files = Object.entries((await response.json()) ?? {});
        return Object.fromEntries(files.map(([path, hash]) => [ROOT + path.slice(1), hash]));
      }
    } catch (_) {}
    return {};
  })();
  return hashes;
}

function keyOf(path, hash) {
  return `${path}?h=${hash}`;
}

async function prune(known) {
  const cache = await caches.open(CACHE);
  const live = new Set(Object.entries(known).map(([path, hash]) => keyOf(path, hash)));
  for (const request of await cache.keys()) {
    const url = new URL(request.url);
    if (url.pathname.startsWith(ROOT) && !live.has(url.pathname + url.search)) {
      await cache.delete(request);
    }
  }
}

self.addEventListener("install", () => self.skipWaiting());

self.addEventListener("activate", (event) => {
  event.waitUntil(
    (async () => {
      // Those of earlier workers of the engine.
      for (const name of await caches.keys()) {
        if (name !== CACHE && name.startsWith("iso-")) {
          await caches.delete(name);
        }
      }
      await self.clients.claim();
      const known = await loadHashes();
      if (Object.keys(known).length > 0) {
        await prune(known);
      }
    })(),
  );
});

self.addEventListener("fetch", (event) => {
  const request = event.request;
  const url = new URL(request.url);
  if (request.method !== "GET" || url.origin !== self.location.origin) {
    return;
  }
  if (request.mode === "navigate") {
    hashes = null;
    event.waitUntil(loadHashes().then((known) => Object.keys(known).length > 0 && prune(known)));
    return;
  }
  event.respondWith(
    (async () => {
      const known = await loadHashes();
      const hash = known[url.pathname];
      if (!hash) {
        return fetch(request);
      }
      const cache = await caches.open(CACHE);
      const key = new Request(new URL(keyOf(url.pathname, hash), self.location.origin));
      const hit = await cache.match(key);
      if (hit) {
        return hit;
      }
      const response = await fetch(request);
      if (response.ok && response.status === 200) {
        event.waitUntil(cache.put(key, response.clone()));
      }
      return response;
    })(),
  );
});
