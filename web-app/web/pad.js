// A trackpad. What pressing it does and what touching it does stand together in one place, and the brighter of the two is the
// one in use: what a thumb is doing, or what is easiest to reach while nothing is on it.
import {animate, countdown, legend, mark, nearest, s, width} from './dom.js';
import {box, padPath, ways, xy} from './art.js';

const titles = {left_trackpad: 'Left pad', right_trackpad: 'Right pad', center_trackpad: 'Touchpad'};
// Letters, as sizes of the drawing: a key's, where SIGN is one that has only one, a swipe's, and a note's.
const [WORD, SIGN, SWIPE, NOTE, WHOLE, TURN] = [16, 20, 15.5, 12.8, 19, 13.2];
const RIM = 3; // how much of the pad shows round its keys, as round a stick's
const HUB = 0.37; // how much of the way out the middle key goes
const LINGER = 700; // how long what was used stays the brighter one, in milliseconds
const high = 0.72; // how much of a letter's size a capital is high

export class Pad {
  constructor(source, {at, angle, ...shape}, size) {
    const [w, h] = shape.size, [x, y] = [w / 2, h / 2], outline = padPath(shape), keys = `keys-${source}`;
    this.inside = padPath({...shape, size: [w - 2 * RIM, h - 2 * RIM], corner: shape.corner - RIM});
    // Half way down, a pad that narrows is this much less wide.
    Object.assign(this, {at, size, angle, half: [x, y], wide: x * (1 - (shape.taper ?? 0) * 0.6), title: titles[source]});
    this.orbit = s('circle', {class: 'orbit', r: y * 0.76});
    this.thumb = s('circle', {class: 'thumb', r: size(19)});
    this.ghost = s('circle', {class: 'ghost', r: size(7)});
    this.lines = countdown(outline);
    const press = s('g', {class: 'press', 'data-map': source, tabindex: 0, role: 'button'}), says = s('g', {class: 'says'}), round = s('g', {class: 'round'}, this.orbit);
    this.node = s('g', {class: 'surface', 'data-pad': source, tabindex: 0, role: 'button', transform: `translate(${xy(...at)}) rotate(${angle})`},
      s('clipPath', {id: keys}, s('path', {d: this.inside})), s('path', {class: 'face', d: outline}), press, says, round, ...this.lines, this.ghost, this.thumb);
    this.keys = [...ways, null].map((_, i) => {
      const cap = s('path', {'clip-path': `url(#${keys})`}), node = s('g', {class: 'chip', 'data-way': i}, cap);
      press.append(node);
      const touch = legend(says, [0, 0], 0, size(SWIPE), 'way felt');
      mark(touch.node, 'data-way', i);
      return {node, cap, touch, click: legend(node, [0, 0], 0, size(WORD), 'way')};
    });
    this.round = [['scrolls', -10, WHOLE, 700], ['turns', 13, TURN, 550]].map(([name, dy, tall, weight]) => legend(round, [0, size(dy)], y * 1.2, size(tall), name, weight));
    this.press = {node: press, title: this.title, chips: this.keys.map(key => key.node)};
  }
  /** What a thumb does that rests there, or swipes up, right, down and left, or after a tap goes round in a circle, and
   *  what the keys do, up, right, down, left and in the middle. */
  write({touch, swipe, circle, keys}) {
    const swipes = swipe.some(Boolean), clicks = keys.some(Boolean);
    this.feels = Boolean(touch || swipes || circle);
    mark(this.node, 'data-clicks', clicks);
    this.keys.forEach(({node}, i) => mark(node, 'data-empty', !keys[i]));
    const lines = keys.map((click, i) => ({click, touch: swipe[i] ?? '', large: click.length > 1 ? WORD : SIGN, small: SWIPE}));
    if (circle) {
      Object.assign(lines[2], {touch: 'double tap: Scroll', small: NOTE});
      const [on, back] = circle.map(does => (does?.cap ?? '').split(' ').at(-1));
      ['Scroll', `turn ${on} · back ${back}`].forEach((text, i) => this.round[i](text));
    }
    Object.assign(lines[4], touch || !swipes ? {touch} : {touch: 'swipe', small: NOTE});
    if (swipes || keys.slice(0, 4).some(Boolean)) this.divide(lines);
    else this.whole(this.feels || clicks ? {...lines[4], large: WHOLE, small: WHOLE} : {click: 'nothing', touch: '', large: NOTE});
  }
  /** Four keys from the middle one to the edge, parted like the ring of a stick. */
  divide(lines) {
    const {size, half: [x, y], wide} = this, {click, touch, large, small} = lines[4];
    const hub = Math.min(0.46, Math.max(HUB, (Math.max(width(click, size(large), 650), width(touch, size(small), 650)) / 2 + size(9)) / wide));
    const corner = ([dx, dy], side, far) => xy((dx + side * Math.abs(dy)) * x * far, (dy + side * Math.abs(dx)) * y * far);
    this.keys.forEach((key, i) => {
      const [dx, dy] = ways[i] ?? [0, 0], way = [dx, dy], out = (1 + hub) / 2;
      mark(key.cap, 'd', i > 3 ? box(0, 0, 2 * x * hub, 2 * y * hub, size(9)) : `M${corner(way, -1, hub)}L${corner(way, 1, hub)}L${corner(way, 1, 1)}L${corner(way, -1, 1)}Z`);
      // Over and under the middle one a key is wider the further out a line stands on it.
      const room = i > 3 ? 2 * wide * hub - size(12) : dx ? wide * (1 - hub) - size(15) : (at, tall) => 2 * (Math.abs(at) - tall / 2) * wide / y - size(18);
      this.put(key, lines[i], [dx * (wide * out - size(1)), dy * (y * out - size(1))], room);
      mark(key.node, 'hidden', false);
      mark(key.node, 'data-hub', i > 3);
    });
  }
  /** One key as large as the pad, where pressing does the same everywhere, or does nothing. */
  whole(line) {
    this.keys.forEach((key, i) => {
      mark(key.node, 'hidden', i < 4);
      this.put(key, i < 4 ? {click: '', touch: ''} : line, [0, 0], this.wide * 1.7);
    });
    mark(this.keys[4].cap, 'd', this.inside);
    mark(this.keys[4].node, 'data-hub', false);
  }
  /** What pressing does over what touching does, in the middle of a key, or the one of them that there is. */
  put(key, {click, touch, large = WORD, small = SWIPE}, [x, y], room) {
    mark(key.node, 'data-blank', !touch && (!click || click === 'nothing'));
    const [one, two] = [large, small].map(this.size), gap = this.size(5.8), half = (high * (one + two) + gap) / 2, both = click && touch;
    for (const [word, text, tall, at] of [[key.click, click, one, both ? y - half + high * one / 2 : y], [key.touch, touch, two, both ? y + half - high * two / 2 : y]]) {
      word(text, typeof room === 'number' ? room : room(at, tall), tall);
      word.move(x, at);
    }
  }
  /** Where the thumb is, and what it is about to do: `way` is the key it presses, `swiped` the way that a swipe went. */
  follow({x = 0, y = 0, touching, click, swiped}, way) {
    const [w, h] = this.half, r = Number(this.thumb.getAttribute('r')) + 3, swipes = touching && !click;
    const within = (n, most) => Math.min(most, Math.max(-most, n));
    mark(this.thumb, 'cx', within(x * w, w - r));
    mark(this.thumb, 'cy', within(y * h, h - r));
    this.keys.forEach(({node, touch}, i) => {
      const pressed = Boolean(touching && click && way === i);
      mark(node, 'data-on', pressed);
      mark(touch.node, 'data-under', pressed);
      mark(node, 'data-swiped', Boolean(swipes && swiped === i));
      mark(touch.node, 'data-on', Boolean(swipes && swiped === i));
    });
  }
  /** Which of the two is the brighter one. A thumb decides that, and for a moment what it did last. With none there it is
   *  what a thumb reaches first, the touch, where that does anything. `mode` is what the pointer does, and `open` whether a
   *  second touch would count now. */
  lead({touching, click}, mode, open) {
    const now = performance.now();
    if (touching) this.used = {by: click ? 'click' : 'touch', mode};
    if ((touching || open) && this.used) this.used.until = now + LINGER;
    const used = this.used?.mode === mode && now < this.used.until;
    mark(this.node, 'data-lead', used ? this.used.by : mode === 'touch' || this.feels ? 'touch' : 'click');
  }
  /** The key that a fingertip meant which came down here, in pixels of the screen: the nearest. */
  near(x, y) { return nearest(this.press.chips.filter(node => !node.hasAttribute('data-empty')), x, y); }
  /** A finger that slides one way, to show what a swipe is. */
  show(way) {
    const [dx, dy] = ways[way].map((n, i) => n * this.half[i] * 0.75);
    animate(this.ghost, [{opacity: 0}, {opacity: 0.9, offset: 0.2}, {opacity: 0.9, offset: 0.7}, {transform: `translate(${dx}px,${dy}px)`, opacity: 0}], 620);
  }
}
