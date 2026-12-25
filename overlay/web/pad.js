// A trackpad. It has two faces, one for pressing the pad and one for touching it, and each has the whole pad to itself. The
// one that is up is the one the pointer is for, or the one a thumb is using, as when a gesture plays or a real controller
// is held.
import {animate, countdown, legend, mark, nearest, s, width} from './dom.js';
import {box, padPath, ways, xy} from './art.js';

const titles = {left_trackpad: 'Left pad', right_trackpad: 'Right pad', center_trackpad: 'Touchpad'};
// Letters, as sizes of the drawing: a key's, where SIGN is one that has only one, what a thumb does, and a note's.
const [WORD, SIGN, SAYS, THUMB, NOTE] = [16, 22, 19, 17, 13];
const RIM = 3; // how much of the pad shows round its keys, as round a stick's
const HUB = 0.37; // how much of the way out the middle key goes
const LINGER = 700; // how long a face that was used stays up, in milliseconds

export class Pad {
  constructor(source, {at, angle, ...shape}, size) {
    const [w, h] = shape.size, [x, y] = [w / 2, h / 2], outline = padPath(shape), keys = `keys-${source}`;
    this.inside = padPath({...shape, size: [w - 2 * RIM, h - 2 * RIM], corner: shape.corner - RIM});
    // Half way down, a pad that narrows is this much less wide.
    Object.assign(this, {at, size, angle, half: [x, y], wide: x * (1 - (shape.taper ?? 0) * 0.6), title: titles[source]});
    this.orbit = s('circle', {class: 'orbit', r: y * 0.68});
    this.thumb = s('circle', {class: 'thumb', r: size(7)});
    this.ghost = s('circle', {class: 'ghost', r: size(7)});
    this.disc = s('circle', {class: 'disc'});
    this.lines = countdown(outline);
    const press = s('g', {class: 'press', 'data-map': source, tabindex: 0, role: 'button'}), says = s('g', {class: 'says'}, this.disc);
    this.node = s('g', {class: 'surface', 'data-pad': source, tabindex: 0, role: 'button', transform: `translate(${xy(...at)}) rotate(${angle})`},
      s('clipPath', {id: keys}, s('path', {d: this.inside})), s('path', {class: 'face', d: outline}), s('path', {class: 'pane', d: this.inside}),
      press, says, this.orbit, ...this.lines, this.ghost, this.thumb);
    this.keys = [...ways, null].map((_, i) => {
      const cap = s('path', {'clip-path': `url(#${keys})`}), node = s('g', {class: 'chip', 'data-way': i}, cap);
      press.append(node);
      return {node, cap, word: legend(node, [0, 0], 0, size(WORD), 'way')};
    });
    this.note = legend(says, [0, 0], 0, size(NOTE), 'name inside', 550);
    this.says = this.keys.map(() => legend(says, [0, 0], 0, size(THUMB), 'way'));
    this.words = this.says.map(word => word.node);
    this.press = {node: press, title: this.title, chips: this.keys.map(key => key.node)};
  }
  /** What a thumb does that rests there, or swipes up, right, down and left, or after a tap goes round in a circle, and
   *  what the keys do, up, right, down, left and in the middle. */
  write({touch, swipe, circle, keys}) {
    if (keys.slice(0, 4).some(Boolean)) this.divide(keys);
    else this.whole(keys[4]);
    this.thumbs(swipe, touch, circle);
  }
  /** Four keys from the middle one to the edge, parted like the ring of a stick. */
  divide(keys) {
    const {size, half: [x, y], wide} = this, hub = Math.min(0.46, Math.max(HUB, (width(keys[4], size(WORD), 650) / 2 + size(9)) / wide));
    const corner = ([dx, dy], side, far) => xy((dx + side * Math.abs(dy)) * x * far, (dy + side * Math.abs(dx)) * y * far);
    this.keys.forEach(({node, cap, word}, i) => {
      const [dx, dy] = ways[i] ?? [0, 0], way = [dx, dy], out = (1 + hub) / 2;
      mark(cap, 'd', i > 3 ? box(0, 0, 2 * x * hub, 2 * y * hub, size(9)) : `M${corner(way, -1, hub)}L${corner(way, 1, hub)}L${corner(way, 1, 1)}L${corner(way, -1, 1)}Z`);
      word(keys[i], i > 3 ? 2 * wide * hub - size(12) : dx ? wide * (1 - hub) - size(15) : wide, size(keys[i].length > 1 ? WORD : SIGN));
      word.move(dx * (wide * out - size(1)), dy * (y * out - size(1)));
      mark(node, 'hidden', false);
      mark(node, 'data-empty', !keys[i]);
      mark(node, 'data-hub', i > 3);
    });
  }
  /** One key as large as the pad, where pressing does the same everywhere, or does nothing. */
  whole(key) {
    this.keys.forEach(({node, word}, i) => {
      mark(node, 'hidden', i < 4);
      if (i < 4) word('');
    });
    const {node, cap, word} = this.keys[4];
    mark(cap, 'd', this.inside);
    word(key || 'nothing', this.wide * 1.7, this.size(key ? SAYS : WORD));
    word.move(0, 0);
    mark(node, 'data-empty', !key);
    mark(node, 'data-hub', false);
  }
  /** A disc in the middle where the thumb rests, which says what that does, and round it where a swipe goes. */
  thumbs(swipe, touch, circle) {
    const {size, wide: x, half: [, y]} = this, swipes = swipe.some(Boolean), up = circle ? size(12) : 0;
    const rest = touch || (swipes ? 'swipe' : 'nothing'), r = touch ? Math.min(size(41), y - up - size(6)) : size(28), side = x - r - size(17);
    mark(this.disc, 'r', r);
    mark(this.disc, 'cy', -up);
    this.up = up;
    ways.forEach(([dx, dy], i) => {
      const long = Math.min(side, width(swipe[i], size(THUMB), 600));
      this.says[i](swipe[i], dx ? side : x * 1.2, size(THUMB));
      this.says[i].move(dx * (x - size(11) - long / 2), dy * (y - size(24)));
    });
    this.note(circle ? 'double tap' : '', x * 1.6);
    this.note.move(0, y - size(41));
    this.low = circle && y - size(20.5);
    if (circle) {
      this.says[2]('Scroll', x * 1.6, size(THUMB));
      this.says[2].move(0, this.low);
    }
    this.words[2].classList.toggle('scrolls', Boolean(circle));
    this.says[4](rest, 2 * r - size(8), size(touch ? SAYS : NOTE));
    this.says[4].move(0, -up);
    mark(this.words[4], 'data-hint', !touch);
  }
  /** The disc is the thumb: it goes where that goes, as far as the pad has room, and lights up under what a swipe sent.
   *  Round a circle, and while the touch that begins one is awaited, it stays in the middle and says so. */
  follow({x = 0, y = 0, touching, circling, swiped}, open) {
    const {half: [w, h], wide} = this, r = Number(this.disc.getAttribute('r')), [far, tall] = [wide - r - 5, h - r - 5];
    const within = (n, most) => Math.min(most, Math.max(-most, n)), moves = touching && !circling, round = circling || open;
    const to = moves ? [within(x * w, far), within(y * h, tall) + this.up] : round && [0, this.up];
    mark(this.disc, 'transform', to && `translate(${xy(...to)})`);
    if (this.low) this.says[2].move(0, round ? 0 : this.low);
    mark(this.disc, 'data-on', Boolean(moves && (swiped ?? null) !== null));
  }
  /** Which face is up. `mode` is what the pointer does, and `open` whether a second touch would count now. */
  turn({touching, click}, mode, open) {
    const now = performance.now();
    if (touching) this.used = {face: click ? 'click' : 'touch', mode};
    if ((touching || open) && this.used) this.used.until = now + LINGER;
    const used = this.used?.mode === mode && now < this.used.until;
    mark(this.node, 'data-face', used ? this.used.face : mode);
  }
  /** The key that a fingertip meant which came down here, in pixels of the screen: the nearest. */
  near(x, y) { return nearest(this.press.chips.filter(node => !node.hasAttribute('data-empty')), x, y); }
  /** A finger that slides one way, to show what a swipe is. */
  show(way) {
    const [dx, dy] = ways[way].map((n, i) => n * this.half[i] * 0.75);
    animate(this.ghost, [{opacity: 0}, {opacity: 0.9, offset: 0.2}, {opacity: 0.9, offset: 0.7}, {transform: `translate(${dx}px,${dy}px)`, opacity: 0}], 620);
  }
}
