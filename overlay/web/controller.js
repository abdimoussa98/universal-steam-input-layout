// The controller, drawn. Every word on it comes from the running layout, except a control's own name.
import {h, legend, mark, s} from './dom.js';
import {box, chevron, circle, compass, controllers, quarter, wayNames, ways} from './art.js';
import {Pad} from './pad.js';

/** What on the drawing a node belongs to: a button, a stick, a pad, or the keys on a pad. `id` is its name in `parts`. */
export function ownerOf(node) {
  const own = node.closest?.('[data-control],[data-stick],[data-pad],[data-map]');
  if (!own) return null;
  const {control, stick, pad, map} = own.dataset;
  return {node: own, control, stick, pad, map, source: stick ?? pad ?? map, id: control ?? stick ?? pad ?? `${map}/press`};
}

export class Controller {
  /** `form` is how much is drawn: the `whole` of it, only its `controls`, or those with larger words for a phone held `sideways`. */
  constructor(name, form) {
    this.name = name;
    this.form = form;
    this.art = controllers[name];
    const [x, y, w, hh] = form === 'whole' ? this.art.view : this.art.controls;
    this.node = s('svg', {viewBox: `${x} ${y} ${w} ${hh}`, class: `controller ${name}`, role: 'group',
      'aria-label': `${this.art.title}, as the layout has it now`});
    this.parts = new Map();
    this.flights = s('g', {class: 'flights', 'aria-hidden': true});
    this.shell();
    for (const part of this.art.buttons) this.button(part);
    for (const [source, stick] of Object.entries(this.art.sticks)) this.stick(source, stick);
    for (const [source, pad] of Object.entries(this.art.pads)) this.pad(source, pad);
    this.node.append(this.flights);
    // Where it comes to rest when it is wider than the screen: each side, and the middle if there is a pad in it.
    this.stops = ['left', Object.values(this.art.pads).some(pad => pad.at[0] === this.art.axis) && 'middle', 'right'];
    this.body = h('div', {class: 'body'}, this.node, this.stops.map(stop => stop && h('i', {class: `stop ${stop}`})));
  }
  /** A size chosen for the Steam Controller 2, on this controller. */
  size(n, part = 'buttons') { return n * (this.form === 'sideways' ? this.art.sideways[part] : this.art.unit); }
  shell() {
    const {shell, deck, dots} = this.art;
    const shade = (id, ...stops) => s('linearGradient', {id, x1: 0, y1: 0, x2: 0, y2: 1},
      stops.map(([at, name]) => s('stop', {offset: at, class: name})));
    this.behind = s('g');
    this.front = s('g');
    this.node.append(s('defs', {}, shade('shell-shade', [0, 'shell-top'], [1, 'shell-low']), shade('key-shade', [0, 'key-top'], [1, 'key-low']),
      shade('well-shade', [0, 'well-top'], [1, 'well-low']), shade('cap-shade', [0, 'cap-top'], [1, 'cap-low']), shade('hollow-shade', [0, 'hollow-top'], [1, 'hollow-low']),
      s('radialGradient', {id: 'cap-dark'}, s('stop', {offset: 0.6, class: 'dark-in'}), s('stop', {offset: 1, class: 'dark-out'}))),
      this.behind, s('path', {class: 'shell', d: shell}), s('path', {class: 'panel', d: deck}),
      ...dots.map(({at, r, pill}) => s('path', {class: 'plain', d: pill ? box(...pill, Math.min(pill[2], pill[3]) / 2) : circle(...at, r)})), this.front);
  }
  /** A thing a hand can press: its shape, a countdown round its edge, and what it says it does. */
  control(id, kind, path, parent, extra = {}) {
    const node = s('g', {class: `control ${kind}`, 'data-control': id, tabindex: 0, role: 'button', ...extra});
    const timer = s('path', {class: 'timer', d: path, pathLength: 1});
    // Held, the shape itself wears the timer's colour. The rim is what sets the timer off from it then.
    node.append(s('path', {class: 'face', d: path}), s('path', {class: 'rim', d: path}), timer);
    parent.append(node);
    return {node, timer, kind};
  }
  button({id, kind, path, key, name, glyph, behind, under}) {
    const part = this.control(id, behind ? `${kind} behind` : kind, path, under ? this.behind : this.front);
    const {at: [x, y], w} = key, big = kind === 'plate' ? 16 : kind === 'arm' ? 21 : 23;
    part.at = [x, y];
    part.tap = legend(part.node, [x, y], w, this.size(big), 'tap', kind === 'plate' ? 600 : 650);
    const symbol = glyph && this.glyph(glyph);
    part.lower = second => {
      const up = second ? this.size(-8) : 0;
      part.tap.move(x, y + up);
      if (symbol) mark(symbol, 'transform', `translate(0 ${up})`);
    };
    if (kind === 'plate') part.hold = legend(part.node, [key.middle ?? x, y + this.size(10)], key.middle ? key.wide : w - this.size(5), this.size(13.6), 'hold', 500);
    if (symbol) part.node.append(symbol);
    if (name && !name.hidden) {
      part.node.append(s('text', {x: name.at[0], y: name.at[1], class: name.inside ? 'name inside' : 'name', 'font-size': this.size(name.inside ? 12.4 : 12.8)}, name.text));
    }
    part.title = name?.text ?? `D-pad ${wayNames[compass.indexOf(id.split('_').pop())]}`;
    this.parts.set(id, part);
  }
  glyph({kind, at: [x, y]}) {
    const [w, t] = [this.size(7), this.size(5)];
    const lines = kind === 'menu' ? `M${x - w} ${y - t}h${2 * w}M${x - w} ${y}h${2 * w}M${x - w} ${y + t}h${2 * w}`
      : `M${x - w} ${y - t - 1}h${1.3 * w}v${1.4 * t}h${-1.3 * w}ZM${x + w} ${y - 1}v${1.4 * t}h${-1.3 * w}`;
    return s('path', {class: 'glyph', d: lines});
  }
  /** A stick in its well: a quarter of the ring for each way it leans, and a cap whose hollow is the click. */
  stick(source, {at: [x, y], ring, cap, name}) {
    const lean = s('g', {class: 'stick', 'data-stick': source, tabindex: 0, role: 'button', transform: `translate(${x} ${y})`});
    const [start, edge] = [s('circle', {class: 'threshold'}), s('circle', {class: 'threshold'})];
    const quarters = ways.map((_, i) => s('path', {class: 'quarter', d: quarter(i, cap + 2, ring - 3)}));
    const top = s('g', {class: 'cap'}), hollow = cap * 0.9, thumb = s('circle', {class: 'thumb', r: this.size(5.5)});
    top.append(s('circle', {class: 'cap-shadow', cy: cap * 0.12, r: cap * 1.22}), s('circle', {class: 'cap-face', r: cap}), s('circle', {class: 'grip', r: (cap + hollow) / 2}));
    // The words come last: the thumb goes out under the one it presses.
    lean.append(s('circle', {class: 'well', r: ring}), ...quarters, start, edge, top, thumb);
    const gap = (ring + cap) / 2, wide = ring * 0.92;
    const labels = ways.map(([dx, dy]) => legend(lean, [dx * gap, dy * gap], dx ? (ring - cap) * 0.92 : wide, Math.min(this.size(17), (ring - cap) * 0.78), 'way', 650));
    const arrows = ways.map(([dx, dy], i) => s('path', {class: 'chevron', d: chevron(i, this.size(4.5)), transform: `translate(${dx * gap} ${dy * gap})`}));
    const label = legend(lean, [0, gap], wide, Math.min(this.size(13.2), (ring - cap) * 0.58), 'way', 600);
    lean.append(...arrows);
    const click = this.control(`${source}/click`, 'click', circle(0, 0, hollow), top);
    click.tap = legend(click.node, [0, cap * 0.12], cap * 1.66, this.size(17), 'tap', 650);
    click.node.append(s('text', {y: -cap * 0.54, class: 'name', 'font-size': this.size(12.5)}, name));
    this.front.append(lean);
    Object.assign(click, {at: [x, y], title: name});
    this.parts.set(`${source}/click`, click);
    this.parts.set(source, {node: lean, at: [x, y], labels, quarters, arrows, label, start, edge, top, thumb, ring, cap, stick: true, half: [ring, ring], angle: 0,
      title: source === 'joystick' ? 'Left stick' : 'Right stick'});
  }
  pad(source, shape) {
    const pad = new Pad(source, shape, n => this.size(n, 'pads'));
    this.front.append(pad.node);
    this.parts.set(source, pad);
    this.parts.set(`${source}/press`, pad.press);
  }
}
