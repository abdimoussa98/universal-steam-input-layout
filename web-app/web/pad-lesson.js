// The Guide draws seekable illustrations and lets a visitor try each one. Direct
// input goes to a private copy of the layout, never to the Playground's hands.
import {h, mark, press, put, s} from './dom.js';
import {ways, wayOf} from './art.js';
import {PadMap, ease} from './pad-map.js';

const titles = {
  center: 'Center', overlap: 'Overlap', edge: 'Edge', swipe: 'Swipe',
  mouse: 'Mouse', scroll: 'Circular Scroll', intent: 'Connected',
};
const presses = ['center', 'overlap', 'edge'];
const sides = ['left', 'right'];
const center = right => right ? 'Middle Click' : 'Caps Lock';
const idle = {touching: false, click: false, x: 0, y: 0};
const lifted = 'Thumb lifted. The next press can select a new layer.';

function copy(right, topic) {
  const side = right ? 'right' : 'left';
  switch (topic) {
    case 'center': return ['Press the center', `On the ${side} pad, Center Click sends ${center(right)}. Moving to an edge keeps the same output.`];
    case 'overlap': return ['The center wins the overlap', 'When your thumb covers both regions, the center takes priority. Dragging out after the press keeps Center Click active.'];
    case 'edge': return ['Start on an edge', right
      ? 'Press Forward, then slide through the center to Back. The pad stays on Mouse Buttons until you lift.'
      : 'Press the right arrow, then slide to the left arrow. Crossing the center sends no Caps Lock.'];
    case 'swipe': return ['Swipe toward a label', 'Move 15% of the pad width to trigger the first direction. Reversing your swipe won’t change the key. Lift to start again.'];
    case 'mouse': return ['Move the mouse', 'Slide your thumb without pressing. The ring follows your thumb while the pad moves the pointer.'];
    case 'scroll': return ['Start Circular Scroll', 'Tap anywhere and lift. Within 150 ms, touch and hold the top or bottom, then trace a circle. A second touch in the middle won’t start scrolling.'];
    case 'intent': return ['Rest to see clicks', 'Rest for 180 ms to preview clicks. Input stays immediate. Movement depends on distance and speed. A press or swipe takes priority.'];
  }
}

// A frame is a pure function of the scrubber position, including when seeking backwards.
function pressFrame(t, topic, pad) {
  if (t >= 4400) return [idle, lifted];
  const edge = topic === 'edge', overlap = topic === 'overlap';
  const start = edge ? .895 : overlap ? Math.sqrt(((pad.inner + pad.outer) / 2) ** 2 - .29 ** 2) : .04;
  const f = ease((t - 1560) / 1780);
  const x = start + ((edge ? -.895 : .90) - start) * f;
  const y = edge ? -.18 * x : overlap ? -.29 : -.40 + .37 * f;
  const click = t >= 780 && t < 3690;
  const capture = t < 780 ? null : edge ? 'edge' : 'middle';
  let note = 'Press the diagram or play the example.';
  if (overlap) note = 'The thumb ring overlaps both regions.';
  if (edge) note = 'Press outside the center circle.';
  if (click && edge) note = Math.hypot(x, y) <= pad.outer ? 'Neutral center. No button is down.' : 'Only the current direction is pressed.';
  if (click && !edge) note = t < 2750 ? 'Center Click takes over the whole pad.' : 'The output stays the same at the edge.';
  if (capture && !click) note = 'Pressure released. Lift to clear the held layer.';
  return [{x, y, touching: true, overlay: 'click', click, capture}, note];
}
function scrollFrame(t, option) {
  if (t < 700) return [{x: .12, y: -.12, touching: true, overlay: 'touch'}, 'Tap and lift to open the second-touch window.'];
  if (t < 2070) return [idle, 'Both ends are ready. Hold either one.', {progress: (t - 700) / 1600}];
  if (t >= 6060) return [idle, 'Thumb lifted. The scroll layer is clear.'];
  if (option === 2) return [{x: .12, y: -.12, touching: true, overlay: 'touch'}, 'A second touch in the middle stays in mouse mode.'];
  const angle = Math.PI * (2.1 * ease((t - 2600) / 2700) - .6 * ease((t - 5300) / 700) + option);
  return [{touching: true, circling: true, x: .72 * Math.sin(angle), y: -.72 * Math.cos(angle),
    wheel: t < 2600 ? 0 : t > 5300 ? -1 : 1},
  t > 5300 ? 'Reverse to change the scroll direction.' : 'Follow the dotted circle to scroll.'];
}
function frame(t, topic, option, pad) {
  if (presses.includes(topic)) return pressFrame(t, topic, pad);
  if (topic === 'scroll') return scrollFrame(t, option);
  if (t >= 4400) return [idle, lifted];
  const a = (start, duration) => ease((t - start) / duration);
  const contact = {x: 0, y: 0, touching: true, overlay: 'touch'};
  if (topic === 'swipe') {
    const r = .755 * a(550, 1300) - 1.275 * a(2390, 1420);
    [contact.x, contact.y] = ways[option].map(n => n * r);
    if (r >= .30 || t >= 1850) contact.swiped = option;
    return [contact, contact.swiped == null ? 'Drag from the center toward any label.' : pad.swipe[option].text + ' stays active until you lift.'];
  }
  if (topic === 'mouse') {
    contact.x = -.54 + 1.15 * a(300, 1950) - .95 * a(2250, 1840);
    contact.y = .48 * Math.cos(2 * Math.PI * a(300, 3880));
    return [contact, 'Drag anywhere on the pad to try it.'];
  }
  contact.y = -.38;
  contact.x = .05 + (option ? .24 * a(1400, 200) : .17 * a(1300, 1060));
  contact.overlay = t < 540 ? null : 'click';
  if (t < 540) return [contact, 'Rest your thumb. This demo slows down the wait.'];
  if (option && contact.x >= .19) return [{...contact, overlay: 'touch'}, 'The touch view stays open when you pause.'];
  if (!option && t >= 2830) return [{...contact, capture: 'middle', click: t < 3820},
    t < 3820 ? 'A press locks the center.' : 'Lift to clear the layer.'];
  return [contact, 'The click map stays open while you aim slowly.'];
}

function readings(p, right, pad) {
  if (p.circling) return ['Circular Scroll', p.wheel ? pad.circle[p.wheel > 0 ? 0 : 1].cap : 'None', 'circle'];
  if (p.swiped != null) return ['None', pad.swipe[p.swiped].text];
  if (p.capture === 'middle') return ['Center Click', p.click ? center(right) : 'None', 'middle'];
  if (p.capture === 'edge') {
    const key = Math.hypot(p.x, p.y) > pad.outer && pad.ring[wayOf(p.x, p.y)];
    const output = key && (key.kind === 'wheel' ? key.cap : key.text);
    return [right ? 'Mouse Buttons' : 'Arrow Keys', p.click ? output || 'Neutral' : 'None', right ? 'mouse' : 'arrow'];
  }
  return ['None', p.touching && right && p.overlay === 'touch' ? 'Mouse' : 'None'];
}

export class PadLesson {
  constructor(find, app) {
    this.app = app;
    this.node = find('pad-lesson');
    this.unavailable = find('no-pads');
    this.reference = find('pad-link');
    this.el = id => find('lesson-' + id);
    this.diagram = this.el('diagram');
    this.bar = this.el('bar');
    this.play = this.el('play');
    this.topic = 'center';
    this.right = false;
    for (const side of sides) this.el(side).onclick = () => {
      this.right = side === 'right';
      this.selectPad();
    };
    this.el('reset').onclick = () => this.reset();
    this.play.onclick = () => this.toggle();
    this.bar.oninput = () => {
      this.stop();
      this.draw(this.bar.valueAsNumber);
    };
    this.diagram.onpointerdown = event => {
      if (event.button !== 0 || this.pointer != null) return;
      event.preventDefault();
      if (!this.manual) {
        this.reset();
        this.manual = true;
        this.start = performance.now();
      }
      this.pointer = event.pointerId;
      this.diagram.setPointerCapture(this.pointer);
      this.move(event);
    };
    this.diagram.onpointermove = event => this.move(event);
    this.diagram.onpointerup = this.diagram.onlostpointercapture = this.diagram.onpointercancel = event => {
      if (event.pointerId !== this.pointer) return;
      this.pointer = null;
      if (event.type !== 'pointerup') this.reset();
      else this.sample([]);
    };
  }
  load(pads, shapes) {
    this.stop();
    this.pads = pads;
    this.shapes = shapes;
    const supported = sides.every(side => pads[side + '_trackpad']?.centre && shapes[side + '_trackpad']);
    this.node.hidden = this.reference.hidden = !supported;
    this.unavailable.hidden = supported;
    if (supported) this.selectPad();
  }
  selectPad() {
    this.stop();
    const side = this.right ? 'right' : 'left', source = side + '_trackpad';
    for (const [i, name] of sides.entries()) {
      press(this.el(name), name === side);
      mark(this.el('pair').children[i], 'data-current', name === side);
    }
    this.pad = this.pads[source];
    const shape = this.shapes[source], corner = shape.corner * 200 / shape.size[0];
    this.local = s('g', {'data-lesson-pad': source, transform: 'rotate(' + shape.angle + ')'},
      s('rect', {class: 'face', x: -100, y: -100, width: 200, height: 200, rx: corner}));
    this.diagram.replaceChildren(this.local);
    mark(this.diagram, 'aria-label', 'Interactive ' + side + ' trackpad');
    this.map = new PadMap(this.local, [100, 100], corner);
    const topics = [...presses, ...(this.right ? ['mouse', 'scroll'] : ['swipe']), 'intent'];
    this.el('topics').replaceChildren(...topics.map(topic =>
      h('button', {onclick: () => this.select(topic), 'data-topic': topic}, titles[topic])));
    this.select(topics.includes(this.topic) ? this.topic : 'center');
  }
  select(topic) {
    this.topic = topic;
    for (const button of this.el('topics').children) press(button, button.dataset.topic === topic);
    const [title, description] = copy(this.right, topic);
    put(this.el('title'), title);
    put(this.el('desc'), description);
    const choices = {scroll: ['Top', 'Bottom', 'Middle'], intent: ['Rest', 'Move quickly'],
      swipe: this.pad.swipe.map(key => key?.text)}[topic] || [];
    const extra = this.el('extra');
    extra.hidden = !choices.length;
    extra.replaceChildren(...choices.map((name, i) => h('button', {onclick: () => this.choose(i)}, name)));
    this.bar.max = topic === 'scroll' ? 6800 : 5000;
    this.choose(0);
  }
  choose(option) {
    this.option = option;
    [...this.el('extra').children].forEach((button, i) => press(button, i === option));
    this.reset();
  }
  paint(contact, note, timer = null) {
    this.map.paint(this.pad, contact, 'both', timer);
    const [layer, output, tone] = readings(contact, this.right, this.pad);
    put(this.el('layer'), layer);
    mark(this.el('layer'), 'data-tone', tone);
    put(this.el('output'), output);
    put(this.el('note'), note);
  }
  move(event) {
    if (this.pointer !== event.pointerId) return;
    const xy = new DOMPoint(event.clientX, event.clientY).matrixTransform(this.local.getScreenCTM().inverse());
    this.sample([xy.x, xy.y].map(n => Math.max(-1, Math.min(1, n / 100))));
  }
  sample(at) {
    cancelAnimationFrame(this.animation);
    const pressing = presses.includes(this.topic);
    const elapsed = Math.round(performance.now() - this.start);
    const {contact, progress, wheel} = JSON.parse(this.app.pad_example(this.right, elapsed, at, pressing));
    const gate = this.topic === 'scroll' && progress != null;
    contact.wheel = wheel;
    if (this.topic !== 'intent') contact.overlay = pressing ? 'click' : 'touch';
    let note = 'Lift to finish the gesture.';
    if (contact.capture) note = 'Keep dragging to test the locked layer.';
    if (contact.swiped != null) note = this.pad.swipe[contact.swiped].text + ' stays active until lift.';
    if (contact.circling) note = 'Trace the dotted circle.';
    if (!at.length) note = gate ? 'Hold either end now.' : 'Thumb lifted. Try again or play the example.';
    this.paint(contact, note, gate ? {progress} : null);
    // An outer click may need one more layout tick before its held layer is applied.
    const pending = pressing ? !contact.capture : this.topic === 'intent' && !contact.overlay && contact.swiped == null;
    if (gate || (at.length && pending)) {
      this.animation = requestAnimationFrame(() => this.sample(at));
    }
    if (!at.length && !gate) this.app.reset_pad_example();
  }
  stop() {
    this.playing = this.manual = false;
    if (this.pointer != null && this.diagram.hasPointerCapture(this.pointer)) {
      this.diagram.releasePointerCapture(this.pointer);
    }
    this.pointer = null;
    cancelAnimationFrame(this.animation);
    this.app.reset_pad_example();
  }
  reset() {
    this.stop();
    if (!this.node.hidden) this.draw(0);
  }
  draw(elapsed) {
    this.elapsed = elapsed;
    this.paint(...frame(elapsed, this.topic, this.option, this.pad));
    this.bar.value = elapsed;
    put(this.el('time'), (elapsed / 1000).toFixed(1) + ' / ' + (this.bar.max / 1000).toFixed(1) + ' s');
    this.player();
  }
  player() {
    const start = presses.includes(this.topic) ? 'Play press' : 'Play demo';
    const word = this.playing ? 'Pause' : this.elapsed >= +this.bar.max ? 'Replay' : this.elapsed ? 'Resume' : start;
    put(this.play.lastElementChild, word);
    mark(this.play.querySelector('path'), 'd', this.playing ? 'M5 5h5v14H5zM14 5h5v14h-5z' : 'M6 4l13 8L6 20Z');
  }
  toggle() {
    if (this.playing) {
      this.stop();
      this.player();
      return;
    }
    if (this.manual || this.elapsed >= +this.bar.max) this.reset();
    this.playing = true;
    const start = performance.now() - this.elapsed;
    const tick = now => {
      const t = Math.max(0, Math.min(+this.bar.max, now - start));
      this.playing = t < +this.bar.max;
      this.draw(t);
      if (this.playing) this.animation = requestAnimationFrame(tick);
    };
    this.animation = requestAnimationFrame(tick);
    this.player();
  }
}
