// Another drawing of a trackpad, to try out: `Pad` is the one it would take the place of. It has two faces, one for pressing
// the pad and one for touching it, and each has the whole pad to itself. The one that is up is the one the pointer is for,
// or the one a thumb is using, as when a gesture plays or a real controller is held.
import {box, chevron, padPath, ways, xy} from './art.js';
import {mark, s, width} from './dom.js';
import {Pad} from './pad.js';

const [WORD, SIGN, SAYS, THUMB] = [16, 22, 19, 17]; // letters: a key's, where SIGN is one that has only one, and a thumb's
const RIM = 3; // how much of the pad shows round its keys, as round a stick's
const HUB = 0.37; // how much of the way out the middle key goes
const LINGER = 700; // how long a face that was used stays up, in milliseconds

export class FacePad extends Pad {
  constructor(source, shape, size) {
    super(source, shape, size);
    const [w, h] = shape.size, inside = padPath({...shape, size: [w - 2 * RIM, h - 2 * RIM], corner: shape.corner - RIM});
    this.inside = inside;
    this.node.classList.add('faces');
    this.node.children[1].after(s('path', {class: 'pane', d: inside}));
    this.node.firstChild.after(s('clipPath', {id: `keys-${source}`}, s('path', {d: inside})));
    // A word fades in when it changes. The face it is on is what comes and goes.
    const says = s('g', {class: 'says'});
    this.signs[0].before(says);
    says.append(...this.signs, this.note.node, ...this.words);
    for (const {cap} of this.keys) mark(cap, 'clip-path', `url(#keys-${source})`);
  }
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
  /** Where a swipe goes, with an arrow at the edge, or in the middle what a thumb does. */
  thumbs(swipe, touch, circle) {
    const {size, wide: x, half: [, y]} = this, swipes = swipe.some(Boolean), rest = touch || (swipes ? '' : 'nothing');
    this.frame(2, circle ? 'Scroll' : '', false, circle, 20);
    ways.forEach(([dx, dy], i) => {
      if (circle && i === 2) return;
      const long = Math.min(x * 0.56, width(swipe[i], size(THUMB), 600)), edge = [x - size(13), y - size(13)];
      this.says[i](swipe[i], x * 0.56, size(THUMB));
      mark(this.words[i], 'transform', `translate(${xy(dx * (edge[0] - size(11) - long / 2), dy * (edge[1] - size(18)))})`);
      mark(this.signs[i], 'hidden', !swipe[i]);
      mark(this.signs[i], 'd', chevron(i, size(5.5)));
      mark(this.signs[i], 'transform', `translate(${xy(dx * edge[0], dy * edge[1])})`);
    });
    this.says[4](rest, x * 1.7, size(touch ? SAYS : WORD));
    mark(this.words[4], 'data-hint', !touch);
  }
  /** Which face is up. `mode` is what the pointer does, and `open` whether a second touch would count now. */
  turn({touching, click}, mode, open) {
    const now = performance.now();
    if (touching) this.used = {face: click ? 'click' : 'touch', mode};
    if ((touching || open) && this.used) this.used.until = now + LINGER;
    const used = this.used?.mode === mode && now < this.used.until;
    mark(this.node, 'data-face', used ? this.used.face : mode);
  }
}
