// What the mouse or a finger does on the drawing: press what is under it, only touch it as a thumb would, or take hold of
// the controller and tilt it.
import {mark, press, touch} from './dom.js';

const finger = touch.matches;
const told = {
  click: () => finger ? 'Tap or hold a control. Drag a stick. Swipe or tap a pad.' : 'Click a control; right-click keeps it held. Drag a stick or the body. Swipe a pad, or click its keys.',
  touch: feel => `${feel} the pointer without being pressed: tap twice, hold or drag. ${finger ? 'Buttons still press.' : 'Right-click leaves the thumb there.'}`,
  tilt: () => `Drag to tilt the controller${finger ? '' : ', and hold Shift to roll it'}.`,
};
export class Pointer {
  constructor(find, changed) {
    this.stage = find('stage');
    this.buttons = [...find('pointer').children];
    this.feels = new Set();
    for (const node of this.buttons) node.addEventListener('click', () => { this.set(node.dataset.pointer); changed(); });
    this.set('click');
  }
  set(mode) {
    this.mode = mode;
    for (const node of this.buttons) press(node, node.dataset.pointer === mode);
    mark(this.stage, 'data-pointer', mode);
  }
  /** Which sticks and pads of the controller that is up now feel a thumb that only rests there. */
  load(feels, controller) {
    this.feels = new Set(feels);
    for (const [id, {node}] of controller.parts) if (node.matches('.stick,.surface')) mark(node, 'data-feels', this.feels.has(id));
  }
  /** Whether a press on this only touches it now. */
  touches(source) { return this.mode === 'touch' && this.feels.has(source); }
  /** What to do with it, in a line. */
  get hint() { return told[this.mode](this.feels.has('joystick') ? 'Sticks and pads feel' : 'The touchpad feels'); }
}
