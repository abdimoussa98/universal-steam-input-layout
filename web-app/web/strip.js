// Render the groups and their stack state. Rust decides which gestures the layout supports.
import {h, mark, press, put} from './dom.js';

const kinds = {stateful: 'Stateful Layers', held: 'Held Layers'};
const centers = [['left', 'Caps Lock'], ['right', 'Middle Click']];

// The pad that owns the press stays authoritative even if the thumb moves.
export function centerBinding(surfaces) {
  return centers.filter(([side]) => surfaces[side + '_trackpad']?.capture === 'middle')
    .map(([, label]) => label).join(' + ');
}

class CenterClick {
  constructor(active, go) {
    this.active = active;
    this.binding = h('span', {class: 'center-binding'});
    active.append(this.binding);
    this.buttons = centers.map(([side, label]) => h('button', {
      type: 'button', 'data-center': side, 'aria-label': side + ' pad, ' + label,
      onclick: event => {
        this.last = event.currentTarget;
        go('middle-' + side);
      },
    }, h('b', {}, label)));
    this.pair = h('div', {class: 'center-choices', role: 'group', 'aria-label': 'Center Click'},
      h('span', {class: 'center-label'}, h('i', {class: 'dot'}), 'Center Click'), this.buttons);
    this.node = h('div', {class: 'center-slot', 'data-tone': 'middle'}, this.pair, active);
  }
  update(chip, view) {
    const held = chip.at !== 'off';
    if (held) put(this.binding, centerBinding(view.surfaces));
    mark(this.active, 'inert', !held);
    mark(this.pair, 'inert', held);
    this.buttons.forEach((button, index) => {
      button.disabled = held || !chip.possible || !chip.centers?.[index];
      mark(button, 'data-blocked', button.disabled && 'held');
    });
    if (this.focus && !view.busy) {
      const next = held ? this.active : this.last;
      if (document.activeElement === document.body || this.node.contains(document.activeElement)) {
        next?.focus({preventScroll: true});
      }
      this.focus = false;
    }
  }
}

export class Strip {
  constructor(find, go) {
    Object.assign(this, {bar: find('chips'), go, buttons: new Map()});
  }
  load(chips) {
    this.buttons.clear();
    this.center = null;
    const button = ({goal}) => {
      const node = h('button', {type: 'button', 'data-goal': goal, 'data-tone': goal, onclick: () => this.go(goal)}, h('i', {class: 'dot'}), h('b'));
      this.buttons.set(goal, node);
      if (goal === 'middle') {
        this.center = new CenterClick(node, this.go);
        return this.center.node;
      }
      return node;
    };
    this.bar.replaceChildren(...Object.entries(kinds).map(([kind, title]) => {
      const items = chips.filter(chip => chip.kind === kind).map(button);
      const rows = kind === 'held' && this.center
        ? [h('div', {class:'hold-row'}, items.slice(0, 5)), h('div', {class:'hold-row'}, items.slice(5))]
        : items;
      return h('div', {class: 'kind', 'data-kind': kind, role: 'group', 'aria-label': title},
        h('em', {'aria-hidden': 'true'}, title), rows);
    }));
  }
  update(view) {
    const {chips} = view;
    if (this.buttons.size !== chips.length || chips.some(chip => !this.buttons.has(chip.goal))) this.load(chips);
    for (const chip of chips) {
      const {goal, name, how, kind, possible, at} = chip;
      const node = this.buttons.get(goal);
      if (goal === 'middle') {
        const center = this.center;
        if (center.node.contains(document.activeElement) &&
            (view.busy || center.pair.inert !== (at !== 'off'))) center.focus = true;
        center.update(chip, view);
      }
      put(node.children[1], name);
      mark(node, 'data-under', at === 'under');
      node.title = goal === 'middle' && at !== 'off' && possible ? 'Release Center Click'
        : at === 'under' ? 'On, under another layer' : how;
      mark(node, 'data-blocked', !possible && at === 'off' && kind);
      node.disabled = !possible;
      press(node, at === 'top' || (kind === 'held' && at === 'under'));
    }
  }
}
