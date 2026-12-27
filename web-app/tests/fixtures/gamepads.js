// Made-up controllers where a browser lists its gamepads. What is read of them, and what becomes of it, is the page's own.
(() => {
  const slots = [null, null, null, null];
  const button = value => ({pressed: value > 0.1, touched: value > 0, value});
  class Pad {
    constructor(index, id, mapping) { Object.assign(this, {index, id, mapping, connected: true, timestamp: 1, now: {}}); }
    get axes() { return this.now.axes ?? [0, 0, 0, 0]; }
    get buttons() { return Array.from({length: 17}, (_, i) => button(this.now.buttons?.[i] ?? 0)); }
  }
  // The page takes nothing for a gamepad that the browser wouldn't.
  Object.setPrototypeOf(Pad.prototype, Gamepad.prototype);
  for (const name of ['index', 'id', 'mapping', 'connected', 'timestamp', 'now']) Object.defineProperty(Pad.prototype, name, {writable: true, value: null});
  Object.defineProperty(navigator, 'getGamepads', {configurable: true, value: () => [...slots]});
  Object.defineProperty(window, 'GamepadButton', {configurable: true, value: class { static [Symbol.hasInstance](one) { return 'pressed' in one; } }});
  window.fakePads = {
    plug(index, id, mapping = 'standard') { slots[index] = new Pad(index, id, mapping); },
    pull(index) { slots[index] = null; },
    /** What its hand does now: `buttons` by their place in the standard map, each with how far it is in. */
    does(index, now = {}) { Object.assign(slots[index], {now, timestamp: performance.now()}); },
  };
})();
