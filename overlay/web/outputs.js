// What the game gets: a keyboard and a mouse that light up, the pointer's path, and an Xbox pad where a layout plays one.
import {fit, h, mark, put, s} from './dom.js';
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
const reach = 15; // the ring that a tilt has to fill before the pointer takes its next step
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
      mark(dot, 'cx', (at[0] + x * 8).toFixed(1));
      mark(dot, 'cy', (at[1] + y * 8).toFixed(1));
    });
  }
}
export class Outputs {
  constructor(find, choose) {
    this.keys = new Map();
    this.choose = choose;
    this.typed = find('typed');
    this.pointer = find('pointer');
    this.pad = new XboxPad(find('gamepad'));
    find('keyboard').append(this.keyboard());
    find('mouse').append(this.mouse());
    this.path = [];
    this.trail = s('polyline', {class: 'trail'});
    this.gate = s('circle', {class: 'gate', r: reach});
    this.built = s('path', {class: 'built'});
    this.pointer.append(s('svg', {viewBox: '-94 -43 188 86', role: 'img', 'aria-label': 'Where the pointer went'},
      this.trail, this.gate, this.built, s('circle', {class: 'pointer', r: 3.5})));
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
        return this.key(id, text, box(...at, units * U - 3, U - 3, 5), at, text.length > 1 ? 11 : 13, units * U - 7);
      });
    });
    return s('svg', {viewBox: `0 0 ${16.5 * U} ${6 * U}`, class: 'keyboard', role: 'group', 'aria-label': 'Keyboard'}, nodes);
  }
  mouse() {
    const part = (name, text, path, at) => this.key(name, text, path, at, 11, 27);
    return s('svg', {viewBox: '0 0 108 122', class: 'mouse', role: 'group', 'aria-label': 'Mouse'},
      s('path', {class: 'body', d: 'M22 38Q22 3 63 3T104 38V80Q104 119 63 119T22 80Z'}),
      part('mouse_button LEFT', 'Left', 'M24 51V38Q25 7 53 5V51Z', [38, 34]),
      part('mouse_button RIGHT', 'Right', 'M102 51V38Q101 7 73 5V51Z', [87.5, 34]),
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
    put(this.typed, view.text.slice(-34));
    const playing = view.mode === 'Gamepad' || [...down].some(id => id.startsWith('xinput_button') || /^(stick|trigger) /.test(id));
    mark(this.pointer.parentElement, 'hidden', playing);
    mark(this.pad.node.parentElement, 'hidden', !playing);
    if (playing) this.pad.update(down, view.axes);
    this.point(view.pointer, view.epoch);
    this.steps(view.gyro);
  }
  /** Cursor Gyro moves the pointer in steps: how far the tilt has come towards the next one. */
  steps({state, threshold, pending: [x, y], moving}) {
    const on = state === 'on' && threshold > 0;
    mark(this.gate, 'hidden', !on);
    mark(this.built, 'hidden', !on);
    if (!on) return;
    const share = Math.min(1, Math.hypot(x, y) / threshold) * reach, turn = Math.atan2(y, x);
    mark(this.built, 'd', `M0 0L${(Math.cos(turn) * share).toFixed(1)} ${(Math.sin(turn) * share).toFixed(1)}`);
    mark(this.gate, 'data-on', moving);
  }
  flash(id) {
    const node = this.keys.get(id);
    if (!node) return;
    mark(node, 'data-sent', true);
    clearTimeout(node.fade);
    node.fade = setTimeout(() => mark(node, 'data-sent', false), 170);
  }
  point([x, y], epoch) {
    if (epoch !== this.epoch) this.path = [];
    this.epoch = epoch;
    const last = this.path.at(-1);
    if (last && last[0] === x && last[1] === y) return;
    this.path.push([x, y]);
    if (this.path.length > 160) this.path.shift();
    // The view follows the pointer, so the path never runs off the edge.
    const shown = this.path.map(([px, py]) => `${((px - x) / 9).toFixed(1)},${((py - y) / 9).toFixed(1)}`);
    mark(this.trail, 'points', shown.join(' '));
  }
}
