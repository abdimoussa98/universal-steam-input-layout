// A trackpad, drawn once for all it does. It has five places: the four ways out, and the middle. Each has a plain word
// for touching or swiping the pad there, and a key for pressing it there.
import {animate, legend, mark, s, width} from './dom.js';
import {box, chevron, padPath, spin, ways, xy} from './art.js';

const titles = {left_trackpad: 'Left pad', right_trackpad: 'Right pad', center_trackpad: 'Touchpad'};
const FINGER = 12; // how far beside a key a fingertip can land and still mean it, in pixels
const EDGE = 1.2; // past the corners, where the pad's own outline cuts it off

export class Pad {
  constructor(source, {at, angle, ...shape}, size) {
    const [x, y] = shape.size.map(n => n / 2), outline = padPath(shape), cut = `cut-${source}`;
    Object.assign(this, {at, half: [x, y], angle, title: titles[source]});
    this.zones = [...ways, 'middle'].map(() => s('path', {class: 'zone', 'clip-path': `url(#${cut})`}));
    this.track = s('path', {class: 'swipe'});
    this.thumb = s('circle', {class: 'thumb', r: size(7)});
    this.ghost = s('circle', {class: 'ghost', r: size(7)});
    const keys = s('g', {class: 'press', 'data-map': source, tabindex: 0, role: 'button'});
    this.node = s('g', {class: 'surface', 'data-pad': source, tabindex: 0, role: 'button', transform: `translate(${xy(...at)}) rotate(${angle})`},
      s('clipPath', {id: cut}, s('path', {d: outline})), s('path', {class: 'face', d: outline}), this.zones, this.track, keys);
    // Half way down, a pad that narrows is this much less wide.
    const half = [x * (1 - (shape.taper ?? 0) * 0.6), y];
    this.places = [...ways, [0, 0]].map((way, i) => new Place(this.node, keys, way, i, half, size));
    this.node.append(this.ghost, this.thumb);
    this.words = this.places.map(place => place.word.node);
    this.press = {node: keys, title: this.title, chips: this.places.map(place => place.key)};
    this.gap = size(8);
  }
  /** What touching and pressing do, up, right, down, left and in the middle. `round` is for scrolling in a circle. */
  write(touched, pressed, round) {
    const [x] = this.half, set = (i, room) => this.places[i].write(touched[i], pressed[i], room, round && i === 0);
    const beside = Math.max(set(1, x * 0.6), set(3, x * 0.6));
    for (const i of [0, 2]) set(i, x * 1.5);
    set(4, 2 * (x - beside - this.gap));
  }
  /** The middle ends this far out, from 0 to 1, and the four ways begin. Past 1 it is all middle. */
  split(reach) {
    this.reach = reach;
    const [x, y] = this.half, inner = reach < 1 ? reach : 0, near = inner * Math.SQRT1_2;
    const spot = ([dx, dy], far) => xy(dx * far * x, dy * far * y);
    ways.forEach(([dx, dy], i) => {
      const [from, to] = [[dx - dy, dy - dx], [dx + dy, dy + dx]], back = `A${xy(inner * x, inner * y)} 0 0 ${dy ? 1 : 0} ${spot(from, near)}Z`;
      mark(this.zones[i], 'd', `M${spot(from, near)}L${spot(from, EDGE)}L${spot(to, EDGE)}L${spot(to, near)}${back}`);
    });
    const [rx, ry] = [reach * x, reach * y], turn = `A${xy(rx, ry)} 0 1 1 `;
    mark(this.zones[4], 'd', `M${xy(-rx, 0)}${turn}${xy(rx, 0)}${turn}${xy(-rx, 0)}Z`);
  }
  /** The key a fingertip meant that came down here, in pixels of the screen: the nearest, unless it is on a word. */
  near(x, y) {
    const far = node => {
      const box = node.checkVisibility() && node.getBoundingClientRect();
      return box?.width ? Math.hypot(Math.max(box.x - x, 0, x - box.right), Math.max(box.y - y, 0, y - box.bottom)) : Infinity;
    };
    const nearest = nodes => Math.min(...nodes.map(far)), keys = this.press.chips, best = nearest(keys);
    return best <= FINGER && nearest(this.words) > 1 ? keys.find(key => far(key) === best) : null;
  }
  /** A finger that slides one way, to show what a swipe is. */
  show(way) {
    const [dx, dy] = ways[way].map((n, i) => n * this.half[i] * 0.75);
    animate(this.ghost, [{opacity: 0}, {opacity: 0.9, offset: 0.2}, {opacity: 0.9, offset: 0.7}, {transform: `translate(${dx}px,${dy}px)`, opacity: 0}], 620);
  }
}
class Place {
  constructor(node, keys, way, index, half, size) {
    Object.assign(this, {way, index, half, size, sizes: [size(14.5), size(13.5)]});
    this.cap = s('path');
    this.key = s('g', {class: 'chip', 'data-way': index}, this.cap);
    this.arrow = s('path', {class: 'chevron'});
    node.append(this.arrow);
    keys.append(this.key);
    this.word = legend(node, [0, 0], 0, this.sizes[0], 'way');
    this.press = legend(this.key, [0, 0], 0, this.sizes[1], 'way');
  }
  /** Returns how wide it came out. The word stands over its key, but under it at the bottom: a swipe goes out past the keys. */
  write(touched, pressed, room, round) {
    const {way: [dx, dy], half: [x, y], size} = this, both = touched && pressed;
    const arrow = dx && touched ? size(12) : 0; // the room an arrow takes beside a word
    const long = touched ? Math.min(room - arrow, width(touched, this.sizes[0], 600)) : 0;
    // Where the words are large, the keys keep less room beside theirs.
    const air = Math.min(size(14), x * 0.16);
    const wide = pressed ? Math.min(room, Math.max(size(30), width(pressed, this.sizes[1], 600) + air)) : 0;
    // Three keys stand over each other, each with its word. Large words must leave them apart.
    const tall = Math.min(size(22.5), y / 4), step = Math.min(size(11.5), y * 0.13);
    const all = Math.max(wide, long + arrow), apart = both ? dy > 0 ? -step : step : 0;
    const [cx, cy] = [dx * (x - all / 2 - size(7)), dy * (y - size(34))];
    this.word(touched, room - arrow);
    this.word.move(cx - dx * arrow / 2, cy - apart);
    this.press(pressed, wide - air * 0.85);
    this.press.move(cx, cy + apart);
    mark(this.key, 'hidden', !pressed);
    mark(this.cap, 'd', pressed && box(cx, cy + apart, wide, tall, size(7)));
    const spot = round ? [-long / 2 - size(12), cy - apart] : [cx + dx * (long / 2 + size(3)), cy - apart + dy * size(12.5)];
    mark(this.arrow, 'hidden', !touched || !(dx || dy));
    mark(this.arrow, 'd', round ? spin(size(5)) : dx || dy ? chevron(this.index, size(5)) : null);
    mark(this.arrow, 'transform', `translate(${xy(...spot)})`);
    return all;
  }
}
