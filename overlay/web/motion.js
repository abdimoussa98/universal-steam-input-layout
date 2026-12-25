// The motion card: what the gyro reads while a layer has it on, and what the layout makes of that. The drawing turns either
// way, see `tilt.js`: that is only to look at.
import {animate, h, mark, put, touch} from './dom.js';

// Which number of a turn each axis is, and which way counts as more: to the right, up, and over to the right.
const axes = [['Yaw', 1, -1, 'left and right'], ['Pitch', 0, 1, 'up and down'], ['Roll', 2, -1, 'over to a side']];
const FAST = 200; // degrees a second that fill a bar
/** How long a bar is, from -1 to 1. A slow turn, as for aiming, can be seen as well as a quick one. */
const long = speed => Math.sign(speed) * Math.sqrt(Math.min(1, Math.abs(speed) / FAST));
const number = (n, digits) => n.toFixed(digits).replace(/^-(0(\.0)?)$/, '$1').replace('-', '−');
const none = 'Nothing on this layer turns it on';
/** What the gyro waits for, in the words of what the pointer does now. */
const waits = {
  touch: {touch: 'Double tap a stick, or hold it, to aim', click: 'Choose Touch and double tap a stick to aim'},
  tap: {touch: 'Double tap a stick to aim', click: 'Choose Touch and double tap a stick to aim'},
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
    this.card = find('motion');
    this.card.append(h('ul', {}, this.rows.map(row => row.node)));
    this.taken = 0;
  }
  update({gyro: {state, turned, rate, step}, live, beyond}, mode) {
    // The thumb on a real stick that feels it needs nothing chosen on the page, and a real gyro no body to drag.
    const [thumb, hand] = ['stick/touch', 'gyro'].map(what => live && !beyond.some(id => id.endsWith(what)));
    for (const {axis, sign, bar, far, fast} of this.rows) {
      const speed = rate[axis] * sign;
      bar.firstChild.style.transform = `scaleX(${long(speed).toFixed(3)})`;
      put(far, `${number(turned[axis] * sign, 1)}°`);
      put(fast, `${number(speed, 0)}°/s`);
    }
    const on = state === 'on';
    put(this.badge, on ? step ? 'Gyro on, in steps' : 'Gyro on' : 'Gyro off');
    mark(this.badge, 'data-on', on);
    mark(this.card, 'data-off', !on);
    mark(this.next, 'hidden', !step);
    mark(this.text, 'hidden', Boolean(step));
    put(this.text, on ? hand ? 'The mouse follows every tilt' : touch.matches && mode === 'click' ? 'Choose Touch and drag the body to aim' : 'Drag the body to aim' : waits[state]?.[thumb ? 'touch' : mode] ?? none);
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
