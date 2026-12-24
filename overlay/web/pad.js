// A trackpad, drawn once for all it does. What pressing it does stands on a cross of keys in its middle. What touching or
// swiping it does stands in plain words in the frame around them, on the side it goes to.
import {animate, countdown, legend, mark, nearest, s, width} from './dom.js';
import {arm, box, chevron, padPath, spin, ways, xy} from './art.js';

const titles = {left_trackpad: 'Left pad', right_trackpad: 'Right pad', center_trackpad: 'Touchpad'};
const FRAME = 30; // how much the frame takes on each side, and from here on sizes of the drawing
const GAP = 1.1; // half of what is left between two keys
const [WORD, KEY, SIGN, NOTE] = [14.5, 13.5, 17, 13.4]; // letters, where SIGN is a key's that has only one
const AGAIN = 'double tap';

export class Pad {
  constructor(source, {at, angle, ...shape}, size) {
    const [x, y] = shape.size.map(n => n / 2), outline = padPath(shape), cut = `cut-${source}`;
    // Half way down, a pad that narrows is this much less wide.
    Object.assign(this, {at, size, angle, half: [x, y], wide: x * (1 - (shape.taper ?? 0) * 0.6), title: titles[source]});
    // What lights up: one side of the frame, as of a picture's and as wide as its word, or the whole pad.
    const inner = [x - size(this.flat ? 76 : FRAME - 3), y - size(FRAME - 3)], corner = ([dx, dy], side, [w, h]) => xy((dx + side * Math.abs(dy)) * w, (dy + side * Math.abs(dx)) * h);
    const sides = ways.map(way => `M${corner(way, -1, [x, y])}L${corner(way, 1, [x, y])}L${corner(way, 1, inner)}L${corner(way, -1, inner)}Z`);
    this.zones = [...sides, outline].map(d => s('path', {class: 'zone', d, 'clip-path': `url(#${cut})`}));
    this.track = s('path', {class: 'swipe'});
    this.orbit = s('circle', {class: 'orbit', r: y * 0.68});
    this.thumb = s('circle', {class: 'thumb', r: size(7)});
    this.ghost = s('circle', {class: 'ghost', r: size(7)});
    this.lines = countdown(outline);
    const keys = s('g', {class: 'press', 'data-map': source, tabindex: 0, role: 'button'});
    this.node = s('g', {class: 'surface', 'data-pad': source, tabindex: 0, role: 'button', transform: `translate(${xy(...at)}) rotate(${angle})`},
      s('clipPath', {id: cut}, s('path', {d: outline})), s('path', {class: 'face', d: outline}), this.zones, keys, this.track, this.orbit);
    this.keys = this.zones.map((_, i) => {
      const cap = s('path'), node = s('g', {class: 'chip', 'data-way': i}, cap);
      keys.append(node);
      return {node, cap, word: legend(node, [0, 0], 0, size(KEY), 'way')};
    });
    this.signs = ways.map(() => s('path', {class: 'chevron'}));
    this.node.append(...this.signs);
    this.note = legend(this.node, [0, 0], 0, size(NOTE), 'name inside', 550);
    this.says = this.zones.map(() => legend(this.node, [0, 0], 0, size(WORD), 'way'));
    this.words = this.says.map(word => word.node);
    this.node.append(...this.lines, this.ghost, this.thumb);
    this.press = {node: keys, title: this.title, chips: this.keys.map(key => key.node)};
  }
  /** What a thumb does that rests there, or swipes up, right, down and left, or after a tap goes round in a circle, and
   *  what the keys do, up, right, down, left and in the middle. */
  write({touch, swipe, circle, keys}) {
    const swipes = swipe.some(Boolean), keyed = keys.some(Boolean), words = [...swipe, ''], hint = keyed || touch ? '' : swipes ? 'swipe' : 'nothing';
    // The middle is where the keys are. What a touch does goes over them.
    words[keyed ? 0 : 4] ||= touch || hint;
    if (circle) words[2] = 'Scroll';
    words.forEach((word, i) => this.frame(i, word, swipes, circle && i === 2));
    mark(this.words[4], 'data-hint', Boolean(hint));
    mark(this.press.node, 'hidden', !keyed);
    if (keys.slice(0, 4).some(Boolean)) this.cross(keys, !this.flat && (words[1] || words[3]));
    else this.single(keys[4]);
  }
  /** Both what touching and what pressing does is always up. */
  turn() {}
  /** The thumb is a dot here, and a line where it swiped. */
  follow() {}
  /** Whether a word fits beside the keys as it is. Else it is turned, to stand along its side. */
  get flat() { return this.wide > this.half[1] * 1.4; }
  /** A word on its side of the frame, with a sign for how the thumb goes, and for `round` that a tap comes first. */
  frame(i, word, swipes, round) {
    const {size, wide: x, half: [, y]} = this, [dx, dy] = ways[i] ?? [0, 0], turned = dx && !this.flat;
    const sign = word && i < 4 && (swipes || round) ? size(round ? 17 : 14.5) : 0, before = round ? width(AGAIN, size(NOTE), 550) : 0, space = round ? size(8) : 0;
    const room = (dx ? (turned ? y : x / 3) * 1.6 : x * 1.82) - sign - space, wants = width(word, size(WORD), 600), share = Math.min(1, room / (wants + before));
    const long = wants * share, note = before * share + space, all = note + sign + long;
    const middle = dx && !turned ? [dx * (x - size(9) - all / 2), 0] : [dx * (x - size(14)), dy * (y - size(14))];
    // Along the side, from the left or, turned, from the bottom on the left and from the top on the right.
    const put = (node, along) => mark(node, 'transform', turned ? `translate(${xy(middle[0], middle[1] + dx * along)}) rotate(${90 * dx})` : `translate(${xy(middle[0] + along, middle[1])})`);
    const back = i === 1 ? -1 : 1; // on the right the sign comes last
    this.says[i](word, round ? long : room);
    put(this.words[i], back * (all - long) / 2);
    if (i > 3) return;
    mark(this.signs[i], 'hidden', !sign);
    mark(this.signs[i], 'd', sign ? (round ? spin(size(4.8)) : chevron(i, size(4.8))) : null);
    const at = back * (note + size(4.8) - all / 2);
    mark(this.signs[i], 'transform', `translate(${xy(...turned ? [middle[0], dx * at] : [middle[0] + at, middle[1]])})`);
    if (i !== 2) return;
    this.words[i].classList.toggle('scrolls', round);
    this.note(round ? AGAIN : '', before * share);
    put(this.note.node, (before * share - all) / 2);
  }
  /** The keys, as one cross with a key in its middle. `narrow` leaves room for words beside it. */
  cross(pressed, narrow) {
    const {size, wide: x, half: [, y]} = this, air = size(14.5), long = i => pressed[i] ? width(pressed[i], size(KEY), 600) + air : 0;
    const tall = y - size(FRAME), thin = tall * 0.415, half = Math.max(thin, long(0) / 2, long(2) / 2, long(4) / 2);
    const reach = Math.min(half + Math.max(tall - thin, long(1), long(3)), x - size(narrow ? FRAME : 7));
    this.keys.forEach(({node, cap, word}, i) => {
      const [dx, dy] = ways[i] ?? [0, 0], [near, far, side] = dx ? [half, reach, thin] : [thin, tall, half];
      mark(cap, 'd', i > 3 ? box(0, 0, 2 * (half - GAP), 2 * (thin - GAP), size(3)) : arm([0, 0], i, near + GAP, far, side - GAP, size(8)));
      word(pressed[i], (dx ? reach - half : 2 * half) - size(9), size(pressed[i].length > 1 ? KEY : SIGN));
      word.move(dx * (near + far) / 2, dy * (near + far) / 2);
      mark(node, 'hidden', false);
      mark(node, 'data-empty', !pressed[i]);
    });
    mark(this.keys[4].node, 'data-hub', true);
    this.bounds = [reach, tall];
  }
  /** One key, where pressing does the same everywhere. */
  single(key) {
    const {size} = this;
    this.keys.forEach(({node, word}, i) => {
      mark(node, 'hidden', i < 4 || !key);
      if (i < 4) word('');
    });
    const {node, cap, word} = this.keys[4], wide = Math.max(size(44), width(key, size(KEY), 600) + size(22));
    mark(cap, 'd', box(0, 0, wide, size(32), size(9)));
    word(key, wide - size(8));
    word.move(0, 0);
    mark(node, 'data-empty', false);
    mark(node, 'data-hub', false);
    this.bounds = null;
  }
  /** The key a fingertip meant that came down here, in pixels of the screen: the nearest. In the frame it meant the pad. */
  near(x, y) {
    const at = new DOMPoint(x, y).matrixTransform(this.node.getScreenCTM().inverse());
    if (this.bounds && (Math.abs(at.x) > this.bounds[0] || Math.abs(at.y) > this.bounds[1])) return null;
    return nearest(this.press.chips.filter(node => !node.hasAttribute('data-empty')), x, y);
  }
  /** A finger that slides one way, to show what a swipe is. */
  show(way) {
    const [dx, dy] = ways[way].map((n, i) => n * this.half[i] * 0.75);
    animate(this.ghost, [{opacity: 0}, {opacity: 0.9, offset: 0.2}, {opacity: 0.9, offset: 0.7}, {transform: `translate(${dx}px,${dy}px)`, opacity: 0}], 620);
  }
}
