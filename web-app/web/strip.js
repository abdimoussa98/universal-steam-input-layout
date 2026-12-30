// The bar of layers over the page: which one is up, how each is reached, and a click that goes there and stays.
import {h, mark, press, put} from './dom.js';

/** What sorts them, as the gestures to watch are sorted. Base stands by itself, after what all of them are for. */
const kinds = {base: 'Switch to', held: 'Hold', stateful: 'Modes'};

export class Strip {
  constructor(find, go) {
    Object.assign(this, {bar: find('chips'), go, buttons: []});
    const hints = find('hints');
    hints.addEventListener('click', () => press(hints, this.bar.classList.toggle('expanded')));
  }
  load(chips) {
    const button = ({goal}) => h('button', {type: 'button', 'data-goal': goal, 'data-tone': goal, onclick: () => this.go(goal)}, h('i', {class: 'dot'}), h('b'), h('span'));
    this.bar.replaceChildren(...Object.entries(kinds).map(([kind, title]) =>
      h('div', {class: 'kind', 'data-kind': kind, role: 'group', 'aria-label': kind === 'base' ? null : title}, h('em', {'aria-hidden': 'true'}, title), chips.filter(chip => chip.kind === kind).map(button))));
    this.buttons = [...this.bar.querySelectorAll('button')];
  }
  /** A layer is `at` the top, where it is lit, or on under another, where it has an outline, as the list of layers has it. */
  update(chips) {
    if (this.buttons.length !== chips.length) this.load(chips);
    for (const node of this.buttons) {
      const {name, how, kind, possible, at} = chips.find(chip => chip.goal === node.dataset.goal), active = at === 'top';
      put(node.children[1], name);
      put(node.children[2], how);
      mark(node, 'data-under', at === 'under');
      node.title = at === 'under' ? 'On, under another layer' : active && kind !== 'base' ? 'On until you click this again, or do its gesture' : `Does it for you and stays there: ${how}`;
      node.disabled = !possible;
      press(node, active);
    }
  }
}
