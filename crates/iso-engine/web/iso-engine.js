// What the engine asks of a browser: to wake its sound, to keep the saves and to say what device it is on.
// Load it before mq_js_bundle.js, and right after the bundle add `miniquad_add_plugin(isoEngine)`.

// Sound. The guide is in src/audio/mod.md.
//
// Browsers keep a page silent until the player touches it, and Safari on iOS only counts the end of a
// touch or a click. This file remembers every AudioContext the page makes, so that a touch can wake the
// very ones the game plays through.
const isoEngineAudio = (() => {
  const TAPS = ["touchend", "click", "mouseup", "keydown"];
  const contexts = [];
  const Native = window.AudioContext || window.webkitAudioContext;
  if (Native) {
    window.AudioContext = window.webkitAudioContext = class extends Native {
      constructor(...options) {
        super(...options);
        contexts.push(this);
      }
    };
  }

  // The silent switch of an iPhone mutes web audio unless the page says it is playback. Safari 17 has a
  // way to say so; before that, a silent track that plays in the same touch does it.
  let silence = null;
  const ignoreSilentSwitch = () => {
    try {
      if (navigator.audioSession) {
        navigator.audioSession.type = "playback";
        return;
      }
      if (!silence) {
        silence = new Audio(SILENT_WAV);
        silence.loop = true;
        silence.setAttribute("playsinline", "");
      }
      silence.play().catch(() => {});
    } catch {}
  };

  const wake = (context) => {
    if (context.state === "running") return;
    try {
      context.resume()?.catch?.(() => {});
      const source = context.createBufferSource();
      source.buffer = context.createBuffer(1, 1, 22050);
      source.connect(context.destination);
      source.start(0);
    } catch {}
  };

  // A context is "suspended" before the first touch and "interrupted" after a call on iOS.
  const blocked = () => contexts.some((context) => context.state !== "running");

  let asked = false;
  let tappedAt = null;
  // If the sound has not woken by then, the game starts without it rather than never.
  const PATIENCE_MS = 1000;
  const tapMissing = () =>
    tappedAt === null ? asked || blocked() : blocked() && Date.now() - tappedAt < PATIENCE_MS;

  const onTap = () => {
    tappedAt ??= Date.now();
    ignoreSilentSwitch();
    contexts.forEach(wake);
  };
  // Never removed: a later touch has to bring the sound back after an interruption.
  for (const type of TAPS) document.addEventListener(type, onTap, { capture: true });

  document.addEventListener("visibilitychange", () => {
    if (!silence) return;
    if (document.hidden) silence.pause();
    else silence.play().catch(() => {});
  });

  // 0.1 s of silence at 8 kHz.
  const SILENT_WAV =
    "data:audio/wav;base64,UklGRkQDAABXQVZFZm10IBAAAAABAAEAQB8AAEAfAAABAAgAZGF0YSADAACAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgA==";

  return {
    register_plugin: (imports) => {
      imports.env.iso_engine_sound_blocked = () => (blocked() ? 1 : 0);
      imports.env.iso_engine_ask_for_tap = () => {
        asked = true;
        tappedAt = null;
      };
      imports.env.iso_engine_tap_missing = () => (tapMissing() ? 1 : 0);
    },
  };
})();

// Saves and the device. The guide is in src/device/mod.md.
const isoEngineDevice = (() => {
  // A text on its way to the game, which asks for its size first, makes room and takes it.
  let held = new Uint8Array();
  const hold = (text) => {
    if (text === null || text === undefined) return 0;
    held = new TextEncoder().encode(text);
    // One more than its size, so that 0 is "there is none" and also what a missing function answers.
    return held.length + 1;
  };
  const textAt = (at, length) =>
    new TextDecoder().decode(new Uint8Array(wasm_memory.buffer, at, length));
  // A browser may forbid its storage, for example in a private window.
  const orElse = (fallback, ask) => {
    try {
      return ask();
    } catch {
      return fallback;
    }
  };

  return {
    register_plugin: (imports) => {
      imports.env.iso_engine_take = (at) => {
        new Uint8Array(wasm_memory.buffer, at, held.length).set(held);
        held = new Uint8Array();
      };
      imports.env.iso_engine_storage_read = (key, keyLength) =>
        orElse(0, () => hold(window.localStorage.getItem(textAt(key, keyLength))));
      imports.env.iso_engine_storage_write = (key, keyLength, text, length) =>
        orElse(0, () => {
          window.localStorage.setItem(textAt(key, keyLength), textAt(text, length));
          return 1;
        });
      imports.env.iso_engine_storage_remove = (key, keyLength) =>
        orElse(0, () => {
          window.localStorage.removeItem(textAt(key, keyLength));
          return 1;
        });
      imports.env.iso_engine_languages = () =>
        orElse(0, () => hold((navigator.languages ?? [navigator.language]).join(",")));
      imports.env.iso_engine_touch_first = () =>
        orElse(0, () => {
          const coarse = window.matchMedia?.("(pointer: coarse)").matches;
          return coarse || navigator.maxTouchPoints > 0 ? 1 : 0;
        });
    },
  };
})();

// What the page gives to miniquad. `var`, so that other scripts of the page see it in any browser.
var isoEngine = {
  name: "iso_engine",
  version: 1,
  register_plugin: (imports) => {
    isoEngineAudio.register_plugin(imports);
    isoEngineDevice.register_plugin(imports);
  },
};
