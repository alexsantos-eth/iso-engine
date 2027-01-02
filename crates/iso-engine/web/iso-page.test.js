// Tests of iso-page.js with a made-up page: `node --test crates/iso-engine/web/*.test.js`.

const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const test = require("node:test");
const vm = require("node:vm");

const SCRIPT = fs.readFileSync(path.join(__dirname, "iso-page.js"), "utf8");

// Something that listens, and how to make something happen to it.
function target() {
  const listeners = {};
  return {
    addEventListener: (type, listener) => (listeners[type] ??= []).push(listener),
    fire: (type, event = {}) => (listeners[type] ?? []).forEach((listener) => listener(event)),
  };
}

function page({ worker, turns = true } = {}) {
  const timers = new Map();
  const resizes = [];
  const canvas = { focused: 0, focus: () => ((document.activeElement = canvas), (canvas.focused += 1)) };
  const document = { ...target(), activeElement: null, getElementById: (id) => (id === "glcanvas" ? canvas : null) };
  const window = { ...target(), dispatchEvent: (event) => resizes.push(event.type) };
  if (turns) Object.assign(window, { screen: { orientation: target() }, visualViewport: target() });
  let next = 1;
  const scope = vm.createContext({
    window,
    document,
    navigator: worker ? { serviceWorker: worker } : {},
    setTimeout: (run, ms) => (timers.set(next, { run, ms }), next++),
    clearTimeout: (id) => timers.delete(id),
    Event: class {
      constructor(type) {
        this.type = type;
      }
    },
  });
  vm.runInContext(SCRIPT, scope);
  return { window, document, canvas, timers, resizes };
}

test("a touch or a press does nothing of its own to the page", () => {
  const { document } = page();
  for (const type of ["touchstart", "touchmove", "mousedown", "contextmenu", "selectstart"]) {
    let stopped = false;
    document.fire(type, { preventDefault: () => (stopped = true) });
    assert.ok(stopped, type);
  }
});

test("the canvas has the keyboard from the start and after each press", () => {
  const { window, document, canvas } = page();
  window.fire("load");
  assert.equal(canvas.focused, 1);
  document.fire("mousedown", { preventDefault() {} });
  assert.equal(canvas.focused, 1, "it had it already");
  document.activeElement = null;
  document.fire("touchstart", { preventDefault() {} });
  assert.equal(canvas.focused, 2);
});

test("a turn of the phone is measured again once the page settles", () => {
  const { window, timers, resizes } = page();
  window.fire("orientationchange");
  window.screen.orientation.fire("change");
  window.visualViewport.fire("resize");
  assert.deepEqual([...timers.values()].map(({ ms }) => ms), [100, 350, 800, 1500], "only once for all three");
  for (const { run } of timers.values()) run();
  assert.deepEqual(resizes, ["resize", "resize", "resize", "resize"]);
});

test("the worker that keeps the files is set up once the page has loaded", () => {
  const registered = [];
  const worker = { register: (script) => (registered.push(script), Promise.reject(new Error("not here"))) };
  const { window } = page({ worker });
  assert.deepEqual(registered, []);
  window.fire("load");
  assert.deepEqual(registered, ["sw.js"]);
});

test("a browser without any of that still opens the game", () => {
  const { window, canvas } = page({ turns: false });
  window.fire("load");
  assert.equal(canvas.focused, 1);
});
