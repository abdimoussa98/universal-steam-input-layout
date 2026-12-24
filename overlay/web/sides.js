// How the drawing sits on a small screen: all of it, or on a phone held upright one side at a time.
import {glide, mark, press, put} from './dom.js';

export class Sides {
  constructor(find) {
    this.stage = find('stage');
    this.title = find('rail-title');
    this.buttons = [...find('sides').children];
    this.at = 0;
    this.buttons.forEach((button, i) => button.addEventListener('click', () => this.go(i)));
    this.stage.addEventListener('scroll', () => this.tell(), {passive: true});
  }
  /** What the style sheet has room for here: see `Controller`. */
  get form() { return getComputedStyle(this.stage).getPropertyValue('--form').trim(); }
  get spare() { return this.stage.scrollWidth - this.stage.clientWidth; }
  /** Another controller is up, with its own places to stop. It starts on the side the last one was on. */
  load({stops}) {
    this.buttons.forEach((button, i) => mark(button, 'hidden', !stops[i]));
    this.stage.scrollTo({left: stops[this.at] ? this.spare * this.at / 2 : 0, behavior: 'instant'});
    this.tell();
  }
  /** Left, middle or right: 0, 1 or 2. */
  go(side) {
    this.stage.scrollTo({left: this.spare * side / 2, behavior: glide()});
  }
  tell() {
    if (this.spare > 1) this.at = Math.round(2 * this.stage.scrollLeft / this.spare);
    this.buttons.forEach((button, i) => press(button, i === this.at));
  }
  /** Something is about to play on the drawing: bring it into view if most of it is off the screen. */
  look() {
    const {top, bottom, height} = this.stage.getBoundingClientRect(), seen = Math.min(bottom, innerHeight) - Math.max(top, 0);
    if (seen < Math.min(height, innerHeight) * 0.8) this.title.scrollIntoView({block: 'start', behavior: glide()});
  }
  /** Go where a gesture that plays by itself is pressing, if none of it is on the side that is up. */
  follow(view) {
    if (view.recipe === null || this.spare <= 1) return void (this.led = null);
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
