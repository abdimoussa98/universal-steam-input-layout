// Fingers, a mouse and the keyboard on the drawn controller. This only says what was pressed or touched, and where:
// what it does, and when, is the layout's business.
import {wayOf, ways} from './art.js';
import {ownerOf} from './controller.js';
import {follow} from './dom.js';

const still = 6; // pixels a finger may wander and still have tapped
const edge = 0.9; // where a press meant for a pad's edge lands
const rest = 130; // how long a pointer stays on a stick's cap before it clicks that rather than lean the stick, in milliseconds
const scrolled = 40; // how far two fingers on a laptop's trackpad go before it is a swipe, in pixels
const pause = 160; // and how long they rest before another one, in milliseconds
const drawn = (svg, event) => new DOMPoint(event.clientX, event.clientY).matrixTransform(svg.getScreenCTM().inverse());
/** Where a pointer is on a surface, from -1 to 1 each way. */
function place(svg, part, event) {
  const point = drawn(svg, event);
  const [dx, dy] = [point.x - part.at[0], point.y - part.at[1]], turn = -part.angle * Math.PI / 180;
  const at = [(dx * Math.cos(turn) - dy * Math.sin(turn)) / part.half[0], (dx * Math.sin(turn) + dy * Math.cos(turn)) / part.half[1]];
  const far = Math.hypot(...at);
  if (part.stick && far > 1) return at.map(n => n / far);
  return at.map(n => Math.min(1, Math.max(-1, n)));
}
const keys = {ArrowUp: 0, ArrowRight: 1, ArrowDown: 2, ArrowLeft: 3};
const places = [...ways, [0, 0]].map(way => way.map(n => n * edge));

/** `app` is the running layout, `controller` the drawing that is up now, `pointer` what a press on it does, and `keeping`
 *  whether the next one is to stay. */
export function installHands(root, {app, controller, pointer, keeping, wake}) {
  /** The whole stick or pad, for a thumb that only touches it. */
  const touched = source => {
    const part = controller().parts.get(source);
    return {node: part.node, source, id: source, part, [part.stick ? 'stick' : 'pad']: source, touch: true};
  };
  /** What a press here is for. It either touches a stick or a pad or does what a thumb does with force, never both. */
  const target = event => {
    const {parts} = controller(), at = event.pointerType === 'touch' ? event : event.changedTouches?.[0], under = ownerOf(event.target);
    // A fingertip covers more than its middle: beside a key it still means the key.
    const meant = at && (under ? under.node === event.target.closest('[data-pad]') && parts.get(under.pad).near(at.clientX, at.clientY) : controller().near(at.clientX, at.clientY));
    const node = meant || event.target, on = ownerOf(node);
    if (!on || !root.contains(on.node)) return null;
    if (!pointer.answers(on)) return null;
    if (pointer.touches(on.surface, event.pointerType && event.shiftKey) && !on.node.matches('[data-kept]')) return touched(on.surface);
    return {...on, part: parts.get(on.source ?? on.id), press: Boolean(on.surface), key: node.closest('[data-way]')?.dataset.way};
  };
  const surface = (hand, on, at) => app.thumb(on.source, hand, new Float64Array(at), on.press);
  /** Whether a thumb was left on it. The keys of a pad lie on that pad. */
  const parked = on => on.node.matches('[data-parked]') || Boolean(on.pad) && on.part.node.matches('[data-parked]');
  const keep = (on, at) => {
    if (on.control) app.latch(on.control);
    else if (on.stick || on.touch || parked(on)) app.park(on.source, ...at, on.press);
    else return false;
    return true;
  };
  /** The finger is down where it landed, or, on a key of a pad, at the key's place. */
  const stay = on => {
    clearTimeout(on.wait);
    on.wait = 0;
    if (on.control) app.hold(on.control, on.hand);
    else surface(on.hand, on, on.key && !on.part.map ? places[on.key] : on.landed);
    wake();
  };
  /** It moves on from a stick's cap: from now on it leans the stick. If it has clicked that by then, it holds it clicked. */
  const lean = on => {
    const source = on.surface;
    clearTimeout(on.wait);
    Object.assign(on, {wait: 0, control: null, source, stick: source, part: controller().parts.get(source)});
  };
  /** A tap that only touched a stick can be the second of a double tap, which leaves the thumb there. */
  const lift = (on, hand) => on.touch && on.stick && !on.moved ? app.untouch(on.source, hand) : app.let_go(hand);
  const down = follow(root, event => {
    const on = target(event);
    if (!on || event.button === 1) return null;
    event.preventDefault();
    event.target.closest('[tabindex]')?.focus({preventScroll: true, focusVisible: false});
    // A thumb that only touches a stick has it upright, wherever on its cap or ring it came down.
    const landed = on.stick && on.touch ? [0, 0] : on.source && place(controller().node, on.part, event);
    const other = event.button === 2 || event.ctrlKey || event.shiftKey && !(on.touch && pointer.mode === 'both');
    // What is kept lets go at the next press of any kind.
    const stays = on.node.matches('[data-kept]') || parked(on) || (on.control || on.stick || on.touch) && (other || keeping());
    if (stays && keep(on, landed)) return void wake();
    if (on.touch && pointer.mode === 'both') pointer.tool.textContent = 'Press';
    const finger = {...on, hand: `finger ${event.pointerId}`, landed, from: [event.clientX, event.clientY]};
    // A stick leans from its middle too, where the click key is, so that waits a little for which of the two this is.
    if (on.control && on.surface && !other) finger.wait = setTimeout(() => stay(finger), rest);
    else stay(finger);
    return finger;
  }, (on, event) => {
    if (on.control && !on.surface) return;
    on.moved ||= Math.hypot(event.clientX - on.from[0], event.clientY - on.from[1]) >= still;
    // What is pressed stays pressed where it was. What only touches a stick doesn't lean it: that aims, in `tilt.js`.
    if (!on.moved || on.press && on.pad && !on.part.map || on.touch && on.stick && pointer.mode === 'touch') return;
    if (on.control) lean(on);
    on.landed = place(controller().node, on.part, event);
    surface(on.hand, on, on.landed);
    if (on.pad && on.extra) surface(on.extra, {...on, press:true}, on.landed);
    wake();
  }, (on, event) => {
    if (on.extra) app.let_go(on.extra);
    if (on.touch && pointer.mode === 'both' && ![...down.values()].some(other => other.touch))
      pointer.tool.textContent = pointer.glide ? 'Glide' : 'Press';
    if (on.wait) {
      clearTimeout(on.wait);
      if (event.type !== 'pointerup') return;
      app.click(on.control);
    } else lift(on, on.hand);
    // A tap is no swipe. Show what one looks like.
    if (event.type === 'pointerup' && on.pad && on.touch && !on.part.map && !on.moved && on.part.swipes) on.part.show(wayOf(...on.landed));
    wake();
  });
  // A second hand keeps contact independent of pressure, just like the
  // capacitive and click reports from a controller.
  const pressure = (active, event) => {
    let handled = false;
    for (const on of down.values()) {
      if (!on.touch || (active ? pointer.mode !== 'both' || on.extra : !on.extra)) continue;
      if (active) {
        on.extra = 'pressure ' + on.hand;
        if (on.pad) surface(on.extra, {...on, press:true}, on.landed);
        else app.hold(on.source + '/click', on.extra);
      } else {
        app.let_go(on.extra);
        on.extra = null;
      }
      handled = true;
    }
    if (handled) {
      event.preventDefault();
      wake();
    }
    return handled;
  };
  const tool = pointer.tool;
  tool.onpointerdown = e => {
    if (!pressure(true, e)) return;
    tool.setPointerCapture(e.pointerId);
    tool.textContent = 'Pressed';
  };
  tool.onlostpointercapture = e => {
    pressure(false, e);
    tool.textContent = [...down.values()].some(on => on.touch) ? 'Press' : pointer.glide ? 'Glide' : 'Press';
  };
  tool.addEventListener('click', e => {
    if ([...down.values()].some(on => on.touch)) e.stopImmediatePropagation();
  }, true);
  window.addEventListener('keydown', e => {
    if (e.code !== 'Space' || ![...down.values()].some(on => on.touch && pointer.mode === 'both')) return;
    e.preventDefault();
    e.stopPropagation();
    if (!e.repeat) pressure(true, e);
  }, true);
  window.addEventListener('keyup', e => { if (e.code === 'Space') pressure(false, e); });
  // A phone would scroll, zoom or select from here before it asks what the drawing makes of a finger.
  root.addEventListener('touchstart', event => { if (target(event) || pointer.grips(event)) event.preventDefault(); }, {passive: false});
  root.addEventListener('contextmenu', event => { if (target(event)) event.preventDefault(); });
  let slide = {at: -Infinity};
  root.addEventListener('wheel', event => {
    const on = target(event);
    if (!on?.touch || !on.part.swipes || event.ctrlKey) return;
    event.preventDefault();
    if (event.timeStamp - slide.at > pause) slide = {x: 0, y: 0};
    // Where the page follows the fingers, it is told to go the other way.
    const turn = event.webkitDirectionInvertedFromDevice ?? navigator.platform.startsWith('Mac') ? -1 : 1;
    Object.assign(slide, {at: event.timeStamp, x: slide.x + event.deltaX * turn, y: slide.y + event.deltaY * turn});
    if (slide.spent || Math.hypot(slide.x, slide.y) < scrolled) return;
    slide.spent = true;
    app.flick(on.source, wayOf(slide.x, slide.y));
    wake();
  }, {passive: false});
  const held = new Map();
  const release = code => {
    const on = held.get(code);
    if (!held.delete(code)) return;
    lift(on, `key ${code}`);
    wake();
  };
  root.addEventListener('keydown', event => {
    const on = target(event), way = keys[event.code], press = ['Space', 'Enter'].includes(event.code);
    if (!on || (way === undefined && !press) || event.metaKey || event.altKey || event.ctrlKey) return;
    event.preventDefault();
    if (event.repeat || held.has(event.code)) return;
    const hand = `key ${event.code}`;
    if (event.shiftKey && keep(on, on.touch && on.stick ? [0, 0] : ways[way] ?? (on.touch ? [0, 0] : ways[0]))) return wake();
    if (!press && (on.control || on.touch)) {
      if (on.pad) app.flick(on.source, way);
      return wake();
    }
    if (on.control || on.stick && press && !on.touch) app.hold(on.control ?? `${on.source}/click`, hand);
    else surface(hand, on, press ? [0, 0] : ways[way].map(n => n * (on.pad ? edge : 1)));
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
