// What the gyro makes of a tilt, in the motion card: how far it is on its way to the next step of the mouse, and where the
// mouse went. In steps that is a row of dots, one for each, and with a smooth gyro a line.
import {animate, h, mark, put, s} from './dom.js';
import {xy} from './art.js';

const [R, WIDE, HIGH] = [30, 140, 56]; // the ring, and the room for the trail
const SCALE = 1.5; // how large the mouse's way is drawn
const DOTS = 26, LINE = 90; // how much of it stays
/** The tilt since the last step. Its edge is the least the gyro has to turn for the mouse to move. */
export class Ring {
  constructor(node) {
    this.full = s('circle', {class: 'full'});
    this.way = s('path', {class: 'way'});
    this.dot = s('circle', {class: 'now', r: 4.4});
    this.edge = s('circle', {class: 'edge', r: R - 3});
    this.svg = s('svg', {viewBox: `${-R - 4} ${-R - 4} ${2 * R + 8} ${2 * R + 8}`, role: 'img', 'aria-label': 'How far the tilt is on its way to the next step'}, this.edge, this.full, this.way, this.dot);
    this.node = node;
    node.append(this.svg);
    this.taken = 0;
  }
  update(step) {
    mark(this.node, 'hidden', !step);
    if (!step) return;
    const [x, y] = step.at.map(n => n * (R - 3)), far = Math.min(1, Math.hypot(...step.at));
    mark(this.full, 'r', far * (R - 3));
    mark(this.way, 'd', `M0 0L${xy(x, y)}`);
    mark(this.dot, 'cx', x);
    mark(this.dot, 'cy', y);
    if (step.taken > this.taken) animate(this.edge, [{strokeWidth: 5, strokeOpacity: 1}, {}], 240);
    this.taken = step.taken;
  }
}
/** Where the mouse went. The end of it stays in view, and it begins anew with a gyro that comes on. */
export class Trail {
  constructor(node) {
    this.line = s('polyline', {class: 'line'});
    this.dots = Array.from({length: DOTS}, () => s('circle', {r: 2.3}));
    this.lead = s('path', {class: 'lead', d: 'M0 0L0 13.5L3.4 10.6L5.7 15.6L8 14.6L5.8 9.7L10.2 9.4Z'});
    this.view = s('g', {}, this.line, ...this.dots, this.lead);
    this.count = h('p', {class: 'steps-taken'}, h('b'), h('span'));
    this.svg = s('svg', {viewBox: `0 0 ${WIDE} ${HIGH}`, role: 'img', 'aria-label': 'Where the mouse went'}, this.view);
    this.node = node;
    node.append(this.svg, this.count);
    this.forget();
  }
  forget() { Object.assign(this, {way: [], at: [WIDE * 0.42, HIGH / 2], key: null, taken: 0}); }
  update({state, step, layer}, [x, y]) {
    const key = state === 'on' ? `${layer?.tone} ${Boolean(step)}` : null, taken = step?.taken ?? 0;
    mark(this.node, 'hidden', !key);
    if (!key) return void this.forget();
    if (key !== this.key) Object.assign(this, {way: [[x, y]], key, from: taken});
    const [px, py] = this.way.at(-1);
    if (x !== px || y !== py) {
      // Of several steps in one frame each has its dot, on the straight way between.
      const parts = step ? Math.max(1, Math.min(DOTS, taken - this.taken)) : 1;
      for (let i = 1; i <= parts; i++) this.way.push([px + (x - px) * i / parts, py + (y - py) * i / parts]);
      this.way = this.way.slice(step ? -DOTS : -LINE);
    }
    this.taken = taken;
    this.draw(Boolean(step), [x, y]);
    put(this.count.firstChild, step ? taken - this.from : '');
    put(this.count.lastChild, !step ? '' : taken - this.from === 1 ? 'step' : 'steps');
  }
  draw(steps, [x, y]) {
    // The view goes along once the end of the way would leave it.
    const within = (n, from, to) => Math.min(to, Math.max(from, n));
    const end = [x * SCALE + this.at[0], y * SCALE + this.at[1]], seen = [within(end[0], 12, WIDE - 18), within(end[1], 9, HIGH - 18)];
    this.at = this.at.map((n, i) => n + seen[i] - end[i]);
    const spot = ([a, b]) => [a * SCALE + this.at[0], b * SCALE + this.at[1]];
    mark(this.line, 'points', steps ? '' : this.way.map(point => xy(...spot(point))).join(' '));
    this.dots.forEach((dot, i) => {
      const point = steps && this.way[i];
      mark(dot, 'visibility', point ? null : 'hidden');
      if (!point) return;
      const [cx, cy] = spot(point);
      mark(dot, 'cx', cx);
      mark(dot, 'cy', cy);
      mark(dot, 'opacity', (i + 1) / this.way.length);
    });
    mark(this.lead, 'transform', `translate(${xy(...seen)})`);
  }
}
