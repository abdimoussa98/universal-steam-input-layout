// "Watch a gesture": what there is to watch and, while one plays, the line it is at and the ways out of its layer.
import {h, mark, press, put} from './dom.js';

export class Scenes {
  constructor(find, play) {
    this.card = find('scenes');
    this.rail = find('rail');
    this.told = find('scene');
    this.play = play;
  }
  load(groups) {
    // The dot is the colour of the layer that the gesture is about.
    const button = ({index, name, how, tone}) => h('li', {}, h('button', {type: 'button', 'data-scene': index, 'data-tone': tone, title: how,
      onclick: () => this.play(index)}, tone && h('i', {class: 'dot'}), name));
    this.card.replaceChildren(...groups.map(({title, note, scenes}) =>
      h('section', {}, h('h3', {}, title, h('span', {}, note)), h('ul', {}, scenes.map(button)))));
    this.buttons = [...this.card.querySelectorAll('button')];
  }
  update({scene, epoch}, controller) {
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
    const [steps, room, line, out] = this.told.children, beat = beats[at], leaving = beat?.part === 'leave';
    if (this.shown !== `${index} ${name}`) {
      this.shown = `${index} ${name}`;
      steps.replaceChildren(...beats.map((_, i) => h('li', {}, i + 1)));
      // As much room from the start as the longest line takes, so that nothing under them moves as they change.
      room.replaceChildren(...beats.map(({act, result}) => h('p', {}, h('b', {}, act), ' ', h('span', {}, result))));
      out.lastElementChild.replaceChildren(...exits.map(({how}) => h('li', {}, how)));
    }
    beats.forEach(({part}, i) => {
      mark(steps.children[i], 'data-part', part);
      mark(steps.children[i], 'aria-current', i === at && 'step');
      mark(steps.children[i], 'data-done', i < at);
    });
    put(line.children[0], beat?.act ?? 'That was it');
    put(line.children[1], beat?.result ?? beats.map(({act}) => act).join(' › '));
    mark(line, 'data-over', !beat);
    mark(out, 'data-shown', exits.length > 0 && (open || leaving));
    mark(out, 'data-open', open);
    [...out.lastElementChild.children].forEach((node, i) => mark(node, 'data-taken', open && leaving && i === taken));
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
