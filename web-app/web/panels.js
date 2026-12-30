// The left side and the strip over the controller: the layers that are on, each with what it waits for, and what happened.
import {animate, h, mark, put} from './dom.js';
import {paintTimer} from './paint.js';

const seconds = ms => ms >= 1000 ? `${(ms / 1000).toFixed(1)} s` : `${Math.ceil(ms)} ms`;
/** One row per item, reused by its key so that a layer that stays doesn't flicker. */
function rows(list, items, key, make, update) {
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
/** A bar that fills once. Until something happens on its way it is white, as the ring is, and a line shows where. */
function runBar(bar, progress, at) {
  const [fill, until, line] = bar.children, parted = at > 0 && at < 1;
  fill.style.transform = `scaleX(${progress})`;
  until.style.transform = `scaleX(${parted ? Math.min(progress, at) : 0})`;
  mark(line, 'hidden', !parted);
  line.style.left = `${100 * (parted ? at : 0)}%`;
}
export class Panels {
  constructor(find) {
    this.stack = find('stack');
    this.rail = find('rail');
    this.headline = find('rail-title');
    this.log = find('log');
  }
  /** `idle` is what to say of the controller while nothing is held. */
  update(view, controller, idle) {
    rows(this.stack, view.stack, layer => layer.title,
      () => h('li', {}, h('i', {class: 'dot'}), h('b'), h('span'), h('ul')),
      (node, {title, name, owner, kind}) => {
        mark(node, 'data-tone', kind);
        put(node.children[1], name);
        put(node.children[2], owner);
        this.waits(node.children[3], view.timers.filter(timer => timer.layer === title), view.now, controller);
      });
    this.updateRail(view.rail, controller, idle);
    this.tell(view);
  }
  /** What a layer will do by itself, and how long until it does. */
  waits(list, timers, now, controller) {
    rows(list, nth(timers, t => `${t.owner} ${t.start} ${t.due}`), t => t.key,
      () => h('li', {}, h('p'), h('span'), h('div', {class: 'track'}, h('i'), h('b'), h('u'))),
      (node, timer) => {
        const [what, left, bar] = node.children, [next] = timer.steps;
        paintTimer(node, controller, timer.controls.at(-1), timer.family);
        put(what, next.outcome);
        put(left, `in ${seconds(next.due - now)}`);
        runBar(bar, timer.progress, timer.mark);
      });
  }
  /** The acts that changed take the place of what was said of them before. */
  tell({epoch, acts}) {
    if (epoch !== this.epoch) this.acts = new Map();
    else if (!acts.length) return;
    this.epoch = epoch;
    for (const act of acts) this.acts.set(act.id, act);
    const told = [...this.acts.values()].sort((a, b) => b.id - a.id).slice(0, 50);
    this.acts = new Map(told.map(act => [act.id, act]));
    rows(this.log, told, act => act.id,
      () => h('li', {}, h('div', {}, h('b'), h('span')), h('p')),
      (node, {name, how, going, came, nothing}) => {
        const [head, what] = node.children;
        mark(node, 'data-going', going);
        put(head.children[0], name);
        put(head.children[1], how);
        rows(what, came, one => one.text, () => h('span', {}, h('b'), h('i')), (bit, {text, tone, count, on}) => {
          mark(bit, 'data-tone', tone || null);
          mark(bit, 'data-on', on);
          put(bit.children[0], text);
          put(bit.children[1], count > 1 ? `×${count}` : '');
        });
        mark(what, 'data-nothing', nothing);
      });
  }
  updateRail(rail, controller, idle) {
    const [bar, note, ways] = ['.track', '.left-over', '.ways'].map(name => this.rail.querySelector(name));
    mark(this.rail, 'data-phase', rail?.phase ?? 'idle');
    paintTimer(this.rail, controller, rail?.owner);
    if (!this.rail.hasAttribute('data-routes')) put(this.headline, rail?.headline ?? 'Nothing is held');
    put(note, !rail ? idle : rail.remaining_ms === null ? '' : `${seconds(rail.remaining_ms)} left`);
    runBar(bar, rail?.progress ?? 0, rail?.marker);
    rows(ways, rail?.ways ?? [], way => way.how, () => h('li', {}, h('b'), h('span')), (node, {how, what}) => {
      put(node.firstChild, how);
      put(node.lastChild, what);
    });
  }
}
