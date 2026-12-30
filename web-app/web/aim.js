// What the gyro makes of a tilt, in the motion card: how far it is on its way to the next step of the mouse, and where the
// mouse went. In steps that is a row of dots, one for each, and with a smooth gyro a short fading trail.
import {animate, h, mark, put, s} from './dom.js';
import {xy} from './art.js';

const [R, WIDE, HIGH] = [30, 140, 56]; // the ring, and the room for the trail
const SCALE = 1.5; // how large the mouse's way is drawn
const DOTS = 26, LINE = 24, FADE = 380; // a short tail, in milliseconds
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
    this.lines = Array.from({length: LINE}, () => s('line', {class: 'line'}));
    this.dots = Array.from({length: DOTS}, () => s('circle', {r: 2.3}));
    this.lead = s('circle', {class: 'lead', r: 3.6});
    this.trail = s('g', {}, ...this.lines, ...this.dots);
    this.view = s('g', {}, this.trail, this.lead);
    this.count = h('p', {class: 'steps-taken'}, h('b'), h('span'));
    this.svg = s('svg', {viewBox: `0 0 ${WIDE} ${HIGH}`, role: 'img', 'aria-label': 'Where the mouse went'}, this.view);
    this.node = node;
    node.append(this.svg, this.count);
    this.forget();
  }
  forget() {
    cancelAnimationFrame(this.frame);
    this.lines.forEach(line => {
      line.until = 0;
      mark(line, 'visibility', 'hidden');
    });
    this.dots.forEach(dot => mark(dot, 'visibility', 'hidden'));
    Object.assign(this, {way: [], key: null, taken: 0});
  }
  fade() {
    cancelAnimationFrame(this.frame);
    const now = performance.now();
    let active = false;
    for (const line of this.lines) {
      if (!line.until) continue;
      const left = (line.until - now) / FADE;
      if (left <= 0) {
        mark(line, 'visibility', 'hidden');
        line.until = 0;
      } else {
        mark(line, 'opacity', left * left);
        active = true;
      }
    }
    if (active) this.frame = requestAnimationFrame(() => this.fade());
  }
  update({state, step, layer}, [x, y]) {
    const key = state === 'on' ? `${layer?.tone} ${Boolean(step)}` : null, taken = step?.taken ?? 0;
    mark(this.node, 'hidden', !key);
    if (key !== this.key) {
      this.forget();
      this.key = key;
      this.from = this.taken = taken;
      this.origin = [x, y];
      this.at = [0, 0];
      this.segment = 0;
    }
    if (!key) return;
    const [a,b] = this.at, [x0,y0] = this.origin;
    const u = (x - x0) * SCALE, v = (y - y0) * SCALE;
    // Keep the latest position in view without flattening turns or
    // stacking successive cursor steps at the edge.
    const bound = (n, size) => Math.max(6, Math.min(size - 6, size / 2 + n));
    const cx = bound(u, WIDE), cy = bound(v, HIGH);
    mark(this.trail, 'transform', 'translate(' + xy(cx - u, cy - v) + ')');
    if (step && taken !== this.taken) {
      const parts = Math.min(DOTS, taken - this.taken);
      for (let i = 1; i <= parts; i++) this.way.push([a + (u - a) * i / parts, b + (v - b) * i / parts]);
      this.way = this.way.slice(1 - DOTS);
      this.dots.forEach((dot, i) => {
        const point = this.way[i];
        mark(dot, 'visibility', point ? null : 'hidden');
        if (!point) return;
        mark(dot, 'cx', point[0]);
        mark(dot, 'cy', point[1]);
        mark(dot, 'opacity', (i + 1) / this.way.length);
      });
    } else if (!step && (a !== u || b !== v)) {
      const line = this.lines[this.segment++ % LINE];
      line.until = performance.now() + FADE;
      for (const [name, value] of Object.entries({x1:a, y1:b, x2:u, y2:v})) mark(line, name, value);
      mark(line, 'visibility', null);
      this.fade();
    }
    this.at = [u, v];
    this.taken = taken;
    mark(this.lead, 'transform', 'translate(' + xy(cx, cy) + ')');
    put(this.count.firstChild, step ? taken - this.from : '');
    put(this.count.lastChild, !step ? '' : taken - this.from === 1 ? 'step' : 'steps');
  }
}
