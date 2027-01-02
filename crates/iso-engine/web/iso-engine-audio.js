// Sound in a browser. Load it before mq_js_bundle.js, and right after the bundle add
// `miniquad_add_plugin(isoEngineAudio)`. The guide is in src/audio/mod.md.
//
// Browsers keep a page silent until the player touches it, and Safari on iOS only counts the end of a
// touch or a click. This file remembers every AudioContext the page makes, so that a touch can wake the
// very ones the game plays through.
var isoEngineAudio = (() => {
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
    name: "iso_engine_audio",
    version: 1,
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
