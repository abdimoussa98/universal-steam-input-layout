// One control on every layer, and every way to press one key. Both read the same labels the drawing uses.
import {wayNames} from './art.js';
import {h, put} from './dom.js';
import {same} from './paint.js';

const arrows = ['↑', '→', '↓', '←'];
const list = ways => ways.every((does, i) => does?.cap === arrows[i]) ? 'arrow keys'
  : ways.map((does, i) => does && `${arrows[i]} ${does.cap}`).filter(Boolean).join('   ');
/** What a control does in one layer, as short text. */
function describe(labels, id) {
  const [source, input] = id.split('/');
  if (labels.buttons[id]) {
    const {tap, hold, full} = labels.buttons[id];
    return [tap && tap.text + (full ? ' (full pull)' : ''), hold && `hold ${hold.text}`].filter(Boolean).join(', ');
  }
  if (labels.sticks[source]) {
    const {ways, whole} = labels.sticks[source];
    return whole?.text ?? (same(ways) ? ways[0].text : list(ways));
  }
  const pad = labels.pads[source];
  if (!pad) return '';
  if (input !== 'press') return [pad.touch?.text, pad.circle && 'circle to scroll', list(pad.swipe) && `swipe ${list(pad.swipe)}`].filter(Boolean).join(', ');
  const all = [pad.centre, ...pad.ring];
  if (same(all)) return all[0].text;
  return [pad.centre && `• ${pad.centre.cap}`, list(pad.ring)].filter(Boolean).join('   ');
}
/** Every place in one layer that sends an output, in words. */
function places(labels, id, title) {
  const found = [], is = does => does?.id === id;
  for (const [control, {tap, hold}] of Object.entries(labels.buttons)) {
    if (is(tap)) found.push({control, text: title(control)});
    if (is(hold)) found.push({control, text: `hold ${title(control)}`});
  }
  for (const [source, stick] of Object.entries(labels.sticks)) {
    stick.ways.forEach((does, i) => is(does) && found.push({control: source, text: `${title(source)} ${wayNames[i]}`}));
    if (is(stick.whole)) found.push({control: source, text: title(source)});
  }
  for (const [source, pad] of Object.entries(labels.pads)) {
    pad.swipe.forEach((does, i) => is(does) && found.push({control: source, text: `swipe ${title(source).toLowerCase()} ${wayNames[i]}`}));
    if (is(pad.centre)) found.push({control: `${source}/press`, text: `press ${title(source).toLowerCase()} middle`});
    pad.ring.forEach((does, i) => is(does) && found.push({control: `${source}/press`, text: `press ${title(source).toLowerCase()} ${wayNames[i]}`}));
  }
  return found;
}
export class Lookup {
  constructor(find, app) {
    this.app = app;
    this.title = find('lookup-title');
    this.note = find('lookup-note');
    this.modifier = find('wasd-link');
    this.table = find('lookup');
    this.layers = new Map();
    this.reset();
  }
  reset(controller) {
    this.controller = controller;
    this.drawn = '';
    this.subject = {control: 'button_diamond/button_y'};
  }
  /** Another layout: everything read so far is about the old one. */
  forget(controller) {
    this.controller = controller;
    this.layers.clear();
    if (this.subject.control && !controller.parts.has(this.subject.control)) this.reset(controller);
    this.drawn = '';
  }
  /** Read one more layer, a little at a time so a frame is never late. Returns whether there was one. */
  read(chips) {
    const next = chips.find(chip => !this.layers.has(chip.goal));
    if (!next) return false;
    const labels = this.app.layer_labels(next.goal);
    this.layers.set(next.goal, labels ? JSON.parse(labels) : null);
    return true;
  }
  /** The first layer that sends this output: the colour its key wears. */
  layerOf(id) {
    for (const [goal, labels] of this.layers) if (labels && places(labels, id, c => c).length) return goal;
    return null;
  }
  show(subject) {
    this.subject = subject;
    this.draw();
  }
  draw(chips = this.chips, slot = this.slot) {
    this.slot = slot;
    this.chips = chips;
    const drawn = `${JSON.stringify(this.subject)} ${this.layers.size} ${slot?.edge} ${slot?.inherited}`;
    if (!chips || drawn === this.drawn) return;
    this.drawn = drawn;
    const {control, output} = this.subject;
    this.modifier.hidden = !slot?.edge || (control !== 'joystick' && control !== 'joystick/click');
    put(this.modifier, slot?.inherited ? 'WASD Modifier (empty, inherited from Base)' : 'WASD Modifier (empty)');
    const title = id => this.controller.parts.get(id)?.title ?? id;
    const press = control?.endsWith('/press') ? ', pressed' : this.controller.art.pads[control] ? ', touched' : '';
    put(this.title, output ? `Ways to press ${output.text}` : title(control) + press);
    put(this.note, output || !this.modifier.hidden ? '' : 'on every layer');
    const base = this.layers.get('base'), plain = control && base ? describe(base, control) : '';
    const lines = chips.map(chip => {
      const labels = this.layers.get(chip.goal);
      const text = !labels ? '' : output ? places(labels, output.id, title).map(p => p.text).join(', ') : describe(labels, control);
      return {chip, text, same: chip.goal !== 'base' && !output && text === plain};
    });
    this.table.replaceChildren(...lines.map(({chip, text, same}) => h('tr', {'data-tone': chip.goal, class: same || !text ? 'same' : ''},
      h('th', {scope: 'row'}, h('i', {class: 'dot'}), chip.name), h('td', {}, same && text.length > 12 ? 'as on Base' : text || (this.layers.has(chip.goal) ? '—' : '…')))));
  }
}
