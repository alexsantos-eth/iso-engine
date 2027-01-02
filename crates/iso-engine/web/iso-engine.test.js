// Tests of iso-engine.js with a made-up page: `node --test crates/iso-engine/web/*.test.js`.

const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const test = require("node:test");
const vm = require("node:vm");

const SCRIPT = fs.readFileSync(path.join(__dirname, "iso-engine.js"), "utf8");

// A page whose contexts only run once they are resumed, and what the game imports from it.
function page({ audioSession, withAudio = true, stuck = false, device = {}, storage } = {}) {
  let now = 0;
  const listeners = {};
  const played = [];
  class Context {
    state = "suspended";
    resume() {
      if (!stuck) this.state = "running";
      return Promise.resolve();
    }
    createBuffer() {
      return {};
    }
    createBufferSource() {
      return { connect() {}, start() {} };
    }
  }
  class Audio {
    setAttribute() {}
    pause() {
      played.push("pause");
    }
    play() {
      played.push("play");
      return Promise.resolve();
    }
  }
  const window = withAudio ? { AudioContext: Context } : {};
  const document = {
    hidden: false,
    addEventListener: (type, listener) => (listeners[type] ??= []).push(listener),
  };
  Object.assign(window, { localStorage: storage, matchMedia: device.matchMedia });
  const navigator = { audioSession, ...device.navigator };
  const wasm_memory = { buffer: new ArrayBuffer(4096) };
  const time = { now: () => now };
  const scope = vm.createContext({
    ...{ window, document, navigator, Audio, wasm_memory, Date: time, TextEncoder, TextDecoder },
    Uint8Array,
  });
  vm.runInContext(SCRIPT, scope);
  const imports = { env: {} };
  scope.isoEngine.register_plugin(imports);
  const fire = (type) => (listeners[type] ?? []).forEach((listener) => listener());
  const wait = (ms) => (now += ms);
  // Puts a text in the memory of the game and gives where it is and how long.
  const put = (text, at) => {
    const bytes = new TextEncoder().encode(text);
    new Uint8Array(wasm_memory.buffer, at, bytes.length).set(bytes);
    return [at, bytes.length];
  };
  // Takes the text the page holds, as the game does with the size it was told.
  const take = (size) => {
    if (size === 0) return null;
    imports.env.iso_engine_take(2048);
    return new TextDecoder().decode(new Uint8Array(wasm_memory.buffer, 2048, size - 1));
  };
  return { window, document, fire, wait, put, take, played, game: imports.env, audioSession };
}

test("the sound waits for a touch", () => {
  const { window, fire, game } = page();
  const context = new window.AudioContext();
  assert.equal(game.iso_engine_sound_blocked(), 1);
  fire("touchstart");
  assert.equal(game.iso_engine_sound_blocked(), 1, "Safari does not count the start of a touch");
  fire("touchend");
  assert.equal(context.state, "running");
  assert.equal(game.iso_engine_sound_blocked(), 0);
});

test("every kind of tap counts", () => {
  for (const type of ["touchend", "click", "mouseup", "keydown"]) {
    const { window, fire, game } = page();
    new window.webkitAudioContext();
    fire(type);
    assert.equal(game.iso_engine_sound_blocked(), 0, type);
  }
});

test("a tap from before it was asked for does not count", () => {
  const { window, fire, game } = page();
  new window.AudioContext();
  fire("click");
  assert.equal(game.iso_engine_tap_missing(), 0, "nobody asked for one");
  game.iso_engine_ask_for_tap();
  assert.equal(game.iso_engine_tap_missing(), 1);
  fire("click");
  assert.equal(game.iso_engine_tap_missing(), 0);
});

test("a touch brings the sound back after a call", () => {
  const { window, fire, game } = page();
  const context = new window.AudioContext();
  fire("touchend");
  context.state = "interrupted";
  assert.equal(game.iso_engine_sound_blocked(), 1);
  fire("touchend");
  assert.equal(game.iso_engine_sound_blocked(), 0);
});

test("the silent switch is got round in new and old browsers", () => {
  const audioSession = { type: "auto" };
  const now = page({ audioSession });
  now.fire("touchend");
  assert.equal(audioSession.type, "playback");
  assert.deepEqual(now.played, []);

  const before = page();
  before.fire("visibilitychange");
  before.fire("touchend");
  before.document.hidden = true;
  before.fire("visibilitychange");
  before.document.hidden = false;
  before.fire("visibilitychange");
  assert.deepEqual(before.played, ["play", "pause", "play"]);
});

test("a sound that never wakes does not keep the game from starting", () => {
  const { window, fire, wait, game } = page({ stuck: true });
  new window.AudioContext();
  game.iso_engine_ask_for_tap();
  fire("touchend");
  assert.equal(game.iso_engine_tap_missing(), 1, "it is still waking");
  wait(1000);
  assert.equal(game.iso_engine_tap_missing(), 0);
  assert.equal(game.iso_engine_sound_blocked(), 1);
});

test("a browser without audio does not stop the game", () => {
  const { fire, game } = page({ withAudio: false });
  fire("click");
  assert.equal(game.iso_engine_sound_blocked(), 0);
});

// A browser storage that keeps to what the real one does.
function memory() {
  const kept = new Map();
  return {
    getItem: (key) => kept.get(key) ?? null,
    setItem: (key, text) => void kept.set(key, text),
    removeItem: (key) => void kept.delete(key),
  };
}

test("what is saved is read back, in any alphabet", () => {
  const { game, put, take } = page({ storage: memory() });
  const key = put("saves/game.json", 0);
  assert.equal(take(game.iso_engine_storage_read(...key)), null);
  assert.equal(game.iso_engine_storage_write(...key, ...put("árbol 🌳", 512)), 1);
  assert.equal(take(game.iso_engine_storage_read(...key)), "árbol 🌳");
  game.iso_engine_storage_write(...key, ...put("", 512));
  assert.equal(take(game.iso_engine_storage_read(...key)), "", "empty is not missing");
  assert.equal(game.iso_engine_storage_remove(...key), 1);
  assert.equal(take(game.iso_engine_storage_read(...key)), null);
});

test("a browser that forbids its storage says so and goes on", () => {
  const refuse = () => {
    throw new Error("not in a private window");
  };
  const { game, put } = page({
    storage: { getItem: refuse, setItem: refuse, removeItem: refuse },
  });
  const key = put("a", 0);
  assert.equal(game.iso_engine_storage_read(...key), 0);
  assert.equal(game.iso_engine_storage_write(...key, ...key), 0);
  assert.equal(game.iso_engine_storage_remove(...key), 0);
});

test("the device says its languages and whether it is for fingers", () => {
  const phone = page({ device: { navigator: { languages: ["es-GT", "en"], maxTouchPoints: 5 } } });
  assert.equal(phone.take(phone.game.iso_engine_languages()), "es-GT,en");
  assert.equal(phone.game.iso_engine_touch_first(), 1);
  const desk = page({
    device: {
      navigator: { language: "en", maxTouchPoints: 0 },
      matchMedia: () => ({ matches: false }),
    },
  });
  assert.equal(desk.take(desk.game.iso_engine_languages()), "en");
  assert.equal(desk.game.iso_engine_touch_first(), 0);
});
