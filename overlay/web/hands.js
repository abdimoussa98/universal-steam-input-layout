// Fingers, a mouse and the keyboard on the drawn controller. This only says what was touched and where:
// what it does, and when, is the layout's business.
const still = 6; // pixels a finger may wander and still have tapped
const edge = 0.9; // where a press meant for a pad's edge lands
const early = 220; // how long a tap on a swipe's label may last, in milliseconds

/** Where a pointer is on a surface, from -1 to 1 each way. */
function place(svg, part, event) {
  const point = new DOMPoint(event.clientX, event.clientY).matrixTransform(svg.getScreenCTM().inverse());
  const [dx, dy] = [point.x - part.at[0], point.y - part.at[1]], turn = -part.angle * Math.PI / 180;
  const at = [(dx * Math.cos(turn) - dy * Math.sin(turn)) / part.half[0], (dx * Math.sin(turn) + dy * Math.cos(turn)) / part.half[1]];
  const far = Math.hypot(...at);
  if (part.stick && far > 1) return at.map(n => n / far);
  return at.map(n => Math.min(1, Math.max(-1, n)));
}
const wayOf = ([x, y]) => Math.max(Math.abs(x), Math.abs(y)) < 0.45 ? -1 : Math.abs(x) > Math.abs(y) ? (x > 0 ? 1 : 3) : y > 0 ? 2 : 0;
const keys = {ArrowUp: 0, ArrowRight: 1, ArrowDown: 2, ArrowLeft: 3};
const ways = [[0, -1], [1, 0], [0, 1], [-1, 0]];

/** `play` changes the layout's state; `labels` gives what is on the controls now. */
export function installHands(root, {app, controller, labels, wake}) {
  const down = new Map();
  const target = event => {
    const node = event.target.closest?.('[data-control],[data-stick],[data-pad],[data-map]');
    if (!node || !root.contains(node)) return null;
    const {control, stick, pad, map} = node.dataset;
    if (control) return {control};
    const source = stick ?? pad ?? map, part = controller().parts.get(map ? `${map}/press` : source);
    return {source, part, press: Boolean(map), stick: Boolean(stick), pad: Boolean(pad), chip: event.target.closest('[data-way]')?.dataset.way};
  };
  const surface = (hand, on, at) => app.thumb(on.source, hand, new Float64Array(at), on.press);
  const keep = (on, at) => {
    if (on.control) app.latch(on.control);
    else if (on.stick) app.park(on.source, ...at);
    else return false;
    return true;
  };
  root.addEventListener('pointerdown', event => {
    const on = target(event);
    if (!on || event.button === 1) return;
    event.preventDefault();
    event.target.closest('[tabindex]')?.focus({preventScroll: true});
    const hand = `finger ${event.pointerId}`;
    // A label is wider than the edge it stands for, so a press on it goes to the edge.
    const at = on.chip ? ways[on.chip].map(n => n * edge) : on.part && place(controller().node, on.part, event);
    const other = event.button === 2 || event.ctrlKey || event.shiftKey;
    if (other && keep(on, at)) return wake();
    if (other) on.press = true;
    try { root.setPointerCapture(event.pointerId); } catch { /* A finger can be gone before its touch is handled. */ }
    Object.assign(on, {hand, from: [event.clientX, event.clientY]});
    down.set(event.pointerId, on);
    if (on.control) app.hold(on.control, hand);
    else if (on.pad && !on.press && labels()?.pads[on.source].swipe[wayOf(at)]) {
      // A tap on a swipe's label does that swipe. A finger that stays or moves is a finger on the pad.
      on.way = wayOf(at);
      on.wait = setTimeout(() => rest(on, at), early);
    } else surface(hand, on, at);
    wake();
  });
  const rest = (on, at) => {
    clearTimeout(on.wait);
    on.way = undefined;
    surface(on.hand, on, at);
    wake();
  };
  root.addEventListener('pointermove', event => {
    const on = down.get(event.pointerId);
    if (!on || on.control) return;
    const wandered = Math.hypot(event.clientX - on.from[0], event.clientY - on.from[1]) >= still;
    if ((on.way !== undefined || on.chip) && !wandered) return;
    on.chip = undefined;
    const at = place(controller().node, on.part, event);
    if (on.way !== undefined) rest(on, at);
    else surface(on.hand, on, at);
    wake();
  });
  const up = event => {
    const on = down.get(event.pointerId);
    if (!on) return;
    down.delete(event.pointerId);
    if (on.way !== undefined) {
      clearTimeout(on.wait);
      if (event.type === 'pointerup') app.flick(on.source, on.way);
    } else app.let_go(on.hand);
    wake();
  };
  for (const name of ['pointerup', 'pointercancel', 'lostpointercapture']) root.addEventListener(name, up);
  root.addEventListener('contextmenu', event => { if (target(event)) event.preventDefault(); });
  const held = new Map();
  const release = code => {
    if (!held.has(code)) return;
    held.delete(code);
    app.let_go(`key ${code}`);
    wake();
  };
  root.addEventListener('keydown', event => {
    const on = target(event), way = keys[event.code], press = ['Space', 'Enter'].includes(event.code);
    if (!on || (way === undefined && !press) || event.metaKey || event.altKey || event.ctrlKey) return;
    event.preventDefault();
    if (event.repeat || held.has(event.code)) return;
    const hand = `key ${event.code}`;
    if (event.shiftKey && keep(on, ways[way ?? 0])) return wake();
    if (on.control && press) app.hold(on.control, hand);
    else if (on.control) return;
    else if (on.stick && press) app.hold(`${on.source}/click`, hand);
    else if (on.pad && press) return;
    else if (on.pad) return app.flick(on.source, way), wake();
    else surface(hand, on, press ? [0, 0] : ways[way].map(n => n * (on.press ? edge : 1)));
    held.set(event.code, on);
    wake();
  });
  root.addEventListener('keyup', event => release(event.code));
  root.addEventListener('focusout', () => [...held.keys()].forEach(release));
  /** Forget every finger, as when the page is left or another layout comes up. */
  return () => {
    for (const on of down.values()) clearTimeout(on.wait);
    down.clear();
    held.clear();
    app.let_go_all();
  };
}
