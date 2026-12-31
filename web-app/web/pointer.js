// What the mouse or a finger does on the drawing: press what is under it with force, or only touch it as a thumb would.
// Either way the body in between is there to take hold of the controller and tilt it.
import {ownerOf} from './controller.js';
import {mark, press, touch} from './dom.js';

const finger = touch.matches;
// On a phone each is one line, so that the drawing stays where it is.
const told = {
  both: () => 'Touch and click on your controller.',
  click: (sticks, pads, aiming) => {
    const drag = aiming ? 'Drag a stick, or drag the body to tilt.' : 'Drag a stick.';
    if (!sticks && !pads) return finger ? 'Tap, hold or drag. Nothing here feels a touch.' : `Click presses a control and right-click keeps it held. ${drag} Touch is off for this controller.`;
    return finger ? 'Tap or hold a control. Drag a stick.' : `Click presses a control and right-click keeps it held. ${drag}${pads ? ' Choose Touch to swipe a pad.' : ''}`;
  },
  touch: (sticks, pads) => {
    if (!sticks) return finger ? 'Swipe the touchpad. Sticks feel no touch.' : 'Swipe the touchpad, or rest on it. The sticks of an Edge feel no touch. Choose Click for the buttons under your thumbs.';
    return finger ? 'Swipe a pad. Double tap a stick to aim.' : 'Swipe a pad, or tap twice and circle. Double tap a stick, hold and drag to aim. Choose Click to press with your thumbs.';
  },
};
/** The buttons under the fingers. The other ones are under a thumb, which to touch only rests. */
const fingers = /bumper|trigger|_back_/;
export class Pointer {
  constructor(find, changed) {
    this.stage = find('stage');
    this.selector = find('pointer');
    this.automatic = find('automatic');
    this.buttons = [...this.selector.children];
    this.feels = new Set();
    for (const node of this.buttons) node.addEventListener('click', () => { this.set(node.dataset.pointer); changed(); });
    this.parts = new Map();
    this.connected = false;
    this.set('click');
  }
  /** A controller that supplies the thumb inputs needs no pointer choice. Standard gamepads
   *  can leave pads and stick touch to the page, so keep the selector for those inputs. */
  update({live, input, beyond}) {
    const connected = live && input.reporting && !beyond.some(id => /trackpad$|stick\/touch$/.test(id));
    if (this.connected === connected) return;
    this.connected = connected;
    for (const part of this.parts.values()) part.map?.hover(null);
    this.set(this.chosen);
  }
  /** What the visitor chose, as far as this controller can do that: where nothing feels a touch there is only Click. */
  set(chosen) {
    this.chosen = chosen;
    const numb = this.parts.size > 0 && !this.feels.size, mode = this.connected ? 'both' : numb ? 'click' : chosen;
    this.selector.hidden = this.connected;
    this.automatic.hidden = !this.connected;
    this.mode = mode;
    for (const node of this.buttons) {
      press(node, node.dataset.pointer === mode);
      if (node.dataset.pointer !== 'click') node.disabled = numb;
    }
    mark(this.stage, 'data-pointer', mode);
    for (const {node} of this.parts.values()) {
      const idle = !this.answers(ownerOf(node), false);
      mark(node, 'data-idle', idle);
      mark(node, 'aria-disabled', idle && 'true');
    }
  }
  /** Which sticks and pads of the controller that is up now feel a thumb that only rests there. */
  load(feels, controller) {
    this.feels = new Set(feels);
    for (const [id, {node}] of controller.parts) if (node.matches('.stick,.surface')) mark(node, 'data-feels', this.feels.has(id));
    this.parts = controller.parts;
    this.set(this.chosen);
  }
  /** Whether a press on this does anything now. The one place that knows: the hands ask it, and what it says no to stands
   *  back on the drawing. What is `kept` held can always be let go. */
  answers({node, control, surface}, kept = node.matches('[data-kept]')) {
    return this.mode !== 'touch' || kept || (surface ? this.feels.has(surface) : fingers.test(control));
  }
  /** Whether a press on this only touches it now. */
  touches(surface) {
    return this.mode === 'touch' && this.feels.has(surface);
  }
  /** Whether a press here rests on a stick that feels it. */
  rests(event) {
    const surface = ownerOf(event.target)?.surface;
    return this.mode === 'touch' && /stick$/.test(surface) && this.touches(surface);
  }
  /** Whether a press here takes hold of the controller by its body. A finger there scrolls the page instead, unless another
   *  is on the controller, Touch is chosen or this controller has no Touch mode. */
  grips(event) {
    if (!this.stage.hasAttribute('data-aiming')) return false;
    // A drawing that is on its way back from the last turn is found where it was a moment ago, so look again.
    const {clientX, clientY} = event.changedTouches?.[0] ?? event, beside = event.target.matches('.controller');
    const under = beside && document.elementFromPoint(clientX, clientY) || event.target;
    if (ownerOf(under)) return false;
    const first = event.pointerType === 'touch' ? event.isPrimary : event.touches?.length === 1;
    return Boolean(under.closest('.controller')) && (!first || (this.mode === 'touch' || !this.feels.size) && !under.matches('.controller'));
  }
  /** What to do with it, in a line. */
  hint(aiming) { return told[this.mode](this.feels.has('joystick'), [...this.feels].some(id => id.endsWith('trackpad')), aiming); }
}
