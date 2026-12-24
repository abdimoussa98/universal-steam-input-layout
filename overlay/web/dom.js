// Elements from code. The page's policy allows no markup in strings, and none is needed.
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
  const next = value === undefined || value === null || value === false ? null : String(value === true ? '' : value);
  if (node.getAttribute(name) === next) return;
  if (next === null) node.removeAttribute(name);
  else node.setAttribute(name, next);
}
const calm = matchMedia('(prefers-reduced-motion: reduce)');
export function animate(node, frames, ms, easing = 'ease-out') {
  return calm.matches ? null : node.animate(frames, {duration: ms, easing});
}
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
const [sample, designed] = ['Middle Gamepad hold Menu Keys Enter', 17.3];
/** Size a line of SVG text to the room it has. */
export function fit(node, text, size, weight, room) {
  const natural = width(text, 1, weight) || 1, narrowest = Math.min(1, Math.max(0.8, designed / width(sample, 1, weight)));
  const squeeze = Math.min(1, Math.max(narrowest, room / (size * natural)));
  const fitted = Math.min(size, Math.floor(10 * room / (natural * squeeze)) / 10);
  mark(node, 'font-size', fitted);
  mark(node, 'lengthAdjust', squeeze < 1 && 'spacingAndGlyphs');
  mark(node, 'textLength', squeeze < 1 && (fitted * natural * squeeze).toFixed(1));
}
