// Tests of iso-engine-audio.js with a made-up page: `node --test crates/iso-engine/web/*.test.js`.

const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const test = require("node:test");
const vm = require("node:vm");

const SCRIPT = fs.readFileSync(path.join(__dirname, "iso-engine-audio.js"), "utf8");

// A page whose contexts only run once they are resumed, and what the game imports from it.
function page({ audioSession, withAudio = true, stuck = false } = {}) {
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
  const scope = vm.createContext({ window, document, navigator: { audioSession }, Audio, Date: { now: () => now } });
  vm.runInContext(SCRIPT, scope);
  const imports = { env: {} };
  scope.isoEngineAudio.register_plugin(imports);
  const fire = (type) => (listeners[type] ?? []).forEach((listener) => listener());
  const wait = (ms) => (now += ms);
  return { window, document, fire, wait, played, game: imports.env, audioSession };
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
