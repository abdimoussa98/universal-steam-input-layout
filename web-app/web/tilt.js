// A thumb may already be resting on a stick when the gyro switches on.
import {follow, mark} from './dom.js';

const turns = {ArrowUp: [3, 0, 0], ArrowDown: [-3, 0, 0], ArrowLeft: [0, 3, 0], ArrowRight: [0, -3, 0]};
const PULL = 0.15; // degrees that a drag of one pixel turns it
const STILL = 90; // how long a hand holds still before it says so, in milliseconds
const HOME = 900; // and how long the drawing takes to come back to a real controller that is held some other way
const DOWN = 90; // or lays itself down once the gyro is off
/** The same turn as long as it is small, and never more than `most`. */
const soft = (degrees, most) => most * Math.tanh(degrees / most);
export class Tilt {
  /** `aims` says whether the gyro is on now. */
  constructor(find, app, {pointer, wake, aims}) {
    Object.assign(this, {app, wake, aims, shown: [0, 0, 0], last: null, at: 0});
    this.stage = find('stage');
    this.drag(this.stage, pointer);
    const card = find('motion');
    card.addEventListener('keydown', event => {
      const turn = turns[event.code];
      if (!this.aims() || !turn || event.metaKey || event.altKey || event.ctrlKey) return;
      event.preventDefault();
      this.keyTilt = true;
      app.motion(...event.shiftKey ? [0, 0, turn[1]] : turn, 60);
      wake();
    });
    card.addEventListener('keyup', event => { if (this.keyTilt && turns[event.code]) { this.keyTilt = false; this.level(); } });
  }
  drag(node, pointer) {
    this.drags = follow(node, event => {
      const rests = pointer.rests(event);
      if (event.button || !rests && !pointer.grips(event)) return null;
      event.preventDefault();
      return {last: event, rests};
    }, (on, event) => {
      if (!this.aims()) return void (on.last = event);
      const [dx, dy] = [event.clientX - on.last.clientX, event.clientY - on.last.clientY].map(n => n * PULL);
      if (!dx && !dy) return;
      on.moved = true;
      this.app.motion(...event.shiftKey ? [0, 0, -dx] : [-dy, -dx, 0], Math.max(1, event.timeStamp - on.last.timeStamp));
      on.last = event;
      clearTimeout(on.still);
      on.still = setTimeout(() => { if (this.aims()) { this.app.motion(0, 0, 0, 1000); this.wake(); } }, STILL);
      this.wake();
    }, on => {
      clearTimeout(on.still);
      if (on.moved) this.level();
    });
  }
  level() {
    if (!this.aims()) return;
    this.app.recenter();
    this.wake();
  }
  /** How far the drawing is turned. A real controller turns it from where it is when the gyro comes on. Nobody says how that is
   *  held at rest: that is how it was held lately. */
  from({pose, turned, state}, real) {
    const now = performance.now(), on = state === 'on', kept = Math.exp((this.at - now) / (on ? HOME : DOWN));
    const moved = on && this.last ? pose.map((degrees, i) => degrees - this.last[i]) : [0, 0, 0];
    this.shown = real ? this.shown.map((degrees, i) => degrees * kept + moved[i]) : turned;
    Object.assign(this, {at: now, last: real && on ? pose : null});
    return this.shown;
  }
  /** It is seen from above, as when you look down at your hands. It goes a little to where it points, and away from the
   *  eye, so that it keeps clear of what stands round it. */
  update({body}, {gyro, live, beyond}) {
    const enabled = gyro.state === 'on' && (!live || beyond.includes('gyro'));
    mark(this.stage, 'data-aiming', enabled);
    if (!enabled) {
      this.keyTilt = false;
      for (const [id, drag] of this.drags) {
        clearTimeout(drag.still);
        drag.moved = false;
        if (drag.rests) continue;
        this.drags.delete(id);
        if (this.stage.hasPointerCapture(id)) this.stage.releasePointerCapture(id);
      }
    }
    const [pitch, yaw, roll] = this.from(gyro, live && !beyond.includes('gyro')), far = Math.hypot(pitch, yaw, roll), level = far < 0.05;
    mark(body, 'data-level', level);
    const moved = [soft(-yaw, 14), soft(-pitch, 8), -120 * Math.tanh(far / 20)].map(n => `${n.toFixed(1)}px`);
    const [x, y, z] = [soft(-pitch, 34), soft(-roll, 34), soft(-yaw, 11)].map(n => `${n.toFixed(2)}deg`);
    body.style.transform = level ? '' : `perspective(1100px) translate3d(${moved}) rotateX(${x}) rotateY(${y}) rotateZ(${z})`;
  }
}
