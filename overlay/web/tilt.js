// Tilting the controller by dragging it, and the drawing that goes with it: with a drag, with a gesture that plays, and with
// a real controller in the hand. It settles when it is let go, as a hand would bring it back.
import {ownerOf} from './controller.js';
import {follow, mark} from './dom.js';

const turns = {ArrowUp: [3, 0, 0], ArrowDown: [-3, 0, 0], ArrowLeft: [0, 3, 0], ArrowRight: [0, -3, 0]};
const PULL = 0.15; // degrees that a drag of one pixel turns it
const STILL = 90; // how long a hand holds still before it says so, in milliseconds
const HOME = 900; // and how long the drawing takes to come back to a real controller that is held some other way
/** The same turn as long as it is small, and never more than `most`. */
const soft = (degrees, most) => most * Math.tanh(degrees / most);
export class Tilt {
  constructor(find, app, pointer, wake) {
    Object.assign(this, {app, wake, rest: [0, 0, 0], at: 0});
    // A second finger can tilt it while the first is on a stick.
    this.drag(find('stage'), event => pointer.mode === 'tilt'
      || (event.pointerType !== 'touch' || !event.isPrimary) && event.target.closest('.controller') && !ownerOf(event.target));
    const card = find('motion');
    card.addEventListener('keydown', event => {
      const turn = turns[event.code];
      if (!turn || event.metaKey || event.altKey || event.ctrlKey) return;
      event.preventDefault();
      app.motion(...event.shiftKey ? [0, 0, turn[1]] : turn, 60);
      wake();
    });
    card.addEventListener('keyup', event => { if (turns[event.code]) this.level(); });
  }
  drag(node, mine) {
    follow(node, event => {
      if (event.button || !mine(event)) return null;
      event.preventDefault();
      return {last: event};
    }, (on, event) => {
      const [dx, dy] = [event.clientX - on.last.clientX, event.clientY - on.last.clientY].map(n => n * PULL);
      if (!dx && !dy) return;
      this.app.motion(...event.shiftKey ? [0, 0, -dx] : [-dy, -dx, 0], Math.max(1, event.timeStamp - on.last.timeStamp));
      on.last = event;
      clearTimeout(on.still);
      on.still = setTimeout(() => { this.app.motion(0, 0, 0, 1000); this.wake(); }, STILL);
      this.wake();
    }, on => {
      clearTimeout(on.still);
      this.level();
    });
  }
  level() {
    this.app.recenter();
    this.wake();
  }
  /** How far the drawing is turned. Nobody says how a real controller is held at rest: that is how it was held lately. */
  from(pose, live) {
    const now = performance.now(), share = live ? 1 - Math.exp((this.at - now) / HOME) : 1;
    this.rest = live ? this.rest.map((rest, i) => rest + (pose[i] - rest) * share) : [0, 0, 0];
    this.at = now;
    return pose.map((degrees, i) => degrees - this.rest[i]);
  }
  /** It is seen from above, as when you look down at your hands. It goes a little to where it points, and away from the
   *  eye, so that it keeps clear of what stands round it. */
  update({body}, {gyro: {pose}, live}) {
    const [pitch, yaw, roll] = this.from(pose, live), far = Math.hypot(pitch, yaw, roll), level = far < 0.05;
    mark(body, 'data-level', level);
    const moved = [soft(-yaw, 14), soft(-pitch, 8), -120 * Math.tanh(far / 20)].map(n => `${n.toFixed(1)}px`);
    const [x, y, z] = [soft(-pitch, 34), soft(-roll, 34), soft(-yaw, 11)].map(n => `${n.toFixed(2)}deg`);
    body.style.transform = level ? '' : `perspective(1100px) translate3d(${moved}) rotateX(${x}) rotateY(${y}) rotateZ(${z})`;
  }
}
