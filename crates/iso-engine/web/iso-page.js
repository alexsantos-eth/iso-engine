// What a page needs to be the screen of a game: it does not scroll, zoom or select, it keeps the keyboard, it
// follows the phone when it turns, and it keeps the files of the game. Load it before anything else.
(() => {
  // Not "pointerdown": cancelling it takes away the mouse events that miniquad listens to.
  const stop = (event) => event.preventDefault();
  for (const type of ["touchstart", "touchmove", "mousedown", "contextmenu", "selectstart"]) {
    document.addEventListener(type, stop, { passive: false, capture: true });
  }

  // miniquad hears the keys from the canvas, and a cancelled press no longer gives it the focus.
  const focus = () => {
    const canvas = document.getElementById("glcanvas");
    if (canvas && document.activeElement !== canvas) canvas.focus({ preventScroll: true });
  };
  for (const type of ["mousedown", "touchstart"]) {
    document.addEventListener(type, focus, { capture: true });
  }
  window.addEventListener("focus", focus);
  window.addEventListener("load", focus);

  // miniquad measures the canvas on "resize", which Safari on iOS may send before the page has settled
  // after a turn. Saying it again later leaves the picture with the right shape.
  let timers = [];
  const settle = () => {
    timers.forEach(clearTimeout);
    timers = [100, 350, 800, 1500].map((ms) => setTimeout(() => window.dispatchEvent(new Event("resize")), ms));
  };
  window.addEventListener("orientationchange", settle);
  window.screen?.orientation?.addEventListener?.("change", settle);
  window.visualViewport?.addEventListener("resize", settle);

  if ("serviceWorker" in navigator) {
    window.addEventListener("load", () => {
      navigator.serviceWorker.register("sw.js").catch(() => {});
    });
  }
})();
