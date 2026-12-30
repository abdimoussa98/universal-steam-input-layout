// Elements from code. The page's policy allows no markup in strings, and none is needed.
import {round} from './art.js';

function build(node, attributes, children) {
  for (const [name, value] of Object.entries(attributes ?? {})) {
    if (value === false || value === null || value === undefined) continue;
    if (name === 'text') node.textContent = value;
    else if (name.startsWith('on')) node.addEventListener(name.slice(2), value);
    else node.setAttribute(name, value === true ? '' : value);
  }
  node.append(...children.flat(2).filter(child => child || child === 0));
  return node;
}
export const h = (tag, attributes, ...children) => build(document.createElement(tag), attributes, children);
export const s = (tag, attributes, ...children) =>
  build(document.createElementNS('http://www.w3.org/2000/svg', tag), attributes, children);
/** Write only what changed, so an idle frame touches nothing. */
export function put(node, text) {
  if (node.textContent !== text) node.textContent = text;
}
export function mark(node, name, value) {
  const plain = typeof value === 'number' ? round(value) : value;
  const next = plain === undefined || plain === null || plain === false ? null : String(plain === true ? '' : plain);
  if (node.getAttribute(name) === next) return;
  if (next === null) node.removeAttribute(name);
  else node.setAttribute(name, next);
}
/** Whether a button that stays in is in. */
export const press = (node, on) => mark(node, 'aria-pressed', on ? 'true' : 'false');
/** What the visitor chose on another visit, and how to keep that. A browser can refuse to: then it is for this visit. */
export function remembered(name) {
  try { return localStorage.getItem(name); } catch { return null; }
}
export function remember(name, value) {
  try { localStorage.setItem(name, value); } catch { /* As above. */ }
}
/** Follow each finger from where it lands until it leaves. `start` gives what to remember of it, or nothing to let it be. */
export function follow(node, start, move, end) {
  const down = new Map();
  node.addEventListener('pointerdown', event => {
    const on = start(event);
    if (!on) return;
    try { node.setPointerCapture(event.pointerId); } catch { /* A finger can be gone before its touch is handled. */ }
    down.set(event.pointerId, on);
  });
  node.addEventListener('pointermove', event => {
    const on = down.get(event.pointerId);
    if (on) move(on, event);
  });
  for (const name of ['pointerup', 'pointercancel', 'lostpointercapture']) {
    node.addEventListener(name, event => {
      const on = down.get(event.pointerId);
      if (down.delete(event.pointerId)) end(on, event);
    });
  }
  return down;
}
/** The nearest of these nodes to a point on the screen that is no further from it than a fingertip reaches, in pixels. */
const FINGER = 12;
export function nearest(nodes, x, y) {
  const far = node => {
    const box = node.getBoundingClientRect();
    return box.width ? Math.hypot(Math.max(box.x - x, 0, x - box.right), Math.max(box.y - y, 0, y - box.bottom)) : Infinity;
  };
  const best = Math.min(...nodes.map(far));
  return best <= FINGER ? nodes.find(node => far(node) === best) : null;
}
const calm = matchMedia('(prefers-reduced-motion: reduce)');
/** Whether this is played with fingers. */
export const touch = matchMedia('(pointer: coarse)');
export const glide = () => calm.matches ? 'auto' : 'smooth';
export function animate(node, frames, ms, easing = 'ease-out') {
  return calm.matches ? null : node.animate(frames, {duration: ms, easing});
}
/** A new word comes up from faint to whatever it stands at. */
export const arrive = node => animate(node, [{opacity: 0.25, offset: 0}], 160);
const pens = new Map();
let pen;
/** How wide a line of text is in the font this machine has. */
export function width(text, size, weight) {
  const key = weight + text;
  if (!pens.has(key)) {
    pen ??= document.createElement('canvas').getContext('2d');
    pen.font = `${weight} 100px ${getComputedStyle(document.body).fontFamily}`;
    pens.set(key, pen.measureText(text).width / 100);
  }
  return pens.get(key) * size;
}
// The drawings are made for letters this wide. A machine whose font is wider gets them narrower before it gets them smaller.
const [sample, designed] = ['Middle Gamepad hold Menu Ctrl Enter', 17.3];
/** Size a line of SVG text to the room it has. */
export function fit(node, text, size, weight, room) {
  const natural = width(text, 1, weight) || 1, narrowest = Math.min(1, Math.max(0.8, designed / width(sample, 1, weight)));
  const squeeze = Math.min(1, Math.max(narrowest, room / (size * natural)));
  const fitted = Math.min(size, Math.floor(10 * room / (natural * squeeze)) / 10);
  mark(node, 'font-size', fitted);
  mark(node, 'lengthAdjust', squeeze < 1 && 'spacingAndGlyphs');
  mark(node, 'textLength', squeeze < 1 && (fitted * natural * squeeze).toFixed(1));
}
/** The line that runs down round a shape while it is timed. Under it goes a dark one, which sets it off from the shape's colour.
 *  On it goes what is left until its key is typed, where that comes before the end, and a mark where it is. */
export const countdown = d => ['rim', 'timer', 'until', 'split'].map(kind => s('path', {class: kind, d, pathLength: 1}));
/** How much of the line is left, and of the part of it before the mark. It runs down from its end, so the mark is met first. */
export function countDown([rim, line, until, split], timer) {
  const left = timer ? Math.max(0, 1 - timer.progress) : 0, at = timer?.mark ? 1 - timer.mark : 1, some = n => n.toFixed(5);
  for (const whole of [rim, line]) mark(whole, 'stroke-dasharray', left ? `${some(left)} 1` : '0 1');
  mark(until, 'stroke-dasharray', left > at ? `${some(left - at)} 2` : '0 1');
  mark(split, 'stroke-dasharray', left > at ? `${SPLIT} 2` : '0 1');
  if (left > at) [[until, at], [split, at - SPLIT / 2]].forEach(([node, from]) => mark(node, 'stroke-dashoffset', some(-from)));
  for (const node of [line, until]) mark(node, 'data-tone', timer?.family);
}
const SPLIT = 0.016; // how long the mark is, of the whole way round
/** One line of SVG text that fits itself to the room it has. Returns how to change it. */
export function legend(parent, [x, y], room, size, name, weight = 600) {
  const node = s('text', {x, y, class: `legend ${name}`, 'font-weight': weight, 'font-size': size});
  parent.append(node);
  let had;
  return Object.assign((text, space = room, tall = size) => {
    const same = node.textContent === text;
    if (same && had === space) return false;
    had = space;
    put(node, text);
    // A comma as tall as a letter is a speck.
    fit(node, text, /^[.,'`]$/.test(text) ? Math.min(tall * 1.35, Math.max(tall, room)) : tall, weight, space);
    if (text && !same) arrive(node);
    return true;
  }, {node, move: (nx, ny) => { mark(node, 'x', nx); mark(node, 'y', ny); }});
}
