// Render the groups and their stack state. Rust decides which gestures the layout supports.
import {h, mark, press, put} from './dom.js';

const kinds = {stateful: 'Stateful Layers', held: 'Held Layers'};

export class Strip {
  constructor(find, go) {
    Object.assign(this, {bar: find('chips'), go, buttons: new Map()});
  }
  load(chips) {
    this.buttons.clear();
    const button = ({goal}) => {
      const node = h('button', {type: 'button', 'data-goal': goal, 'data-tone': goal, onclick: () => this.go(goal)}, h('i', {class: 'dot'}), h('b'));
      this.buttons.set(goal, node);
      return node;
    };
    this.bar.replaceChildren(...Object.entries(kinds).map(([kind, title]) =>
      h('div', {class: 'kind', 'data-kind': kind, role: 'group', 'aria-label': title},
        h('em', {'aria-hidden': 'true'}, title), chips.filter(chip => chip.kind === kind).map(button))));
  }
  update(chips) {
    if (this.buttons.size !== chips.length || chips.some(chip => !this.buttons.has(chip.goal))) this.load(chips);
    for (const {goal, name, how, kind, possible, at} of chips) {
      const node = this.buttons.get(goal);
      put(node.children[1], name);
      mark(node, 'data-under', at === 'under');
      node.title = at === 'under' ? 'On, under another layer' : how;
      mark(node, 'data-blocked', !possible && at === 'off' && kind);
      node.disabled = !possible;
      press(node, at === 'top' || (kind === 'held' && at === 'under'));
    }
  }
}
