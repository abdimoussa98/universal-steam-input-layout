// The motion card: how far the controller is turned about each axis and how fast, and what the layout makes of it.
import {animate, h, mark, put, touch} from './dom.js';

// Which number of a turn each axis is, and which way counts as more: to the right, up, and over to the right.
const axes = [['Yaw', 1, -1, 'left and right'], ['Pitch', 0, 1, 'up and down'], ['Roll', 2, -1, 'over to a side']];
const FAST = 200; // degrees a second that fill a bar
/** How long a bar is, from -1 to 1. A slow turn, as for aiming, can be seen as well as a quick one. */
const long = speed => Math.sign(speed) * Math.sqrt(Math.min(1, Math.abs(speed) / FAST));
const number = (n, digits) => n.toFixed(digits).replace(/^-(0(\.0)?)$/, '$1').replace('-', '−');
const none = 'Nothing on this layer turns it on', aims = touch.matches ? 'Choose Tilt and drag to aim' : 'Drag the body to aim, or choose Tilt';
/** What the gyro waits for, in the words of what the pointer does now. */
const waits = {
  touch: {touch: 'Rest a thumb on a stick to aim', other: 'Choose Touch and rest on a stick to aim'},
  tap: {touch: 'Tap a stick, then rest on it to aim', other: 'Choose Touch, tap a stick, then rest on it to aim'},
};
export class Motion {
  constructor(find) {
    this.badge = find('gyro-state');
    this.text = find('gyro-text');
    this.next = find('gyro-step');
    this.rows = axes.map(([name, axis, sign, way]) => {
      const [bar, far, fast] = [h('i', {class: 'rate'}, h('i')), h('b'), h('span')];
      return {axis, sign, bar, far, fast, node: h('li', {title: `${name}: ${way}`}, h('em', {}, name), bar, far, fast)};
    });
    find('motion').append(h('ul', {}, this.rows.map(row => row.node)));
    this.taken = 0;
  }
  update({gyro: {state, pose, rate, step}, live}, mode) {
    for (const {axis, sign, bar, far, fast} of this.rows) {
      const speed = rate[axis] * sign;
      bar.firstChild.style.transform = `scaleX(${long(speed).toFixed(3)})`;
      put(far, `${number(pose[axis] * sign, 1)}°`);
      put(fast, `${number(speed, 0)}°/s`);
    }
    const on = state === 'on';
    put(this.badge, on ? step ? 'Gyro on, in steps' : 'Gyro on' : 'Gyro off');
    mark(this.badge, 'data-on', on);
    mark(this.next, 'hidden', !step);
    mark(this.text, 'hidden', Boolean(step));
    put(this.text, on ? live || mode === 'tilt' ? 'The mouse follows every tilt' : aims : waits[state]?.[mode === 'touch' ? 'touch' : 'other'] ?? none);
    if (step) this.step(step);
  }
  /** Where the pointer goes in steps: how much of the next one the tilt has filled, and how many it took. */
  step({filled, taken}) {
    const [, bar, count] = this.next.children;
    bar.firstChild.style.transform = `scaleX(${filled.toFixed(3)})`;
    put(count, taken);
    if (taken > this.taken) animate(bar, [{backgroundColor: '#5ad3e2'}, {}], 240);
    this.taken = taken;
  }
}
