// "Watch a gesture": what there is to watch and, while one plays, the line it is at and the ways out of its layer.
import {h, mark, press, put, s} from './dom.js';

const icons = {back: 'M4 3v10M13 3 6 8l7 5Z', play: 'M5 3l8 5-8 5Z', pause: 'M5.5 3.5v9M10.5 3.5v9', next: 'M12 3v10M3 3l7 5-7 5Z'};
const icon = name => s('svg', {viewBox: '0 0 16 16', 'aria-hidden': 'true', class: name}, s('path', {d: icons[name]}));

export class Scenes {
  /** `act` does one of `play`, `pause`, `back`, `next` and `go_to`. */
  constructor(find, act) {
    this.card = find('scenes');
    this.rail = find('rail');
    this.told = find('scene');
    this.act = act;
    const button = (id, title, onclick, ...names) => h('button', {type: 'button', id, title, 'aria-label': title, onclick}, names.map(icon));
    this.back = button('scene-back', 'Back to the start of this line, then to the one before', () => act('back'), 'back');
    this.on = button('scene-play', 'Pause', () => this.scene.playing ? act('pause', !this.paused) : act('play', this.scene.index), 'play', 'pause');
    this.next = button('scene-next', 'Play the next line and stop at its end', () => act('next'), 'next');
    this.told.firstChild.append(this.back, this.on, this.next);
  }
  load(groups) {
    // The dot is the colour of the layer that the gesture is about.
    const button = ({index, name, how, tone}) => h('li', {}, h('button', {type: 'button', 'data-scene': index, 'data-tone': tone, title: how,
      onclick: () => this.act('play', index)}, tone && h('i', {class: 'dot'}), name));
    this.card.replaceChildren(...groups.map(({title, note, scenes}) =>
      h('section', {}, h('h3', {}, title, h('span', {}, note)), h('ul', {}, scenes.map(button)))));
    this.buttons = [...this.card.querySelectorAll('button')];
  }
  update({scene, epoch, paused}, controller) {
    Object.assign(this, {scene, paused});
    for (const node of this.buttons) press(node, scene?.playing && scene.index === Number(node.dataset.scene));
    mark(this.rail, 'data-scene', Boolean(scene));
    // A hand on the controller takes its place, but not its room: what is pressed must not move from under the finger.
    if (scene || epoch !== this.epoch) mark(this.told, 'hidden', !scene);
    this.epoch = epoch;
    this.outline(scene, controller);
    if (scene) this.tell(scene);
  }
  /** Which line it is at, and once it is over all of them in one. */
  tell({at, beats, exits, taken, open, index, name}) {
    const [, steps, room, line, out] = this.told.children, beat = beats[at], leaving = beat?.part === 'leave';
    if (this.shown !== `${index} ${name}`) {
      this.shown = `${index} ${name}`;
      steps.replaceChildren(...beats.map(({act}, i) => h('li', {}, h('button', {type: 'button', title: act, 'aria-label': `Line ${i + 1}: ${act}`,
        onclick: () => this.act('go_to', i)}, h('b', {}, i + 1)))));
      // As much room from the start as the longest line takes, so that nothing under them moves as they change.
      room.replaceChildren(...beats.map(({act, result}) => h('p', {}, h('b', {}, act), ' ', h('span', {}, result))));
      out.lastElementChild.replaceChildren(...exits.map(({how}) => h('li', {}, how)));
    }
    beats.forEach(({part}, i) => {
      mark(steps.children[i], 'data-part', part);
      mark(steps.children[i], 'aria-current', i === at && 'step');
      mark(steps.children[i], 'data-done', i < at);
    });
    this.walk();
    put(line.children[0], beat?.act ?? 'That was it');
    put(line.children[1], beat?.result ?? beats.map(({act}) => act).join(' › '));
    mark(line, 'data-over', !beat);
    mark(out, 'data-shown', exits.length > 0 && (open || leaving));
    mark(out, 'data-open', open);
    [...out.lastElementChild.children].forEach((node, i) => mark(node, 'data-taken', open && leaving && i === taken));
  }
  /** Back, on and next: what each of them can do now. */
  walk() {
    const {playing, begun} = this.scene, goes = playing && !this.paused, title = goes ? 'Pause' : playing ? 'Play' : 'Play it again';
    this.back.disabled = !begun;
    this.next.disabled = !playing;
    mark(this.on, 'data-goes', goes);
    mark(this.on, 'title', title);
    mark(this.on, 'aria-label', title);
  }
  /** Red round everything that would end the layer now, and more so round what the hand is about to use. */
  outline(scene, controller) {
    const ways = new Map(), leaving = scene?.beats[scene.at]?.part === 'leave';
    for (const [i, {controls}] of (scene?.open ? scene.exits : []).entries()) {
      const taken = leaving && i === scene.taken;
      for (const control of controls) if (taken || !ways.has(control)) ways.set(control, taken ? 'taken' : 'open');
    }
    for (const [id, {node}] of controller.parts) mark(node, 'data-exit', ways.get(id));
  }
}
