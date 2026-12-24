// What the mouse or a finger does on the drawing: press what is under it with force, or only touch it as a thumb would.
// Either way the body in between is there to take hold of the controller and tilt it.
import {ownerOf} from './controller.js';
import {mark, press, touch} from './dom.js';

const finger = touch.matches;
// On a phone each is one line, so that the drawing stays where it is.
const told = {
  click: () => finger ? 'Tap or hold a control. Drag a stick.' : 'Click a control; right-click keeps it held. Drag a stick, or drag the body to tilt. Choose Touch to swipe a pad.',
  touch: sticks => {
    if (!sticks) return finger ? 'Swipe the touchpad. Sticks feel no touch.' : 'Swipe the touchpad, or rest on it. The sticks of an Edge feel no touch.';
    return finger ? 'Swipe a pad. Double tap a stick to aim.' : 'Swipe a pad, or tap twice and circle. Double tap a stick for the gyro, then drag the body to aim.';
  },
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
  touches(surface) { return this.mode === 'touch' && this.feels.has(surface); }
  /** Whether a press here takes hold of the controller. A mouse can do that by the body, and by a stick that it only
   *  touches. A finger on the body scrolls the page instead, unless another is on the controller or it is to touch. */
  grips(event) {
    const on = ownerOf(event.target), first = event.pointerType === 'touch' ? event.isPrimary : event.touches?.length === 1;
    if (on) return /stick$/.test(on.surface) && this.touches(on.surface);
    return Boolean(event.target.closest('.controller')) && (!first || this.mode === 'touch' && !event.target.matches('.controller'));
  }
  /** What to do with it, in a line. */
  get hint() { return told[this.mode](this.feels.has('joystick')); }
}
