// What the game gets: a keyboard and a mouse that light up, the way the mouse is moved, and an Xbox pad where a layout plays one.
import {fit, mark, s} from './dom.js';
import {box} from './art.js';

const letters = text => [...text].map(c => [c, c]);
const keyRows = [
  [['ESCAPE', 'Esc'], ...Array.from({length: 12}, (_, i) => [`F${i + 1}`, `F${i + 1}`]), ['NUM_LOCK', 'Num', 1.2], ['INSERT', 'Ins', 1.1], ['DELETE', 'Del', 1.2]],
  [['BACK_TICK', '`'], ...letters('1234567890'), ['DASH', '−'], ['EQUALS', '='], ['BACKSPACE', 'Bksp', 2], ['HOME', 'Home', 1.5]],
  [['TAB', 'Tab', 1.5], ...letters('QWERTYUIOP'), ['LEFT_BRACKET', '['], ['RIGHT_BRACKET', ']'], ['BACKSLASH', '\\', 1.5], ['PAGE_UP', 'PgUp', 1.5]],
  [['CAPSLOCK', 'Caps', 1.75], ...letters('ASDFGHJKL'), ['SEMICOLON', ';'], ['SINGLE_QUOTE', "'"], ['RETURN', 'Enter', 2.25], ['PAGE_DOWN', 'PgDn', 1.5]],
  [['LEFT_SHIFT', 'Shift', 2.25], ...letters('ZXCVBNM'), ['COMMA', ','], ['PERIOD', '.'], ['FORWARD_SLASH', '/'], ['RIGHT_SHIFT', 'Shift', 1.75], ['UP_ARROW', '↑'], ['END', 'End', 1.5]],
  [['LEFT_CONTROL', 'Ctrl', 1.25], ['LEFT_WINDOWS', 'Win', 1.25], ['LEFT_ALT', 'Alt', 1.25], ['SPACE', 'Space', 6.25], ['RIGHT_ALT', 'Alt', 1.5], ['RIGHT_CONTROL', 'Ctrl', 1.5], ['LEFT_ARROW', '←'], ['DOWN_ARROW', '↓'], ['RIGHT_ARROW', '→', 1.5]],
];
const U = 26;
/** The Xbox pad a game sees while the layout plays one. */
class XboxPad {
  constructor(node) {
    this.node = node;
    const part = (id, path, at, text) => [id, s('g', {}, s('path', {d: path}), at && s('text', {x: at[0], y: at[1], 'font-size': 8.5}, text))];
    const round = (id, x, y, text) => part(id, box(x, y, 14, 14, 7), [x, y], text);
    this.parts = new Map([
      part('trigger 1', box(27, 10, 26, 12, 5), [27, 10], 'LT'), part('trigger 2', box(81, 10, 26, 12, 5), [81, 10], 'RT'),
      part('xinput_button SHOULDER_LEFT', box(27, 25, 30, 11, 5), [27, 25], 'LB'), part('xinput_button SHOULDER_RIGHT', box(81, 25, 30, 11, 5), [81, 25], 'RB'),
      round('xinput_button Y', 82, 43, 'Y'), round('xinput_button X', 69, 55, 'X'), round('xinput_button B', 95, 55, 'B'), round('xinput_button A', 82, 67, 'A'),
      part('xinput_button SELECT', box(47, 48, 10, 6, 3)), part('xinput_button START', box(60, 48, 10, 6, 3)),
      part('xinput_button DPAD_UP', box(38, 74, 9, 10, 2)), part('xinput_button DPAD_DOWN', box(38, 94, 9, 10, 2)),
      part('xinput_button DPAD_LEFT', box(28, 84, 10, 9, 2)), part('xinput_button DPAD_RIGHT', box(48, 84, 10, 9, 2)),
      part('xinput_button JOYSTICK_LEFT', box(25, 55, 22, 22, 11)), part('xinput_button JOYSTICK_RIGHT', box(71, 86, 22, 22, 11)),
    ]);
    this.sticks = [[25, 55], [71, 86]].map(at => ({at, dot: s('circle', {class: 'tip', r: 5, cx: at[0], cy: at[1]})}));
    node.append(s('svg', {viewBox: '0 0 108 112', class: 'xbox', role: 'img', 'aria-label': 'The Xbox pad a game sees'}, ...[...this.parts.values()], this.sticks.map(stick => stick.dot)));
  }
  update(down, axes) {
    for (const [id, node] of this.parts) {
      const pull = axes[id.replace('trigger ', 'trigger:')]?.[0] ?? 0;
      mark(node, 'data-down', down.has(id) || pull > 0.02);
    }
    this.sticks.forEach(({at, dot}, i) => {
      const [x, y] = axes[`stick:${i}`] ?? [0, 0];
      mark(dot, 'cx', at[0] + x * 8);
      mark(dot, 'cy', at[1] + y * 8);
    });
  }
}
const SLID = 150; // how long the mouse stays where a move took it, in milliseconds
export class Outputs {
  constructor(find, choose) {
    this.keys = new Map();
    this.choose = choose;
    this.motion = find('motion');
    this.pad = new XboxPad(find('gamepad'));
    find('keyboard').append(this.keyboard());
    this.rodent = this.mouse();
    find('mouse').append(this.rodent);
  }
  key(id, text, path, at, size, room) {
    const label = s('text', {x: at[0], y: at[1]}, text);
    const node = s('g', {class: 'key', 'data-key': id, role: 'button', tabindex: -1, 'aria-label': `Ways to press ${text}`}, s('path', {d: path}), label);
    fit(label, text, size, 600, room);
    const pick = () => this.choose({output: {id, text}});
    node.addEventListener('click', pick);
    this.keys.set(id, node);
    return node;
  }
  keyboard() {
    const nodes = keyRows.flatMap((row, y) => {
      let x = 0;
      return row.map(([id, text, units = 1]) => {
        const at = [(x + units / 2) * U, (y + 0.5) * U];
        x += units;
        return this.key(id, text, box(...at, units * U - 3, U - 3, 5), at, text.length > 1 ? 10.5 : 13, units * U - 9);
      });
    });
    return s('svg', {viewBox: `0 0 ${16.5 * U} ${6 * U}`, class: 'keyboard', role: 'group', 'aria-label': 'Keyboard'}, nodes);
  }
  mouse() {
    const part = (name, text, path, at) => this.key(name, text, path, at, 11, 25);
    return s('svg', {viewBox: '0 0 110 122', class: 'mouse', role: 'group', 'aria-label': 'Mouse'},
      s('path', {class: 'body', d: 'M18 38Q18 3 63 3T108 38V80Q108 119 63 119T18 80Z'}),
      part('mouse_button LEFT', 'Left', 'M20 51V38Q21 7 53 5V51Z', [36.5, 35]),
      part('mouse_button RIGHT', 'Right', 'M106 51V38Q105 7 73 5V51Z', [89.5, 35]),
      part('mouse_wheel SCROLL_UP', '↑', box(63, 13, 17, 15, 4), [63, 13]),
      part('mouse_button MIDDLE', '●', box(63, 30, 17, 16, 4), [63, 30]),
      part('mouse_wheel SCROLL_DOWN', '↓', box(63, 47, 17, 15, 4), [63, 47]),
      part('mouse_button FORWARD', 'Fwd', box(19, 66, 36, 20, 6), [19, 66]),
      part('mouse_button BACK', 'Back', box(19, 89, 36, 20, 6), [19, 89]));
  }
  /** Each key wears the colour of the first layer that sends it. */
  colour(layerOf) {
    for (const [id, node] of this.keys) {
      const layer = layerOf(id);
      mark(node, 'data-tone', layer);
      mark(node, 'data-none', !layer);
    }
  }
  update(view) {
    const down = new Set(view.down.map(does => does.id));
    for (const {kind, id} of view.events) if (['tap', 'down'].includes(kind)) this.flash(id);
    for (const [id, node] of this.keys) mark(node, 'data-down', down.has(id));
    const playing = view.mode === 'Gamepad' || [...down].some(id => id.startsWith('xinput_button') || /^(stick|trigger) /.test(id));
    mark(this.motion.parentElement, 'hidden', playing);
    mark(this.pad.node.parentElement, 'hidden', !playing);
    if (playing) this.pad.update(down, view.axes);
    this.slide(view);
  }
  /** The mouse goes the way the pointer went, and comes back to its place when that stops. */
  slide({pointer: [x, y], epoch}) {
    const [left, top] = this.epoch === epoch ? this.stood : [x, y], [dx, dy] = [x - left, y - top], far = Math.hypot(dx, dy);
    this.epoch = epoch;
    this.stood = [x, y];
    if (!far) return;
    const reach = Math.min(8, 4 + far / 6) / far;
    mark(this.rodent, 'data-moving', true);
    this.rodent.style.transform = `translate(${(dx * reach).toFixed(1)}px,${(dy * reach).toFixed(1)}px)`;
    clearTimeout(this.rests);
    this.rests = setTimeout(() => this.rest(), SLID);
  }
  rest() {
    mark(this.rodent, 'data-moving', false);
    this.rodent.style.transform = '';
  }
  reset() {
    clearTimeout(this.rests);
    this.rest();
    for (const node of this.keys.values()) {
      clearTimeout(node.fade);
      mark(node, 'data-sent', false);
    }
  }
  flash(id) {
    const node = this.keys.get(id);
    if (!node) return;
    mark(node, 'data-sent', true);
    clearTimeout(node.fade);
    node.fade = setTimeout(() => mark(node, 'data-sent', false), 170);
  }
}
