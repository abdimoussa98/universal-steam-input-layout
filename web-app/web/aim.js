// The controller drawing is shared by a live hand and a recorded Guide turn.
// Keep sensor readings and pointer output untouched. In cursor mode, sample
// the pose only on a real threshold crossing, grouping subpixel changes.
import {mark} from './dom.js';

const soft = (degrees, most) => most * Math.tanh(degrees / most);
export class Rotation {
  reset() {
    this.shown = null;
    this.crossing = null;
  }
  update(body, gyro, pose = gyro.turned) {
    const {state, step, threshold} = gyro;
    if (state !== 'on') pose = [0, 0, 0];
    const level = Math.hypot(...pose) < 0.05;
    if (!step || level || !this.shown || this.crossing > step.taken) {
      this.shown = pose;
      this.crossing = step?.taken;
    } else if (this.crossing !== step.taken) {
      this.crossing = step.taken;
      // A full threshold of 5 corresponds to a degree in the drawing.
      const distance = Math.hypot(...pose.map((angle, i) => angle - this.shown[i]));
      if (distance >= threshold / 5) this.shown = pose;
    }
    const [pitch, yaw, roll] = this.shown;
    const far = Math.hypot(...this.shown);
    mark(body, 'data-level', level && !step);
    const moved = [soft(-yaw, 14), soft(-pitch, 8), -120 * Math.tanh(far / 20)].map(n => n.toFixed(1) + 'px');
    const [x, y, z] = [soft(-pitch, 34), soft(-roll, 34), soft(-yaw, 11)].map(n => n.toFixed(2) + 'deg');
    body.style.transform = far < .05 ? '' : `perspective(1100px) translate3d(${moved}) rotateX(${x}) rotateY(${y}) rotateZ(${z})`;
  }
}
