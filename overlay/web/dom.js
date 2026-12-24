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
