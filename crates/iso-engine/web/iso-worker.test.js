// Tests of iso-worker.js with a made-up browser: `node --test crates/iso-engine/web/*.test.js`.

const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const test = require("node:test");
const vm = require("node:vm");

const SCRIPT = fs.readFileSync(path.join(__dirname, "iso-worker.js"), "utf8");
const SITE = "https://games.test";

// What a browser keeps. It outlives the workers, so each test shares one between versions.
function storage(...names) {
  const all = new Map(names.map((name) => [name, new Map()]));
  const open = async (name) => {
    if (!all.has(name)) all.set(name, new Map());
    const cache = all.get(name);
    return {
      match: async (request) => cache.get(request.url),
      put: async (request, response) => void cache.set(request.url, response),
      keys: async () => [...cache.keys()].map((url) => ({ url })),
      delete: async (request) => cache.delete(request.url),
    };
  };
  const kept = () => [...(all.get("iso-files") ?? new Map()).keys()].map((url) => url.slice(SITE.length)).sort();
  return { caches: { open, keys: async () => [...all.keys()], delete: async (name) => all.delete(name) }, all, kept };
}

// A worker for a site whose `files` are what the network has. `null` in place of its hashes is a network that is down.
function worker({ browser = storage(), root = "/", hashes = {}, missing = [] } = {}) {
  const listeners = {};
  const asked = [];
  const state = { hashes };
  const fetch = async (request) => {
    const url = new URL(request.url ?? request, SITE);
    if (url.pathname === `${root}asset-hashes.json`) {
      if (state.hashes === null) throw new Error("there is no network");
      return { ok: true, json: async () => state.hashes };
    }
    asked.push(url.pathname);
    const status = missing.includes(url.pathname) ? 404 : 200;
    const response = { ok: status === 200, status, body: url.pathname, clone: () => response };
    return response;
  };
  const self = {
    registration: { scope: SITE + root },
    location: { origin: SITE },
    clients: { claim: async () => {} },
    skipWaiting: async () => {},
    addEventListener: (type, listener) => (listeners[type] = listener),
  };
  const Request = class {
    constructor(url) {
      this.url = url.href;
    }
  };
  vm.runInContext(SCRIPT, vm.createContext({ self, fetch, caches: browser.caches, URL, Request }));
  const run = async (type, event = {}) => {
    const later = [];
    let answer;
    listeners[type]({ ...event, waitUntil: (work) => later.push(work), respondWith: (work) => (answer = work) });
    const response = await answer;
    await Promise.all(later);
    return response;
  };
  const get = (file, more) => run("fetch", { request: { url: new URL(file, SITE).href, method: "GET", mode: "cors", ...more } });
  return { run, get, asked, state };
}

test("a file is downloaded once", async () => {
  const site = worker({ hashes: { "/atlas.png": "a1" } });
  assert.equal((await site.get("/atlas.png")).body, "/atlas.png");
  assert.equal((await site.get("/atlas.png?v=2")).body, "/atlas.png");
  assert.deepEqual(site.asked, ["/atlas.png"]);
});

test("a new version downloads what changed and lets go of the old", async () => {
  const browser = storage();
  const first = worker({ browser, hashes: { "/atlas.png": "a1", "/game.wasm": "b1" } });
  await first.get("/atlas.png");
  await first.get("/game.wasm");
  const second = worker({ browser, hashes: { "/atlas.png": "a1", "/game.wasm": "b2" } });
  await second.run("activate");
  assert.deepEqual(browser.kept(), ["/atlas.png?h=a1"]);
  await second.get("/atlas.png");
  await second.get("/game.wasm");
  assert.deepEqual(second.asked, ["/game.wasm"]);
  assert.deepEqual(browser.kept(), ["/atlas.png?h=a1", "/game.wasm?h=b2"]);
});

test("opening the page looks for a new version, and the page itself is never kept", async () => {
  const browser = storage();
  const site = worker({ browser, hashes: { "/game.wasm": "b1" } });
  await site.get("/game.wasm");
  site.state.hashes = { "/game.wasm": "b2" };
  assert.equal(await site.get("/", { mode: "navigate" }), undefined, "the browser asks for it as usual");
  assert.deepEqual(browser.kept(), []);
  await site.get("/game.wasm");
  assert.deepEqual(site.asked, ["/game.wasm", "/game.wasm"]);
});

test("what has no hash, fails, or is not of the site goes by", async () => {
  const browser = storage();
  const site = worker({ browser, hashes: { "/gone.png": "c1" }, missing: ["/gone.png"] });
  await site.get("/manifest.json");
  assert.equal((await site.get("/gone.png")).status, 404);
  assert.deepEqual(site.asked, ["/manifest.json", "/gone.png"]);
  assert.equal(await site.get("https://elsewhere.test/a.js"), undefined);
  assert.equal(await site.get("/gone.png", { method: "POST" }), undefined);
  assert.deepEqual(browser.kept(), []);
});

test("without network or hashes nothing that is kept gets lost", async () => {
  const browser = storage();
  await worker({ browser, hashes: { "/game.wasm": "b1" } }).get("/game.wasm");
  for (const hashes of [null, {}]) await worker({ browser, hashes }).run("activate");
  assert.deepEqual(browser.kept(), ["/game.wasm?h=b1"]);
});

test("two games under one address keep their files apart", async () => {
  const browser = storage();
  const island = worker({ browser, root: "/island/", hashes: { "/game.wasm": "i1" } });
  const desert = worker({ browser, root: "/desert/", hashes: { "/game.wasm": "d1" } });
  await island.get("/island/game.wasm");
  await desert.run("activate");
  await desert.get("/desert/game.wasm");
  assert.deepEqual(browser.kept(), ["/desert/game.wasm?h=d1", "/island/game.wasm?h=i1"]);
});

test("it takes over right away, and the caches of earlier workers go", async () => {
  const browser = storage("iso-v1", "iso-files", "other");
  const site = worker({ browser, hashes: { "/game.wasm": "b1" } });
  await site.run("install");
  await site.run("activate");
  assert.deepEqual([...browser.all.keys()], ["iso-files", "other"]);
});
