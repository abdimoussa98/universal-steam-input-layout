// The pointer's box: the way it went, and under a gyro that moves it in steps the gate that a tilt has to fill for each.
import {animate, mark, s} from './dom.js';
import {xy} from './art.js';

const half = [94, 52], room = half.map(n => 2 * (n - 12));
// How much larger than life the way is drawn, and at least where it goes in steps, so that each can be seen.
const [FAR, STEPS, NEAR] = [1 / 9, 2, 3];
const [KEPT, FELT] = [160, 400];
const same = (a, b) => a && a[0] === b[0] && a[1] === b[1];
const within = (value, low, high) => Math.max(low, Math.min(high, value));

export class PointerBox {
  constructor(box) {
    this.trail = s('polyline', {class: 'trail'});
    this.hand = s('polyline', {class: 'hand'});
    this.stops = s('path', {class: 'stops'});
    this.gate = s('circle', {class: 'gate'});
    this.built = s('path', {class: 'built'});
    this.pointer = s('circle', {class: 'pointer', r: 3.5});
    box.append(s('svg', {viewBox: `${-half[0]} ${-half[1]} ${2 * half[0]} ${2 * half[1]}`, role: 'img', 'aria-label': 'Where the pointer went'},
      this.hand, this.trail, this.stops, this.gate, this.built, this.pointer));
    this.clear();
  }
  clear() {
    Object.assign(this, {path: [], felt: [], eye: [0, 0], stepping: false, ticks: 0});
  }
  update({pointer, epoch, gyro: {state, threshold, pending, ticks}}) {
    if (epoch !== this.epoch) this.clear();
    this.epoch = epoch;
    const stepping = state === 'on' && threshold > 0;
    if (stepping && !this.stepping) this.felt = [];
    this.stepping = stepping;
    if (!same(this.path.at(-1)?.at, pointer)) this.path.push({at: pointer, step: stepping && this.path.length > 0});
    if (this.path.length > KEPT) this.path.shift();
    // What a tilt has built up and where the pointer stands make up the way the hand went.
    const hand = pointer.map((n, i) => n + pending[i]);
    if (stepping && !same(this.felt.at(-1), hand)) this.felt.push(hand);
    if (this.felt.length > FELT) this.felt.shift();
    this.look(pointer, stepping ? STEPS : FAR);
    this.draw(pointer, hand, stepping && threshold);
    if (ticks > this.ticks) animate(this.gate, [{strokeWidth: 5, opacity: 1}, {strokeWidth: 1.4, opacity: 1}], 260);
    this.ticks = ticks;
  }
  /** Near enough to see the steps, else so that all of the way fits. The view stands still while the pointer is in it. */
  look(pointer, least) {
    const ends = [0, 1].map(i => this.path.map(({at}) => at[i])).map(all => [Math.min(...all), Math.max(...all)]);
    const long = ends.map(([low, high]) => high - low);
    this.scale = within(Math.min(...long.map((n, i) => room[i] / Math.max(n, 1e-6))), least, NEAR);
    this.eye = this.eye.map((eye, i) => {
      if (long[i] * this.scale <= room[i]) return (ends[i][0] + ends[i][1]) / 2;
      const reach = room[i] / 2 / this.scale;
      return within(eye, pointer[i] - reach, pointer[i] + reach);
    });
  }
  draw(pointer, hand, step) {
    const put = at => xy(...at.map((n, i) => (n - this.eye[i]) * this.scale)), [x, y] = put(pointer).split(' ');
    mark(this.trail, 'points', this.path.map(({at}) => put(at)).join(' '));
    mark(this.stops, 'd', this.path.filter(({step}) => step).map(({at}) => `M${put(at)}h0`).join('') || null);
    mark(this.hand, 'points', this.felt.map(put).join(' '));
    for (const node of [this.pointer, this.gate]) { mark(node, 'cx', x); mark(node, 'cy', y); }
    for (const node of [this.gate, this.built]) mark(node, 'hidden', !step);
    mark(this.gate, 'r', (step || 0) * this.scale);
    mark(this.built, 'd', `M${put(pointer)}L${put(hand)}`);
  }
}
