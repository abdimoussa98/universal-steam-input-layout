// How the drawing sits on the screen: all of it, as large as there is room for, with words large enough to read.
import {glide, mark, press, put, remember, remembered} from './dom.js';

// The smallest letters on a control, in units of the drawing, and how large they should come out, in pixels.
const [SMALLEST, READABLE] = [11.6, 9.4];
/** How many times larger than usual words can be. In steps, so that a window on its way to another size seldom needs a new drawing. */
const steps = [1, 1.08, 1.18, 1.3, 1.5];

export class Stage {
  constructor(find) {
    this.node = find('stage');
    this.title = find('rail-title');
    this.told = find('rail');
  }
  /** What the style sheet has room for here, the whole controller or only what a hand can press: see `Controller`. */
  get form() { return getComputedStyle(this.node).getPropertyValue('--form').trim(); }
  put(controller) {
    this.node.replaceChildren(controller.body);
    mark(this.node, 'data-controller', controller.name);
    this.node.style.setProperty('--share', controller.art.share ?? 1);
  }
  /** How much larger words have to be where this drawing came out small. */
  words({node, art}) {
    const {width, height} = node.viewBox.baseVal, scale = Math.min(node.clientWidth / width, node.clientHeight / height);
    return steps.find(step => step * SMALLEST * art.unit * scale >= READABLE) ?? steps.at(-1);
  }
  /** Something is about to play on the drawing: bring that and what is told of it into view, if most of either is off the screen. */
  look() {
    const off = node => {
      const {top, bottom, height} = node.getBoundingClientRect(), seen = Math.min(bottom, innerHeight) - Math.max(top, 0);
      return seen < Math.min(height, innerHeight) * 0.8;
    };
    if (off(this.node) || off(this.told)) this.title.scrollIntoView({block: 'start', behavior: glide()});
  }
}
/** The slider for how large the controller is drawn, next to the size that fits the window. It is kept for the next visit. */
export class Size {
  constructor(find, stage, changed) {
    Object.assign(this, {slider: find('size'), shown: find('size-now'), stage: stage.node, changed});
    this.slider.addEventListener('input', () => this.set(this.slider.value));
    this.set(remembered('controller-size') ?? 100);
  }
  set(percent) {
    const {stage} = this;
    const middle = [(stage.scrollLeft + stage.clientWidth / 2) / stage.scrollWidth, (stage.scrollTop + stage.clientHeight / 2) / stage.scrollHeight];
    this.slider.value = percent; // It takes only what it can be set to.
    const {value} = this.slider;
    stage.style.setProperty('--size', value / 100);
    mark(stage, 'data-large', value > 100);
    put(this.shown, `${value}%`);
    remember('controller-size', value);
    // What was in the middle stays there.
    const [left, top] = [middle[0] * stage.scrollWidth - stage.clientWidth / 2, middle[1] * stage.scrollHeight - stage.clientHeight / 2];
    stage.scrollTo({left, top, behavior: 'instant'});
    this.changed();
  }
}
/** The button for the other drawing of the trackpads, see `FacePad`, which is there to be tried. */
export class Faces {
  constructor(find, changed) {
    this.button = find('faces');
    this.set(remembered('new-trackpads') === 'yes');
    this.button.addEventListener('click', () => { this.set(!this.on); changed(); });
  }
  set(on) {
    this.on = on;
    press(this.button, on);
    remember('new-trackpads', on ? 'yes' : 'no');
  }
}
/** The button that keeps the next control held, for a hand with no right mouse button. */
export class Keep {
  constructor(find) {
    this.button = find('keep');
    this.set(false);
    this.button.addEventListener('click', () => this.set(!this.on));
  }
  set(on) {
    this.on = on;
    press(this.button, on);
    put(this.button, on ? 'Tap what to keep' : 'Keep held');
  }
  /** Whether this press is the one to keep. It counts once. */
  use() {
    const {on} = this;
    if (on) this.set(false);
    return on;
  }
}
