// How the drawing sits on the screen: how large, and on a phone held upright one side at a time.
import {glide, mark, press, put} from './dom.js';

export class Sides {
  constructor(find) {
    this.stage = find('stage');
    this.title = find('rail-title');
    this.told = find('rail');
    this.buttons = [...find('sides').children];
    this.at = 0;
    this.buttons.forEach((button, i) => button.addEventListener('click', () => this.go(i)));
    this.stage.addEventListener('scroll', () => this.tell(), {passive: true});
  }
  /** What the style sheet has room for here: see `Controller`. */
  get form() { return getComputedStyle(this.stage).getPropertyValue('--form').trim(); }
  get spare() { return this.stage.scrollWidth - this.stage.clientWidth; }
  /** Another controller is up, with its own places to stop. It starts on the side the last one was on, or in the middle
   *  where one that is larger than the window has no sides to stop at. */
  load({stops}) {
    this.buttons.forEach((button, i) => mark(button, 'hidden', !stops[i]));
    const side = getComputedStyle(this.stage).scrollSnapType === 'none' ? 1 : stops[this.at] ? this.at : 0;
    this.stage.scrollTo({left: this.spare * side / 2, behavior: 'instant'});
    this.tell();
  }
  /** Left, middle or right: 0, 1 or 2. */
  go(side) {
    this.stage.scrollTo({left: this.spare * side / 2, behavior: glide()});
  }
  tell() {
    if (this.spare > 1) this.at = Math.round(2 * this.stage.scrollLeft / this.spare);
    mark(this.stage, 'data-fits', this.spare <= 1);
    this.buttons.forEach((button, i) => press(button, i === this.at));
  }
  /** Something is about to play on the drawing: bring that and what is told of it into view, if most of either is off the screen. */
  look() {
    const off = node => {
      const {top, bottom, height} = node.getBoundingClientRect(), seen = Math.min(bottom, innerHeight) - Math.max(top, 0);
      return seen < Math.min(height, innerHeight) * 0.8;
    };
    if (off(this.stage) || off(this.told)) this.title.scrollIntoView({block: 'start', behavior: glide()});
  }
  /** Go where a gesture that plays by itself is pressing, if none of it is on the side that is up. */
  follow(view) {
    if (!view.scene?.playing || this.spare <= 1) return void (this.led = null);
    const pressed = this.stage.querySelectorAll('[data-control][data-held],[data-pad][data-held],[data-stick][data-leaning]');
    const {left, right, width} = this.stage.getBoundingClientRect();
    const middles = [...pressed].map(node => node.getBoundingClientRect()).map(box => box.x + box.width / 2);
    if (!middles.length || middles.some(x => x > left && x < right)) return void (this.led = null);
    const side = middles[0] < left + width / 2 ? 0 : 2;
    if (this.led === side) return;
    this.led = side;
    this.go(side);
  }
}
/** The slider for how large the controller is drawn, next to the size that fits the window. It is kept for the next visit. */
export class Size {
  constructor(find, sides) {
    Object.assign(this, {slider: find('size'), shown: find('size-now'), sides});
    this.slider.addEventListener('input', () => this.set(this.slider.value));
    let last;
    try { last = localStorage.getItem('controller-size'); } catch { /* A browser can refuse to keep things. */ }
    this.set(last ?? 100);
  }
  set(percent) {
    const {stage} = this.sides;
    const middle = [(stage.scrollLeft + stage.clientWidth / 2) / stage.scrollWidth, (stage.scrollTop + stage.clientHeight / 2) / stage.scrollHeight];
    this.slider.value = percent; // It takes only what it can be set to.
    const {value} = this.slider;
    stage.style.setProperty('--size', value / 100);
    mark(stage, 'data-large', value > 100);
    put(this.shown, `${value}%`);
    try { localStorage.setItem('controller-size', value); } catch { /* Then it is for this visit. */ }
    // What was in the middle stays there.
    const [left, top] = [middle[0] * stage.scrollWidth - stage.clientWidth / 2, middle[1] * stage.scrollHeight - stage.clientHeight / 2];
    stage.scrollTo({left, top, behavior: 'instant'});
    this.sides.tell();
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
