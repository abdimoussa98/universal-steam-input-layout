// Tilting the controller, by dragging its body or the pointer's box. The drawing leans the way the layout was told it
// did and settles when it is let go, as a hand would bring it back.
import {mark, put} from './dom.js';

const turns = {ArrowUp: [3, 0, 0], ArrowDown: [-3, 0, 0], ArrowLeft: [0, 3, 0], ArrowRight: [0, -3, 0]};
// How far the drawing goes with it, and at most, in degrees. It is seen from above, as when you look down at your hands.
const lean = (degrees, share, most) => Math.max(-most, Math.min(most, degrees * share)).toFixed(2);
const told = {on: 'Drag the controller’s body to aim', off: 'Nothing on this layer turns it on'};
const thumbs = {on: 'Lift the thumb', touch: 'Rest a thumb on a stick', tap: 'Tap a stick, then rest a thumb'};
export class Tilt {
  constructor(find, app, wake) {
    this.app = app;
    this.wake = wake;
    this.box = find('pointer');
    this.badge = find('gyro-state');
    this.text = find('gyro-text');
    this.thumb = find('gyro-thumb');
    this.drag(find('stage'), event => event.pointerType !== 'touch' && event.target.closest('.controller') && !event.target.closest('[data-control],[data-stick],[data-pad],[data-map]'));
    this.drag(this.box, () => true);
    this.box.addEventListener('keydown', event => {
      const turn = turns[event.code];
      if (!turn || event.metaKey || event.altKey || event.ctrlKey) return;
      event.preventDefault();
      app.motion(...event.shiftKey ? [0, 0, turn[1]] : turn, 60);
      wake();
    });
    this.box.addEventListener('keyup', event => { if (turns[event.code]) this.level(); });
  }
  drag(node, mine) {
    let last;
    node.addEventListener('pointerdown', event => {
      if (event.button || !mine(event)) return;
      event.preventDefault();
      try { node.setPointerCapture(event.pointerId); } catch { /* A finger can be gone before its touch is handled. */ }
      last = event;
    });
    node.addEventListener('pointermove', event => {
      if (last?.pointerId !== event.pointerId) return;
      const [dx, dy] = [event.clientX - last.clientX, event.clientY - last.clientY].map(n => n * 0.15);
      if (!dx && !dy) return;
      this.app.motion(...event.shiftKey ? [0, 0, -dx] : [-dy, -dx, 0], Math.max(1, event.timeStamp - last.timeStamp));
      last = event;
      this.wake();
    });
    for (const name of ['pointerup', 'pointercancel', 'lostpointercapture']) {
      node.addEventListener(name, event => {
        if (last?.pointerId !== event.pointerId) return;
        last = undefined;
        this.level();
      });
    }
  }
  level() {
    this.app.recenter();
    this.wake();
  }
  update(controller, {gyro: {state, cursor, pose: [pitch, yaw, roll]}, latched, live}) {
    const level = live || !(pitch || yaw || roll);
    mark(controller.body, 'data-level', level);
    controller.body.style.transform = level ? '' : `perspective(1500px) rotateX(${lean(-pitch, 0.7, 24)}deg) rotateY(${lean(-roll, 0.7, 24)}deg) rotateZ(${lean(-yaw, 0.5, 12)}deg)`;
    put(this.badge, state === 'on' ? cursor ? 'Gyro on, in steps' : 'Gyro on' : 'Gyro off');
    mark(this.badge, 'data-on', state === 'on');
    put(this.text, live && state === 'on' ? 'Tilt your controller to aim' : told[state] ?? '');
    mark(this.text, 'hidden', !told[state]);
    const resting = latched.includes('right_joystick/touch');
    mark(this.thumb, 'hidden', !resting && !['touch', 'tap'].includes(state));
    put(this.thumb, thumbs[resting ? 'on' : state] ?? '');
  }
}
