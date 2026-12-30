// What the mouse or a finger does on the drawing: press what is under it with force, or only touch it as a thumb would.
// Either way the body in between is there to take hold of the controller and tilt it.
import {ownerOf} from './controller.js';
import {mark, press, touch} from './dom.js';

const finger = touch.matches;
// On a phone each is one line, so that the drawing stays where it is.
const told = {
  click: (sticks, pads) => finger ? 'Tap or hold a control. Drag a stick.' : `Click a control; right-click keeps it held. Drag a stick, or drag the body to tilt.${pads ? ' Choose Touch to swipe a pad.' : ''}`,
  touch: (sticks, pads) => {
    if (!sticks && !pads) return finger ? 'Drag the body to tilt. Nothing on this controller feels a touch.' : 'Drag the body to tilt. Nothing on this controller feels a touch, so choose Click to press.';
    if (!sticks) return finger ? 'Swipe the touchpad. Sticks feel no touch.' : 'Swipe the touchpad, or rest on it. The sticks of an Edge feel no touch.';
    return finger ? 'Swipe a pad. Double tap a stick to aim.' : 'Swipe a pad, or tap twice and circle. Double tap a stick, hold and drag to aim. Choose Click to lean one.';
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
  /** Whether a press here rests on a stick that feels it. */
  rests(event) {
    const surface = ownerOf(event.target)?.surface;
    return /stick$/.test(surface) && this.touches(surface);
  }
  /** Whether a press here takes hold of the controller by its body. A finger there scrolls the page instead, unless another
   *  is on the controller or it is to touch. */
  grips(event) {
    // A drawing that is on its way back from the last turn is found where it was a moment ago, so look again.
    const {clientX, clientY} = event.changedTouches?.[0] ?? event, beside = event.target.matches('.controller');
    const under = beside && document.elementFromPoint(clientX, clientY) || event.target;
    if (ownerOf(under)) return false;
    const first = event.pointerType === 'touch' ? event.isPrimary : event.touches?.length === 1;
    return Boolean(under.closest('.controller')) && (!first || this.mode === 'touch' && !under.matches('.controller'));
  }
  /** What to do with it, in a line. */
  get hint() { return told[this.mode](this.feels.has('joystick'), [...this.feels].some(id => id.endsWith('trackpad'))); }
}
