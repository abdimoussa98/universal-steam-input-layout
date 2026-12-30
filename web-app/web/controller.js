// The controller, drawn. Every word on it comes from the running layout, except a control's own name.
import {arrive, countdown, h, legend, mark, nearest, put, s, width} from './dom.js';
import {box, circle, compass, controllers, quarter, round, wayNames, ways, xy} from './art.js';
import {Pad} from './pad.js';

/** What on the drawing a node belongs to: a button, a stick, a pad, or the keys on a pad. `id` is its name in `parts`, and
 *  `surface` the stick or pad that a thumb there is on. */
export function ownerOf(node) {
  const own = node.closest?.('[data-control],[data-stick],[data-pad],[data-map]');
  if (!own) return null;
  const {control, stick, pad, map} = own.dataset;
  const source = stick ?? pad ?? map, surface = source ?? (control.endsWith('stick/click') ? control.split('/')[0] : undefined);
  return {node: own, control, stick, pad: pad ?? map, source, surface, id: control ?? stick ?? pad ?? `${map}/press`};
}

/** What is printed by the Edge's Create button: the button itself, and three short lines that fan out over it. */
const rays = (x, y, u) => [-0.72, 0, 0.72].map(turn => [5.2, 9.4].map(far => xy(x + far * u * Math.sin(turn), y - far * u * Math.cos(turn)))).map(([from, to]) => `M${from}L${to}`).join('');
const HOLD = 13.6; // the letters of a second line
/** What is printed on the Edge's face keys, drawn, so that all four are as large and as heavy in any font. */
const shapes = {
  triangle: (x, y, u) => `M${xy(x, y - 4.9 * u)}L${xy(x + 5.1 * u, y + 3.9 * u)}H${round(x - 5.1 * u)}Z`,
  circle: (x, y, u) => circle(x, y, 4.7 * u),
  cross: (x, y, u) => [-1, 1].map(way => `M${xy(x - 4 * u * way, y - 4 * u)}L${xy(x + 4 * u * way, y + 4 * u)}`).join(''),
  square: (x, y, u) => box(x, y, 8.3 * u, 8.3 * u, 0.6 * u),
};

export class Controller {
  /** `form` is how much is drawn, the `whole` of it or only its `controls`, and `words` how many times larger than usual its
   *  words are, as far as there is room for that. */
  constructor(name, {form, words}) {
    Object.assign(this, {name, form, words, art: controllers[name]});
    const [x, y, w, hh] = this.art[form === 'whole' ? 'view' : 'controls'];
    this.node = s('svg', {viewBox: `${x} ${y} ${w} ${hh}`, class: `controller ${name}`, role: 'group',
      'aria-label': `${this.art.title}, as the layout has it now`});
    this.parts = new Map();
    this.flights = s('g', {class: 'flights', 'aria-hidden': true});
    this.shell();
    for (const part of this.art.buttons) this.button(part);
    for (const [source, stick] of Object.entries(this.art.sticks)) this.stick(source, stick);
    for (const [source, pad] of Object.entries(this.art.pads)) this.pad(source, pad);
    this.node.append(this.flights);
    this.body = h('div', {class: 'body'}, this.node);
  }
  /** A size chosen for the Steam Controller 2, on this controller. */
  size(n, part = 'buttons') { return n * this.art.unit * Math.min(this.words, this.art.most[part]); }
  /** The control that a fingertip meant which came down here beside it. */
  near(x, y) {
    return nearest([...this.node.querySelectorAll('.control > .face, .stick > .well, .surface > .face')], x, y)?.parentNode;
  }
  shell() {
    const {shell, deck, glass = [], dots} = this.art;
    const shade = (id, ...stops) => s('linearGradient', {id, x1: 0, y1: 0, x2: 0, y2: 1},
      stops.map(([at, name]) => s('stop', {offset: at, class: name})));
    this.front = s('g');
    this.node.append(s('defs', {}, shade('shell-shade', [0, 'shell-top'], [1, 'shell-low']), shade('key-shade', [0, 'key-top'], [1, 'key-low'])),
      s('path', {class: 'shell', d: shell}), s('path', {class: 'panel', d: deck}), ...glass.map(([name, d]) => s('path', {class: name, d})),
      ...dots.map(({at, r, pill}) => s('path', {class: 'plain', d: pill ? box(...pill, Math.min(pill[2], pill[3]) / 2) : circle(...at, r)})), this.front);
  }
  /** A thing a hand can press: its shape, a countdown round that, and what it says it does. */
  control(id, kind, path, parent) {
    const node = s('g', {class: `control ${kind}`, 'data-control': id, tabindex: 0, role: 'button'});
    const lines = countdown(path);
    node.append(s('path', {class: 'face', d: path}), ...lines);
    parent.append(node);
    return {node, lines, timer: lines[1], kind};
  }
  button({id, kind, path, outer, key, name, sign, behind}) {
    const part = this.control(id, behind ? `${kind} behind` : kind, path, this.front);
    // A round key and an arm of a D-pad have room for one large word, which needs no more.
    const plate = kind === 'plate', big = plate ? this.size(16) : (kind === 'arm' ? 21 : 23) * this.art.unit;
    const {at: [x, y], w, tag} = this.room(part, key, name, sign);
    if (outer) mark(part.node.firstChild, 'stroke-dasharray', `${outer} 999`);
    part.at = [x, y];
    part.tap = legend(part.node, [x, y], w, big, 'tap', plate ? 600 : 650);
    if (plate) part.hold = legend(part.node, [x, y + this.size(9.6)], w, this.size(HOLD), 'hold', 500);
    // What holding it does goes under what a tap does. Where it is too long for that it has the width of the key, under the
    // tag, or on a small key leaves out "hold", which its place and its colour say as well.
    part.say = (tap, hold) => {
      const over = width(hold, this.size(HOLD), 500) > w, long = over && key.wide, up = hold ? this.size(-9.2) : 0;
      part.tap(tap);
      part.tap.move(x, y + up);
      part.hold?.(over && key.brief ? hold.replace(/^hold /, '') : hold, long ? key.wide : w);
      part.hold?.move(long ? key.at[0] : x, y + this.size(9.6));
      if (key.wide) mark(tag, 'transform', long && `translate(0 ${round(this.size(-6.5))})`);
    };
    part.title = name?.text ?? `D-pad ${wayNames[compass.indexOf(id.split('_').pop())]}`;
    this.parts.set(id, part);
  }
  /** Put up the tag with a control's own name, and return where that leaves its words and how much room they have. */
  room(part, {at: [x, y], w}, name, sign) {
    if (!name) return {at: [x, y], w};
    const {inline, out, r, at} = name, inside = !out, size = this.tagSize(name.text, sign);
    const [air, gap] = [this.size(9), this.size(4.5)];
    let middle = at;
    if (out) middle = out.map((n, i) => [x, y][i] + n * (r + gap + size[0] * 0.58));
    if (inline) middle = [x - inline * (w / 2 - air - size[0] / 2), y];
    const tag = this.tag(part.node, name.text, middle, size, {inside, sign});
    if (!inline) return {at: [x, y], w, tag};
    const [from, to] = [middle[0] + inline * (size[0] / 2 + gap), x + inline * (w / 2 - this.size(7))];
    return {at: [(from + to) / 2, y], w: Math.abs(to - from), tag};
  }
  tagSize(text, sign) {
    const tall = this.size(17), letters = this.size(11.6);
    return [sign ? this.size(shapes[sign] ? 18.5 : 22) : Math.max(tall, width(text, letters, 650) + this.size(9.5)), tall];
  }
  /** What is printed on the real control, in an outline of its own so that it isn't taken for what the control does. */
  tag(parent, text, [x, y], [w, tall], {inside = true, sign} = {}) {
    const what = sign ? this.sign(sign, x, y) : s('text', {x, y, class: inside ? 'name inside' : 'name', 'font-size': this.size(11.6)}, text);
    const node = s('g', {class: 'tag'}, s('rect', {x: x - w / 2, y: y - tall / 2, width: w, height: tall, rx: this.size(5)}), what);
    parent.append(node);
    return node;
  }
  sign(kind, x, y) {
    if (shapes[kind]) return s('path', {class: 'glyph', d: shapes[kind](x, y, this.size(1))});
    const [w, t] = [this.size(5.4), this.size(3.8)];
    if (kind === 'create') return s('path', {class: 'glyph', d: rays(x, y + this.size(3.2), this.size(1)) + box(x, y + this.size(3.4), this.size(8.6), this.size(4.6), this.size(2.2))});
    const lines = kind === 'menu' ? `M${x - w} ${y - t}h${2 * w}M${x - w} ${y}h${2 * w}M${x - w} ${y + t}h${2 * w}`
      : `M${x - w} ${y - t - 0.6}h${1.3 * w}v${1.4 * t}h${-1.3 * w}ZM${x + w} ${y - 0.6}v${1.4 * t}h${-1.3 * w}`;
    return s('path', {class: 'glyph', d: lines});
  }
  /** A stick in its well, and a cap to click. Its ring has a quarter for each way that is a key, or is all one. */
  stick(source, {at: [x, y], ring, cap, name}) {
    const lean = s('g', {class: 'stick', 'data-stick': source, tabindex: 0, role: 'button', transform: `translate(${x} ${y})`});
    const [start, edge] = [s('circle', {class: 'threshold'}), s('circle', {class: 'threshold'})];
    const gap = (ring + cap) / 2, wide = ring * 0.75;
    const quarters = ways.map((_, i) => s('path', {class: 'quarter', d: quarter(i, cap + 3, ring - 3, this.size(3.2))}));
    const band = s('circle', {class: 'band', r: gap, 'stroke-width': ring - cap - 6});
    const modifier = source === 'joystick' ? s('circle', {class: 'modifier-zone'}) : null;
    const top = s('g', {class: 'cap'}), thumb = s('circle', {class: 'thumb', r: this.size(5.5)});
    // The words come last: the thumb goes out under the one it presses.
    lean.append(s('circle', {class: 'well', r: ring}), ...quarters, band, start, edge, top, thumb);
    if (modifier) lean.insertBefore(modifier, top);
    const labels = ways.map(([dx, dy]) => legend(lean, [dx * gap, dy * gap], dx ? (ring - cap) * 0.92 : wide, Math.min(this.size(17), (ring - cap) * 0.73), 'way', 650));
    const label = this.bow(lean, `bow-${source}`, gap, Math.min(this.size(14.5), (ring - cap) * 0.585));
    const click = this.control(`${source}/click`, 'click', circle(0, 0, cap), top);
    const felt = this.inCap(top, click, name, cap);
    this.front.append(lean);
    Object.assign(click, {at: [x, y], title: name});
    this.parts.set(`${source}/click`, click);
    this.parts.set(source, {node: lean, at: [x, y], labels, quarters, label, felt, gap, start, edge, modifier, top, thumb, ring, cap, stick: true, half: [ring, ring], angle: 0,
      title: source === 'joystick' ? 'Left stick' : 'Right stick'});
  }
  /** The words on a stick's cap, which is `r` large, under its name: what clicking it does, and under that in two lines how
   *  touching it does something, and what. Returns how to change the two. */
  inCap(top, click, name, r) {
    const [wide, tall] = this.tagSize(name), [u, k, turn] = [this.size(1), r / 38, this.size(5)];
    // As far up as the round edge lets the name go.
    const up = -Math.sqrt((r - 3.2 * k - turn) ** 2 - (wide / 2 - turn) ** 2) - turn, under = up + tall;
    this.tag(click.node, name, [0, up + tall / 2], [wide, tall]);
    const tap = legend(click.node, [0, 0], 0, u, 'tap', 650), [first, second] = [600, 650].map(weight => legend(top, [0, 0], 0, u, 'felt', weight));
    const said = {tap: '', how: '', what: ''};
    const write = change => {
      Object.assign(said, change);
      const lines = [[tap, said.tap, said.what ? Math.min(17 * u, 18.5 * k) : 18 * u]];
      if (said.what) lines.push([first, said.how, Math.min(11.8 * u, 13.2 * k)], [second, said.what, Math.min(15.5 * u, 15 * k)]);
      else [first, second].forEach(word => word(''));
      // They stand as far apart as there is room for. The cap is narrower the further a line is from its middle.
      const high = lines.map(([,, size]) => 0.72 * size), all = high.reduce((a, b) => a + b), [last] = lines.at(-1).slice(2);
      const low = said.what ? Math.sqrt((r - 0.32 * last) ** 2 - (width(said.what, last, 650) / 2) ** 2) : r * 0.88;
      const gap = Math.min(4.6 * u, (low - under - all) / (lines.length + 1));
      let y = (under + low - all - gap * (lines.length - 1)) / 2;
      lines.forEach(([word, text, size], i) => {
        const far = Math.max(Math.abs(y), Math.abs(y + high[i]));
        // Small letters come out wider than they are measured.
        word(text, 2 * Math.sqrt((r - (word === first ? 0.46 : 0.3) * size) ** 2 - far ** 2), size);
        word.move(0, y + high[i] / 2);
        y += high[i] + gap;
      });
    };
    click.tap = tap;
    click.say = text => write({tap: text});
    return (how, what, on, tone) => {
      if (how !== said.how || what !== said.what) write({how, what});
      mark(second.node, 'data-tone', tone);
      mark(click.node, 'data-aims', on ? tone : null);
    };
  }
  /** A word along the top of a ring, as on a dial. Returns how to change it. */
  bow(parent, id, middle, size) {
    const r = middle - size * 0.36, run = s('textPath', {href: `#${id}`, startOffset: '50%'}), node = s('text', {class: 'legend way bow', 'font-size': size, 'font-weight': 600}, run);
    parent.append(s('path', {id, class: 'guide', d: `M${-r} 0A${r} ${r} 0 0 1 ${r} 0`}), node);
    return word => {
      if (run.textContent === word) return;
      put(run, word);
      arrive(node);
    };
  }
  pad(source, shape) {
    const pad = new Pad(source, shape, n => this.size(n, 'pads'));
    this.front.append(pad.node);
    this.parts.set(source, pad);
    this.parts.set(`${source}/press`, pad.press);
  }
}
