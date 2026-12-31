// A trackpad. What touching it does stands on its edge, in the line round it, on the side that a thumb swipes to. What pressing
// it does stands inside, on a cross like the D-pad's. All of it is turned with the pad.
import {animate, countdown, legend, mark, nearest, s, width} from './dom.js';
import {PadMap} from './pad-map.js';
import {arm, box, padPath, round, ways, xy} from './art.js';

const titles = {left_trackpad: 'Left pad', right_trackpad: 'Right pad', center_trackpad: 'Touchpad'};
// Letters, as sizes of the drawing: a key's, where SIGN is one that has only one and PAIR two words, a touch's, and a note's.
const [WORD, SIGN, PAIR, SWIPE, NOTE, WHOLE, TURN] = [15, 23, 14, 15.5, 12.8, 19, 13.2];
const RIM = 3; // how much of the pad shows round what lights up when all of it is one key
const HUB = 0.37; // how much of the way out the middle key goes
const ROUND = 14; // how far past its edge a pad still feels a finger, for the words that stand on it
/** A click that scrolls says so in words: an arrow there reads as an arrow key. */
const plain = {'Scroll ↑': 'Scroll up', 'Scroll ↓': 'Scroll down'};
const RIPPLE = 420; // how long a ripple goes on, in milliseconds, and after how long another may begin
const AGAIN = 120;
const LINGER = 700; // how long what was used stays the brighter one, in milliseconds

export class Pad {
  constructor(source, {at, angle, ...shape}, size) {
    const [w, h] = shape.size, [x, y] = [w / 2, h / 2], outline = padPath(shape), [keys, gaps] = ['keys', 'gaps'].map(name => `${name}-${source}`);
    this.inside = padPath({...shape, size: [w - 2 * RIM, h - 2 * RIM], corner: shape.corner - RIM});
    // Half way down, a pad that narrows is this much less wide, and its sides lean.
    const taper = shape.taper ?? 0, middle = x * (1 - taper / 2), lean = Math.atan(x * taper / h) * 180 / Math.PI;
    Object.assign(this, {at, size, angle, half: [x, y], wide: x * (1 - taper * 0.6), title: titles[source], source});
    /** Where the words on the edge stand, how they are turned, and the room there: up, right, down and left. */
    this.edge = [[0, -y, 0], [middle, 0, 90 + lean], [0, y, 0], [-middle, 0, -90 - lean]].map(([ex, ey, turn], i) =>
      ({place: `translate(${xy(ex, ey)}) rotate(${turn.toFixed(1)})`, room: 2 * ((i % 2 ? y : x * (1 - taper)) - shape.corner)}));
    this.cuts = this.edge.map(({place}) => s('rect', {transform: place, fill: '#000'}));
    /** The line round the pad, which leaves a gap for each word, and the side of it that a swipe goes to. */
    this.face = s('path', {class: 'face', d: outline});
    this.lit = s('path', {class: 'lit', d: outline});
    this.long = this.face.getTotalLength();
    const line = Array.from({length: 401}, (_, i) => i / 400 * this.long).map(at => [at, this.face.getPointAtLength(at)]);
    this.stops = [[0, -y], [middle, 0], [0, y], [-middle, 0]].map(([ex, ey]) => {
      const away = ([, point]) => Math.hypot(point.x - ex, point.y - ey);
      return line.reduce((best, one) => away(one) < away(best) ? one : best)[0];
    });
    this.orbit = s('circle', {class: 'orbit', r: y * 0.76});
    this.thumb = s('circle', {class: 'thumb', r: size(19)});
    /** What a thumb pulls behind it as it swipes, and what goes out from it when that counts. */
    this.trail = s('line', {class: 'trail', 'stroke-width': size(5)});
    this.ring = s('circle', {class: 'ripple', r: size(19), opacity: 0});
    /** A swipe that shows itself. */
    this.ghost = s('circle', {class: 'ghost', r: size(19)});
    this.path = s('path', {class: 'trail', pathLength: 1, 'stroke-dasharray': '1 1', 'stroke-width': size(5)});
    // It runs from the middle of the top, behind the word there, and back to it.
    this.lines = countdown(padPath(shape, true));
    for (const line of this.lines) mark(line, 'mask', `url(#${gaps})`);
    const press = s('g', {class: 'press', 'data-map': source, tabindex: 0, role: 'button'}), says = s('g', {class: 'says'}), turn = s('g', {class: 'round'}, this.orbit);
    this.node = s('g', {class: 'surface', 'data-pad': source, tabindex: 0, role: 'button', transform: `translate(${xy(...at)}) rotate(${angle})`},
      s('clipPath', {id: keys}, s('path', {d: outline})),
      // A line that counts down leaves out the words as well.
      s('mask', {id: gaps, maskUnits: 'userSpaceOnUse', x: -w, y: -h, width: 2 * w, height: 2 * h}, s('rect', {x: -w, y: -h, width: 2 * w, height: 2 * h, fill: '#fff'}), this.cuts),
      ways.map(([dx, dy], i) => s('clipPath', {id: `side-${source}-${i}`}, s('path', {d: `M0 0L${xy(w * (dx + dy), h * (dy - dx))}L${xy(w * (dx - dy), h * (dy + dx))}Z`}))),
      s('path', {class: 'round-it', d: outline, 'stroke-width': size(ROUND)}), s('path', {class: 'ground', d: outline}),
      this.face, this.lit, press, says, turn, ...this.lines, this.path, this.trail, this.ghost, this.thumb, this.ring);
    this.keys = [...ways, null].map((_, i) => {
      // What is seen of a key, and all that presses it: together those are the whole pad.
      const cap = s('path', {class: 'key'}), all = s('path', {class: 'all', 'clip-path': `url(#${keys})`}), node = s('g', {class: 'chip', 'data-way': i}, cap, all);
      press.append(node);
      return {node, cap, all, click: legend(node, [0, 0], 0, size(WORD), 'way')};
    });
    this.touches = this.edge.map(({place, room}, i) => {
      const touch = legend(says, [0, 0], room, size(SWIPE), 'way felt', 650);
      mark(touch.node, 'data-way', i);
      mark(touch.node, 'transform', place);
      return touch;
    });
    this.round = [['scrolls', -10, WHOLE, 700], ['turns', 13, TURN, 550]].map(([name, dy, tall, weight]) => legend(turn, [0, size(dy)], y * 1.2, size(tall), name, weight));
    if (source !== 'center_trackpad') {
      this.map = new PadMap(this.node, this.half, shape.corner, size(12));
      const hover = event => {
        if (event.pointerType === 'touch' || event.buttons || this.node.closest('[data-live]') && !this.node.hasAttribute('data-beyond')) return;
        const p = new DOMPoint(event.clientX,event.clientY).matrixTransform(this.node.getScreenCTM().inverse());
        this.map.hover([p.x/x,p.y/y]);
      };
      this.node.onpointerenter = this.node.onpointermove = hover;
      this.node.onpointerleave = this.node.onpointercancel = () => this.map.hover(null);
      this.node.onpointerup = hover;
    }
    this.press = {node: press, title: this.title, chips: this.keys.map(key => key.node)};
  }
  /** What a thumb does that rests there, or swipes up, right, down and left, or after a tap goes round in a circle, and
   *  what the keys do, up, right, down, left and in the middle. */
  write({touch, swipe, circle, keys}) {
    const swipes = swipe.some(Boolean), clicks = keys.some(Boolean), four = keys.slice(0, 4).some(Boolean);
    this.feels = Boolean(touch || swipes || circle);
    mark(this.node, 'data-clicks', clicks);
    mark(this.node, 'data-swipes', swipes);
    mark(this.node, 'data-feels-touch', this.feels);
    keys = keys.map(word => plain[word] ?? word);
    this.keys.forEach(({node}, i) => {
      mark(node, 'data-empty', !keys[i]);
      mark(node, 'data-blank', !keys[i] || keys[i] === 'nothing');
    });
    if (circle) {
      const [on, back] = circle.map(does => (does?.cap ?? '').split(' ').at(-1));
      ['Scroll', `turn ${on} · back ${back}`].forEach((text, i) => this.round[i](text));
    }
    this.say(ways.map((_, i) => swipe[i] || (i === 0 ? touch : i === 2 && circle ? 'double tap: Scroll' : '')), circle);
    if (four || !clicks && this.feels) this.divide(keys);
    else this.whole(keys[4] || 'nothing');
    mark(this.press.node, 'data-none', !clicks && this.feels);
  }
  /** What touching does, one word to a side. */
  say(words, circle) {
    const {size} = this;
    const gaps = words.map((word, i) => {
      const note = circle && i === 2, {node} = this.touches[i], {room} = this.edge[i];
      this.touches[i](word, room, size(note ? NOTE : SWIPE));
      const wide = word ? Math.min(room, width(word, Number(node.getAttribute('font-size')), 650)) + size(11) : 0, tall = size(20);
      for (const [name, value] of Object.entries({x: -wide / 2, y: -tall / 2, width: wide, height: tall})) mark(this.cuts[i], name, value);
      return [this.stops[i] - wide / 2, wide];
    }).filter(([, wide]) => wide).sort(([a], [b]) => a - b);
    const ends = [0, ...gaps.map(([from, wide]) => from + wide)];
    const dashes = [...gaps.flatMap(([from, wide], i) => [from - ends[i], wide]), this.long - ends.at(-1), 0].map(round).join(' ');
    for (const line of [this.face, this.lit]) mark(line, 'stroke-dasharray', gaps.length ? dashes : null);
  }
  /** A cross: four keys and the middle one. Each is pressed on all of the pad that lies its way. On a pad that is wider than
   *  high the cross is too: how far out a press counts as one of the four goes by the pad's own width and height. */
  divide(keys) {
    const {size, half: [x, y], wide} = this, corner = ([dx, dy], side, far) => xy((dx + side * Math.abs(dy)) * x * far, (dy + side * Math.abs(dx)) * y * far);
    const lines = keys.map((word, i) => i % 2 || i > 3 ? [word] : word.split(' ')), long = Math.max(...[0, 2, 4].flatMap(i => lines[i].filter(word => word.length > 1).map(word => width(word, size(i > 3 ? WORD - 1 : PAIR), 600))));
    const half = Math.min(y * 0.36, Math.max(size(22), long / 2 + size(4.5))), far = y - size(17), out = (half + far) / 2, stretch = Math.max(1, wide / y), hub = stretch > 1 ? x * HUB : half;
    // The words at the two sides are as large as each other.
    const wides = keys.map(word => width(word, 1, 600)), beside = i => (far * stretch - hub - size(7.5)) * wides[i] / Math.max(wides[1], wides[3]);
    this.keys.forEach((key, i) => {
      const [dx, dy] = ways[i] ?? [0, 0], way = [dx, dy];
      mark(key.cap, 'd', i > 3 ? box(0, 0, 2 * half, 2 * half, 0) : arm([0, 0], i, half, dx ? far * stretch : far, half, size(9)));
      mark(key.all, 'd', i > 3 ? box(0, 0, 2 * x * HUB, 2 * y * HUB, size(9)) : `M${corner(way, -1, HUB)}L${corner(way, 1, HUB)}L${corner(way, 1, 1)}L${corner(way, -1, 1)}Z`);
      this.put(key, lines[i], [dx * (hub + far * stretch) / 2, dy * out], i > 3 || !dx ? 2 * half - size(8) : beside(i), size(i > 3 ? WORD - 1 : WORD), Math.min(size(SIGN), 0.6 * (far - half)));
      mark(key.node, 'hidden', false);
      mark(key.node, 'data-hub', i > 3);
      mark(key.node, 'data-whole', false);
    });
  }
  /** One key as large as the pad, where pressing does the same everywhere, or does nothing. */
  whole(word) {
    this.keys.forEach((key, i) => {
      mark(key.node, 'hidden', i < 4);
      this.put(key, i < 4 ? [''] : [word], [0, 0], this.wide * 1.7, this.size(word === 'nothing' ? NOTE : WHOLE));
    });
    const {cap, all, node} = this.keys[4];
    for (const path of [cap, all]) mark(path, 'd', this.inside);
    mark(node, 'data-hub', false);
    mark(node, 'data-whole', true);
  }
  /** What pressing a key does, in its middle, on one line or two. */
  put({click}, lines, [x, y], room, tall, sign = tall) {
    const {size} = this;
    click.move(x, y);
    if (lines.length < 2) return void click(lines[0], room, lines[0].length === 1 ? sign : tall);
    const text = lines.join(' '), most = Math.max(...lines.map(line => width(line, 1, 600))), fitted = Math.min(size(PAIR), room / most);
    click(text, Infinity, fitted);
    // The space between them is there to be read, and takes no room.
    click.node.replaceChildren(...lines.flatMap((line, i) => [i > 0 && s('tspan', {'font-size': 0, text: ' '}),
      s('tspan', {x, y: y + (i - (lines.length - 1) / 2) * fitted * 1.02, text: line})]).filter(Boolean));
  }
  /** Where the thumb is, and what it is about to do: `way` is the key it presses, `swiped` the way that a swipe went. */
  follow({x = 0, y = 0, origin = [0, 0], touching, click, circling, swiped}, way) {
    const [w, h] = this.half, r = Number(this.thumb.getAttribute('r')), swipes = touching && !click;
    const place = at => at.map((n, i) => Math.min(1, Math.max(-1, n)) * this.half[i]).map((n, i) => Math.min([w, h][i] - r - 3, Math.max(r + 3 - [w, h][i], n)));
    // One that lifts leaves the thumb and its line where they were, to fade there. What a pad does can change with a swipe.
    if (touching && !this.touched) this.pulls = this.node.hasAttribute('data-swipes');
    const pulls = Boolean(swipes && this.pulls && !circling);
    if (touching) {
      this.spot = place([x, y]);
      // A ripple goes along with the thumb that made it.
      for (const one of [this.thumb, this.ring]) ['cx', 'cy'].forEach((name, i) => mark(one, name, this.spot[i]));
    }
    if (pulls) {
      // It ends at the thumb's edge.
      const from = place(origin), long = Math.hypot(this.spot[0] - from[0], this.spot[1] - from[1]), part = long > r ? 1 - r / long : 0;
      const to = from.map((n, i) => n + (this.spot[i] - n) * part);
      Object.entries({x1: from[0], y1: from[1], x2: to[0], y2: to[1]}).forEach(([name, value]) => mark(this.trail, name, value));
    }
    mark(this.node, 'data-pulling', pulls);
    if (swipes && ways[swiped] && this.went !== swiped) this.ripple();
    Object.assign(this, {touched: touching, went: swipes ? swiped : null});
    this.keys.forEach(({node}, i) => mark(node, 'data-on', Boolean(touching && click && way === i)));
    this.touches.forEach(({node}, i) => mark(node, 'data-on', Boolean(swipes && swiped === i)));
    mark(this.lit, 'data-swiped', swipes && ways[swiped] ? swiped : null);
    mark(this.lit, 'clip-path', swipes && ways[swiped] ? `url(#side-${this.source}-${swiped})` : null);
  }
  /** A ripple from where the thumb is, as a swipe counts or the pad ticks. Ticks can come faster than one can be seen. */
  ripple() {
    const now = performance.now();
    if (!this.spot || now - this.rippled < AGAIN) return;
    this.rippled = now;
    ['cx', 'cy'].forEach((name, i) => mark(this.ring, name, this.spot[i]));
    animate(this.ring, [{transform: 'scale(.9)', opacity: 0.9}, {transform: 'scale(1.9)', opacity: 0}], RIPPLE);
  }
  /** Which of the two is in use. A thumb decides that, and for a moment what it did last. With none there it is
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
    const r = Number(this.thumb.getAttribute('r')), to = ways[way].map((n, i) => n * (this.half[i] - r - 3)), end = `translate(${to[0]}px,${to[1]}px)`, there = 0.55;
    mark(this.path, 'd', `M0 0L${xy(...ways[way].map((n, i) => n * (Math.abs(to[i]) - r)))}`);
    const ms = 800, steady = 'linear';
    // The thumb that tapped is gone at once, so there is one circle.
    animate(this.thumb, [{opacity: 0}, {opacity: 0}], ms);
    animate(this.ghost, [{opacity: 0}, {opacity: 0.9, offset: 0.1}, {transform: end, opacity: 0.9, offset: there}, {transform: end, opacity: 0}], ms, steady);
    animate(this.path, [{strokeDashoffset: 1, opacity: 0.5}, {strokeDashoffset: 0, opacity: 0.5, offset: there}, {strokeDashoffset: 0, opacity: 0}], ms, steady);
    ['cx', 'cy'].forEach((name, i) => mark(this.ring, name, to[i]));
    animate(this.ring, [{opacity: 0}, {opacity: 0, transform: 'scale(.9)', offset: there}, {opacity: 0.9, transform: 'scale(.9)', offset: there}, {transform: 'scale(1.9)', opacity: 0}], ms, steady);
  }
}
