// Fingers, a mouse and the keyboard on the drawn controller. This only says what was touched and where:
// what it does, and when, is the layout's business.
import {wayOf, ways} from './art.js';
import {ownerOf} from './controller.js';
import {follow} from './dom.js';

const still = 6; // pixels a finger may wander and still have tapped
const edge = 0.9; // where a press meant for a pad's edge lands
const rest = 130; // how long one stays on a key that a slide can start on before it presses, in milliseconds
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
    return {node: part.node, source, id: source, part, [part.stick ? 'stick' : 'pad']: source, press: false, touch: true};
  };
  const target = event => {
    if (pointer.mode === 'tilt' && event.type !== 'keydown') return null; // It is the controller that is held.
    const {parts} = controller(), at = event.pointerType === 'touch' ? event : event.changedTouches?.[0], under = ownerOf(event.target);
    // A fingertip covers more than its middle: beside a key it still means the key.
    const meant = at && (under ? parts.get(under.pad)?.near(at.clientX, at.clientY) : controller().near(at.clientX, at.clientY));
    const node = meant || event.target, on = ownerOf(node);
    if (!on || !root.contains(on.node)) return null;
    const source = on.source ?? on.control.split('/')[0];
    if (pointer.touches(source) && !on.node.matches('[data-kept]')) return touched(source);
    return {...on, part: parts.get(on.source ?? on.id), press: Boolean(on.map), key: node.closest('[data-way]')?.dataset.way};
  };
  const surface = (hand, on, at) => app.thumb(on.source, hand, new Float64Array(at), on.press);
  const keep = (on, at) => {
    if (on.control) app.latch(on.control);
    else if (on.stick || on.touch || on.node.matches('[data-parked]')) app.park(on.source, ...at);
    else return false;
    return true;
  };
  /** The finger is down where it landed, or, on a key of a pad, at the key's place. */
  const stay = on => {
    clearTimeout(on.wait);
    on.wait = 0;
    if (on.control) app.hold(on.control, on.hand);
    else surface(on.hand, on, on.key ? places[on.key] : on.landed);
    wake();
  };
  /** It slid off a key before it pressed: it is a thumb on the pad, or on the stick. */
  const slip = on => {
    const source = on.source ?? on.control.split('/')[0], part = controller().parts.get(source);
    Object.assign(on, {control: null, press: false, key: null, source, part, landed: place(controller().node, part, {clientX: on.from[0], clientY: on.from[1]})});
    stay(on);
  };
  const down = follow(root, event => {
    const on = target(event);
    if (!on || event.button === 1) return null;
    event.preventDefault();
    event.target.closest('[tabindex]')?.focus({preventScroll: true, focusVisible: false});
    // A thumb that only touches a stick has it upright, wherever on its cap or ring it came down, and leans it from there.
    if (on.stick && on.touch) {
      const {x, y} = drawn(controller().node, event);
      on.part = {...on.part, at: [x, y]};
    }
    const landed = on.source && place(controller().node, on.part, event);
    const other = event.button === 2 || event.ctrlKey || event.shiftKey;
    // What is kept lets go at the next press of any kind.
    const stays = on.node.matches('[data-kept],[data-parked]') || (on.control || on.stick || on.touch) && (other || keeping());
    if (stays && keep(on, landed)) return void wake();
    if (other && !on.touch) on.press = true;
    const finger = {...on, hand: `finger ${event.pointerId}`, landed, from: [event.clientX, event.clientY]};
    // A thumb leans a stick from its middle, where the click key is. A mouse has the ring for that.
    const slides = on.control ? event.pointerType === 'touch' && on.control.endsWith('stick/click') : on.key && on.part.slides;
    if (slides && !other) finger.wait = setTimeout(() => stay(finger), rest);
    else stay(finger);
    return finger;
  }, (on, event) => {
    if (on.control && !on.wait) return;
    on.moved ||= Math.hypot(event.clientX - on.from[0], event.clientY - on.from[1]) >= still;
    if (!on.moved) return;
    if (on.wait) slip(on);
    surface(on.hand, on, place(controller().node, on.part, event));
    wake();
  }, (on, event) => {
    if (on.wait) {
      clearTimeout(on.wait);
      if (event.type !== 'pointerup') return;
      if (on.control) app.click(on.control);
      else app.tap(on.source, ...places[on.key]);
    } else app.let_go(on.hand);
    // A tap is no swipe. Show what one looks like.
    if (on.pad && !on.press && !on.moved && on.part.swipes) on.part.show(wayOf(...on.landed));
    wake();
  });
  // A phone would scroll, zoom or select from here before it asks what the drawing makes of a finger.
  root.addEventListener('touchstart', event => { if (pointer.mode === 'tilt' || target(event)) event.preventDefault(); }, {passive: false});
  root.addEventListener('contextmenu', event => { if (target(event)) event.preventDefault(); });
  let slide = {at: -Infinity};
  root.addEventListener('wheel', event => {
    const on = target(event);
    if (!on?.part.swipes || event.ctrlKey) return;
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
    if (event.shiftKey && keep(on, ways[way] ?? (on.touch ? [0, 0] : ways[0]))) return wake();
    if (on.control && press) app.hold(on.control, hand);
    else if (on.control) return;
    else if (on.stick && press && !on.touch) app.hold(`${on.source}/click`, hand);
    else if (on.pad && press && !on.touch) return;
    else if (on.pad && !press) return app.flick(on.source, way), wake();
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
