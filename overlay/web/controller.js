// The controller, drawn. Every word on it comes from the running layout, except a control's own name.
import {animate, fit, h, mark, put, s, width} from './dom.js';
import {box, circle, controllers, padPath, whole} from './art.js';

const ways = [[0, -1], [1, 0], [0, 1], [-1, 0]];
const wayNames = ['up', 'right', 'down', 'left'];
/** One line of text that fits itself to the room it has. Returns how to change it. */
function legend(parent, [x, y], room, size, name, weight = 600) {
  const node = s('text', {x, y, class: `legend ${name}`, 'font-weight': weight, 'font-size': size});
  parent.append(node);
  let had;
  return Object.assign((text, space = room) => {
    const same = node.textContent === text;
    if (same && had === space) return false;
    had = space;
    put(node, text);
    // A comma as tall as a letter is a speck.
    fit(node, text, /^[.,;'`]$/.test(text) ? Math.min(size * 1.25, Math.max(size, room)) : size, weight, space);
    if (text && !same) animate(node, [{opacity: 0.1}, {opacity: 1}], 160);
    return true;
  }, {node, move: (nx, ny) => { mark(node, 'x', nx); mark(node, 'y', ny); }});
}
const chevron = (way, size) => {
  const [dx, dy] = ways[way], [a, b] = [size, size / 2];
  return `M${-dy * a - dx * b} ${-dx * a - dy * b}L${dx * b} ${dy * b}L${dy * a - dx * b} ${dx * a - dy * b}`;
};
export const say = does => does ? does.text : 'nothing';
const same = does => does.every(d => d && d.id === does[0]?.id);

export class Controller {
  constructor(name) {
    this.name = name;
    this.art = controllers[name];
    const [x, y, w, hh] = this.art.view;
    this.node = s('svg', {viewBox: `${x} ${y} ${w} ${hh}`, class: `controller ${name}`, role: 'group',
      'aria-label': `${this.art.title}, as the layout has it now`});
    this.parts = new Map();
    this.flights = s('g', {class: 'flights', 'aria-hidden': true});
    this.shell();
    for (const part of this.art.buttons) this.button(part);
    for (const [source, stick] of Object.entries(this.art.sticks)) this.stick(source, stick);
    for (const [source, pad] of Object.entries(this.art.pads)) this.pad(source, pad, this.art.maps[source]);
    this.node.append(this.flights);
    this.body = h('div', {class: 'body'}, this.node);
    if (this.art.screen) this.glass();
  }
  /** Room in the drawn screen for the page's own cards, over the drawing. */
  glass() {
    const [x, y, w, hh] = this.art.view, [sx, sy, sw, sh] = this.art.screen;
    this.screen = h('div', {class: 'glass'});
    const share = {left: (sx - sw / 2 - x) / w, top: (sy - sh / 2 - y) / hh, width: sw / w, height: sh / hh};
    for (const [name, part] of Object.entries(share)) this.screen.style[name] = `${(part * 100).toFixed(3)}%`;
    this.body.append(this.screen);
  }
  /** A size chosen for the Steam Controller 2, on this controller. */
  size(n) { return n * this.art.unit; }
  shell() {
    const {axis, shell, deck, screen, dots} = this.art;
    const shade = (id, ...stops) => s('linearGradient', {id, x1: 0, y1: 0, x2: 0, y2: 1},
      stops.map(([at, name]) => s('stop', {offset: at, class: name})));
    this.node.append(s('defs', {}, shade('shell-shade', [0, 'shell-top'], [1, 'shell-low']), shade('key-shade', [0, 'key-top'], [1, 'key-low'])));
    this.behind = s('g');
    this.lines = s('g');
    this.node.append(this.behind, s('path', {class: 'shell', d: whole(shell, axis)}));
    if (deck) this.node.append(s('path', {class: 'panel', d: whole(deck, axis)}));
    if (screen) this.node.append(s('path', {class: 'screen', d: box(...screen, 14)}));
    for (const {at, r, pill} of dots) {
      this.node.append(s('path', {class: 'plain', d: pill ? box(...pill, Math.min(pill[2], pill[3]) / 2) : circle(...at, r)}));
    }
    this.front = s('g');
    this.node.append(this.lines, this.front);
  }
  /** A thing a hand can press: its shape, a countdown round its edge, and what it says it does. */
  control(id, kind, path, parent, extra = {}) {
    const node = s('g', {class: `control ${kind}`, 'data-control': id, tabindex: 0, role: 'button', ...extra});
    const timer = s('path', {class: 'timer', d: path, pathLength: 1});
    node.append(s('path', {class: 'face', d: path}), timer);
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
    part.title = name?.text ?? `D-pad ${wayNames[['north', 'east', 'south', 'west'].indexOf(id.split('_').pop())]}`;
    this.parts.set(id, part);
  }
  glyph({kind, at: [x, y]}) {
    const [w, t] = [this.size(7), this.size(5)];
    const lines = kind === 'menu' ? `M${x - w} ${y - t}h${2 * w}M${x - w} ${y}h${2 * w}M${x - w} ${y + t}h${2 * w}`
      : `M${x - w} ${y - t - 1}h${1.3 * w}v${1.4 * t}h${-1.3 * w}ZM${x + w} ${y - 1}v${1.4 * t}h${-1.3 * w}`;
    return s('path', {class: 'glyph', d: lines});
  }
  stick(source, {at: [x, y], ring, cap, name}) {
    const lean = s('g', {class: 'stick', 'data-stick': source, tabindex: 0, role: 'button', transform: `translate(${x} ${y})`});
    const [start, edge] = [s('circle', {class: 'threshold'}), s('circle', {class: 'threshold'})];
    lean.append(s('circle', {class: 'well', r: ring}), start, edge);
    const gap = (ring + cap) / 2;
    const labels = ways.map(([dx, dy]) => legend(lean, [dx * gap, dy * gap], (ring - cap) * 0.92, Math.min(this.size(17), (ring - cap) * 0.78), 'way', 650));
    const arrows = ways.map(([dx, dy], i) => s('path', {class: 'chevron', d: chevron(i, this.size(4.5)), transform: `translate(${dx * gap} ${dy * gap})`}));
    const label = legend(lean, [0, gap], ring * 0.92, Math.min(this.size(13.2), (ring - cap) * 0.58), 'way', 600);
    const top = s('g', {class: 'cap'});
    top.append(s('circle', {class: 'cap-face', r: cap}));
    const thumb = s('circle', {class: 'thumb', r: this.size(5)});
    lean.append(...arrows, top);
    const low = this.size(4.5), key = w => box(0, low, w, cap * 0.84, 8);
    const click = this.control(`${source}/click`, 'click', key(cap * 1.3), top);
    const tap = legend(click.node, [0, low], cap * 1.74, this.size(17), 'tap', 650);
    click.tap = text => {
      // A long word gets a wider key, up to the edge of the stick.
      const wide = key(Math.min(cap * 1.9, Math.max(cap * 1.3, width(text, this.size(17), 650) + 12)));
      if (tap(text)) click.node.querySelectorAll('.face,.timer').forEach(path => path.setAttribute('d', wide));
    };
    top.append(s('text', {y: -cap * 0.66, class: 'name', 'font-size': this.size(12.5)}, name));
    lean.append(thumb);
    this.front.append(lean);
    Object.assign(click, {at: [x, y], title: name});
    this.parts.set(`${source}/click`, click);
    this.parts.set(source, {node: lean, at: [x, y], labels, arrows, label, start, edge, top, thumb, ring, cap, stick: true, half: [ring, ring], angle: 0,
      title: source === 'joystick' ? 'Left stick' : 'Right stick'});
  }
  pad(source, pad, map) {
    const title = {left_trackpad: 'Left pad', right_trackpad: 'Right pad', center_trackpad: 'Touchpad'}[source];
    const surface = (at, {size: [w, hh], ...shape}, angle, name) => {
      const node = s('g', {class: `surface ${name}`, tabindex: 0, role: 'button', transform: `translate(${at.join(' ')}) rotate(${angle})`});
      node.append(s('path', {class: 'face', d: padPath({size: [w, hh], ...shape})}));
      return {node, at, half: [w / 2, hh / 2], angle, title, thumb: s('circle', {class: 'thumb', r: this.size(7)})};
    };
    const touch = surface(pad.at, pad, pad.angle, 'touch'), press = surface(map.at, map, 0, 'press');
    mark(touch.node, 'data-pad', source);
    mark(press.node, 'data-map', source);
    this.links(pad, map);
    this.touch(touch, pad);
    this.press(press, map, title);
    press.map = true;
    this.front.append(touch.node, press.node);
    this.parts.set(source, touch);
    this.parts.set(`${source}/press`, press);
  }
  /** Two lines from the pad down to the drawing of its press, as in an exploded view. */
  links({at: [px, py], size: [pw, ph], angle, taper = 0}, {at: [mx, my], size: [mw, mh]}) {
    const turn = angle * Math.PI / 180, beside = Math.abs(mx - px) > (pw + mw) / 2;
    const corner = (dx, dy) => [px + dx * Math.cos(turn) - dy * Math.sin(turn), py + dx * Math.sin(turn) + dy * Math.cos(turn)];
    const inward = Math.sign(mx - px) || 1, low = pw / 2 * (1 - taper);
    const pairs = beside
      ? [[corner(inward * (pw / 2), -ph / 2 + 20), [mx - inward * mw / 2, my - mh / 2 + 16]], [corner(inward * (pw / 2), ph / 2 - 20), [mx - inward * mw / 2, my + mh / 2 - 16]]]
      : [[corner(-low + 22, ph / 2), [mx - mw / 2 + 16, my - mh / 2]], [corner(low - 22, ph / 2), [mx + mw / 2 - 16, my - mh / 2]]];
    for (const [a, b] of pairs) this.lines.append(s('path', {class: 'link', d: `M${a.map(Math.round).join(' ')}L${b.map(Math.round).join(' ')}`}));
  }
  touch(part, {size: [w, hh]}) {
    const [x, y] = part.half, wide = w > hh * 1.3, u = n => this.size(n);
    part.arrows = ways.map(([dx, dy], i) => s('path', {class: 'chevron', d: chevron(i, u(5)), transform: `translate(${dx * (x - u(10))} ${dy * (y - u(10))})`}));
    part.circle = s('g', {class: 'circle'}, [-1, 1].map(side => {
      // An arc down each side with an arrowhead at its foot: scrolling goes round either way.
      const r = y * 0.8, turn = 1.02, foot = [side * r * Math.cos(turn), r * Math.sin(turn)];
      const along = [-side * Math.sin(turn), Math.cos(turn)], back = (aside, n) => foot.map((v, i) => v - along[i] * u(n) + [along[1], -along[0]][i] * u(aside));
      const top = [side * r * Math.cos(turn), -r * Math.sin(turn)], points = [back(-4, 6), foot, back(4, 6)].map(p => p.map(Math.round).join(' '));
      return [s('path', {class: 'arc', d: `M${top.map(Math.round).join(' ')}A${r} ${r} 0 0 ${side > 0 ? 1 : 0} ${foot.map(Math.round).join(' ')}`}), s('path', {d: `M${points.join('L')}`})];
    }));
    part.node.append(part.circle, ...part.arrows);
    part.labels = ways.map(([dx, dy]) => legend(part.node, [dx * (x - u(wide ? 46 : 36)), dy * (y - u(27))], u(wide ? 64 : 46), u(14.5), 'way'));
    part.label = legend(part.node, [0, 0], x, u(16), 'way');
    part.scroll = legend(part.node, [0, u(-y * 0.62 / this.art.unit)], x, u(13.2), 'way', 500);
    const hint = legend(part.node, [0, u(1)], x, u(12.7), 'hint', 500);
    part.hint = value => {
      // It stands between two labels, and gives way when they need the room.
      const beside = Math.max(...[1, 3].map(way => part.labels[way].node.textContent).map(text => text && width(text, u(14.5), 600) / 2 + u(39)));
      hint(width(value, u(12.7), 500) > 2 * (beside ? x - beside : x) ? '' : value);
    };
    part.node.append(part.thumb);
  }
  press(part, {size: [w, hh], corner, taper}, title) {
    // Its text grows with it: sizes are chosen for the Steam Controller 2's.
    const grown = Math.max(1, Math.min(w / 164, hh / 144) / this.art.unit);
    const [x, y] = part.half, u = n => this.size(n) * grown, id = `cut-${title.replace(' ', '-')}`;
    part.node.prepend(s('clipPath', {id}, s('path', {d: padPath({size: [w, hh], corner, taper})})));
    part.zones = ways.map(([dx, dy]) => s('path', {class: 'zone', 'clip-path': `url(#${id})`,
      d: `M0 0L${(dx - dy) * x * 1.2} ${(dy - dx) * y * 1.2}L${(dx + dy) * x * 1.2} ${(dy + dx) * y * 1.2}Z`}));
    part.disc = s('ellipse', {class: 'disc'});
    part.node.append(...part.zones, part.disc, s('text', {class: 'title', y: -y - u(9), 'font-size': u(12.2)}, `${title} pressed`));
    part.chips = ways.map(([dx, dy], way) => {
      const node = s('g', {class: 'chip', 'data-way': way}), face = s('path');
      node.append(face);
      const text = legend(node, [0, 0], w * 0.42 - u(8), u(13.5), 'way');
      return {node, width: 0, set(value) {
        const cw = this.width = value ? Math.min(w * 0.42, Math.max(u(28), width(value, u(13.5), 600) + u(12))) : 0;
        const at = [dx * (x - cw / 2 - u(4)), dy * (y - u(14.5))];
        text(value);
        text.move(...at);
        if (value) mark(face, 'd', box(...at, cw, u(21), 6));
      }};
    });
    part.middle = legend(part.node, [0, 0], w, u(15), 'way');
    part.none = legend(part.node, [0, 0], w, u(12.7), 'hint', 500);
    part.label = value => part.middle(value, w - 2 * Math.max(part.chips[1].width, part.chips[3].width) - u(11));
    part.node.append(...part.chips.map(chip => chip.node));
    part.node.append(part.thumb);
  }
}
