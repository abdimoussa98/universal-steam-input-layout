// The left side and the strip over the controller: the layers that are on, what is timed, and what happened.
import {animate, h, mark, put} from './dom.js';

const seconds = ms => ms >= 1000 ? `${(ms / 1000).toFixed(1)} s` : `${Math.ceil(ms)} ms`;
/** One row per item, reused by its key so that a layer that stays doesn't flicker. */
export function rows(list, items, key, make, update) {
  const old = new Map([...list.children].map(node => [node.dataset.key, node]));
  items.forEach((item, i) => {
    const id = String(key(item, i));
    let node = old.get(id);
    old.delete(id);
    if (!node) {
      node = make(item);
      node.dataset.key = id;
      animate(node, [{opacity: 0, transform: 'translateY(-4px)'}, {opacity: 1, transform: 'none'}], 140);
    }
    update(node, item);
    if (list.children[i] !== node) list.insertBefore(node, list.children[i] ?? null);
  });
  for (const node of old.values()) node.remove();
}
const nth = (items, by) => {
  const seen = new Map();
  return items.map(item => {
    const id = by(item), n = seen.get(id) ?? 0;
    seen.set(id, n + 1);
    return {...item, key: n ? `${id} ${n}` : id};
  });
};
export class Panels {
  constructor(find) {
    this.stack = find('stack');
    this.timers = find('timers');
    this.rail = find('rail');
    this.headline = find('rail-title');
    this.log = find('log');
    this.idle = 'Click or touch a control. Drag a stick, a pad, or the body to tilt it. Right-click keeps a button held.';
  }
  update(view) {
    rows(this.stack, view.stack, layer => layer.title,
      () => h('li', {}, h('i', {class: 'dot'}), h('b'), h('span')),
      (node, {name, owner, kind}) => {
        mark(node, 'data-tone', kind);
        put(node.children[1], name);
        put(node.children[2], owner);
      });
    rows(this.timers, nth(view.timers, t => `${t.owner} ${t.layer} ${t.start} ${t.due}`), t => t.key,
      () => h('li', {}, h('div', {}, h('b'), h('span')), h('p'), h('progress', {max: 1})),
      (node, timer) => {
        const [head, what, bar] = node.children;
        mark(node, 'data-tone', timer.family);
        put(head.children[0], timer.owner || 'Layout');
        put(head.children[1], seconds((timer.due - view.now) * view.scale));
        put(what, timer.outcome);
        bar.value = timer.progress;
      });
    mark(this.timers, 'data-empty', !view.timers.length);
    this.updateRail(view.rail);
    if (view.epoch !== this.epoch) this.log.replaceChildren();
    this.epoch = view.epoch;
    for (const event of view.events) this.note(event);
  }
  updateRail(rail) {
    const [bar, note, ways] = this.rail.children;
    mark(this.rail, 'data-phase', rail?.phase ?? 'idle');
    put(this.headline, rail?.headline ?? 'Nothing is held');
    put(note, !rail ? this.idle : rail.remaining_ms === null ? '' : `${seconds(rail.remaining_ms)} left`);
    bar.firstElementChild.style.transform = `scaleX(${rail?.progress ?? 0})`;
    mark(bar.lastElementChild, 'hidden', !(rail?.marker > 0 && rail.marker < 1));
    bar.lastElementChild.style.left = `${100 * (rail?.marker ?? 0)}%`;
    rows(ways, rail?.ways ?? [], way => way.how, () => h('li', {}, h('b'), h('span')), (node, {how, what}) => {
      put(node.firstChild, how);
      put(node.lastChild, what);
    });
  }
  note({kind, text, at, what, from, level}) {
    const line = {press: '●', release: '○', add: '+', remove: '−', down: '↧', up: '↥', tap: '↧', carry: '↷'}[kind];
    if (!line) return;
    const said = {press: text, release: text, add: `${text} on`, remove: `${text} off`,
      down: `${text} down`, up: `${text} up`, tap: text, carry: `${text} stays down`}[kind];
    const quiet = ['release', 'up', 'remove'].includes(kind);
    const layer = ['add', 'remove'].includes(kind);
    this.log.prepend(h('li', {class: quiet ? 'quiet' : '', 'data-tone': layer ? what : '', 'data-kind': kind, title: from.length ? `From ${from.join(' + ')}` : ''},
      h('time', {}, (at / 1000).toFixed(2)), h('i', {}, line), h('span', {}, said)));
    while (this.log.children.length > 80) this.log.lastChild.remove();
  }
}
