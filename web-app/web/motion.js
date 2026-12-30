// The motion card shows the active gyro's readings and pointer output.
import {h, mark, put, touch} from './dom.js';
import {Ring, Trail} from './aim.js';

// Which number of a turn each axis is, and which way counts as more: to the right, up, and over to the right.
const axes = [['Yaw', 1, -1, 'left and right'], ['Pitch', 0, 1, 'up and down'], ['Roll', 2, -1, 'over to a side']];
const FAST = 200; // degrees a second that fill a bar
/** How long a bar is, from -1 to 1. A slow turn, as for aiming, can be seen as well as a quick one. */
const long = speed => Math.sign(speed) * Math.sqrt(Math.min(1, Math.abs(speed) / FAST));
const number = (n, digits) => n.toFixed(digits).replace(/^-(0(\.0)?)$/, '$1').replace('-', '−');
const none = 'Nothing on this layer turns it on';
const lower = text => text[0].toLowerCase() + text.slice(1);
/** Whose thumbs have the gyro on, where a thumb does. */
const sides = by => ['left', 'right'].filter((_, i) => by[i]).join(' + ') || 'on';
/** What the gyro waits for, in the words of what the pointer does now. */
const waits = {
  touch: {touch: 'Double tap a stick, or hold it, to aim', click: 'Choose Touch and double tap a stick to aim'},
  hold: {touch: 'Rest a thumb on a stick and hold a bumper or trigger to aim', click: 'Choose Touch, rest a thumb on a stick and hold a bumper or trigger to aim', bare: 'Hold a bumper or trigger to aim'},
  tap: {touch: 'Double tap a stick to aim', click: 'Choose Touch and double tap a stick to aim'},
};
export class Motion {
  constructor(find) {
    this.touchMode = find('pointer').querySelector('[data-pointer="touch"]');
    this.badge = find('gyro-state');
    this.text = find('gyro-text');
    this.ring = new Ring(find('gyro-step'));
    this.trail = new Trail(find('gyro-trail'));
    this.rows = axes.map(([name, axis, sign, way]) => {
      const [bar, far, fast] = [h('i', {class: 'rate'}, h('i')), h('b'), h('span')];
      return {axis, sign, bar, far, fast, node: h('li', {title: `${name}: ${way}`}, h('em', {}, name), bar, far, fast)};
    });
    this.card = find('motion');
    this.card.append(h('ul', {}, this.rows.map(row => row.node)));
  }
  /** `feels` is whether a stick of this controller feels a thumb. */
  update({gyro, live, beyond, chips, pointer, replaying}, mode, feels) {
    const {state, turned, rate, step, layer} = gyro, on = state === 'on';
    // The thumb on a real stick that feels it needs nothing chosen on the page, and a real gyro no body to drag.
    const [thumb, hand] = ['stick/touch', 'gyro'].map(what => live && !beyond.some(id => id.endsWith(what)));
    for (const {axis, sign, bar, far, fast} of this.rows) {
      const speed = rate[axis] * sign;
      bar.firstChild.style.transform = `scaleX(${long(speed).toFixed(3)})`;
      put(far, `${number(turned[axis] * sign, 1)}°`);
      put(fast, `${number(speed, 0)}°/s`);
    }
    put(this.badge, `${layer?.name ?? 'Gyro'} · ${on ? sides(gyro.by) : 'off'}`);
    for (const node of [this.badge, this.card.parentNode]) mark(node, 'data-tone', layer?.tone);
    mark(this.badge, 'data-on', on);
    mark(this.card, 'data-off', !on);
    this.ring.update(step);
    this.trail.update(gyro, pointer);
    put(this.text, step ? 'At the edge the mouse steps'
      : on ? hand || replaying ? 'The mouse follows every tilt' : touch.matches && mode === 'click' && !this.touchMode.disabled ? 'Choose Touch and drag the body to aim' : 'Drag the body to aim'
        : layer ? `To aim: ${lower(chips.find(chip => chip.goal === layer.tone).how)}` : (!feels && waits[state]?.bare || waits[state]?.[thumb ? 'touch' : mode]) ?? none);
  }
}
