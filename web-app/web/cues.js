// The same cue on the Playground controller and the Guide's demonstration.
import {h, mark, put, s} from './dom.js';

const icons = {restart: 'M2 6a6 6 0 1 1 0 4M2 2v4h4', back: 'M4 3v10M13 3 6 8l7 5Z', play: 'M5 3l8 5-8 5Z', pause: 'M5.5 3.5v9M10.5 3.5v9', next: 'M12 3v10M3 3l7 5-7 5Z'};
export const icon = name => s('svg', {viewBox: '0 0 16 16', 'aria-hidden': 'true', class: name}, s('path', {d: icons[name]}));

export function outline(controller, cue, entering = false, alternatives = []) {
  if (!controller) return;
  const controls = new Set(cue?.controls);
  const others = new Set(alternatives.flatMap(way => way.controls));
  for (const [id, part] of controller.parts) {
    const active = controls.has(id) || (id.endsWith('/edge') && controls.has(id.split('/')[0]));
    mark(part.node, 'data-enter', active && entering);
    mark(part.node, 'data-exit', !entering && (active ? 'taken' : others.has(id) && 'option'));
    if (!part.stick) continue;
    const vertical = active && cue.vertical;
    if (vertical && !part.vertical) {
      part.vertical = [0, 1].map(i => {
        const transform = 'rotate(' + (i * 180) + ') translate(0 ' + (-part.ring - 7) + ')';
        const arrow = s('path', {class:'deflect', transform, d:'M-10 4L0 -3L10 4'});
        part.node.append(arrow);
        return arrow;
      });
    }
    part.vertical?.forEach((arrow, i) => mark(arrow, 'display',
      vertical === 'both' || vertical === (i ? 'down' : 'up') ? null : 'none'));
    const show = active && cue.sticks;
    if (show && !part.direction) {
      const side = id === 'joystick' ? -1 : 1;
      part.direction = s('g', {class: 'direction', transform: 'scale(' + side * part.cap / 42 + ' ' + part.cap / 42 + ')'},
        s('circle', {r: 41}), s('path', {d: 'M-21 0H21M4 -17L21 0L4 17'}));
      part.node.append(part.direction);
    }
    if (part.direction) mark(part.direction, 'display', show ? null : 'none');
  }
}
export function destination(node, target) {
  mark(node, 'data-tone', target?.goal);
  put(node, target ? '→  ' + target.name : '');
}

// Use the physical control ID, never a binding's output, to name a button.
export function printed(art, id) {
  const face = art.buttons.find(button => button.id === id);
  return face?.name?.text ?? art.sticks[id.split('/')[0]]?.name;
}

const arrows = {dpad_north:'↑',dpad_east:'→',dpad_south:'↓',dpad_west:'←'};

// Both players consume the same typed, fully simulated routes. A collection
// of alternatives is only a preview. Only individual routes have an index.
export function exitGroups(ways, art, lesson = false) {
  const groups = new Map();
  ways.forEach((way, index) => {
    const {kind, controls, stack, goal, manual} = way;
    const [first, second] = controls;
    const label = id => arrows[id.split('/')[1]] ?? printed(art,id);
    const button = label(controls.at(-1));
    let family = '', title = way.how, key = button;
    if (kind === 'press') {
      family = lesson ? 'One button' : first.startsWith('dpad/') || first.startsWith('button_diamond/')
        ? 'Face buttons or D-pad' : 'Other buttons';
      title = 'Press ' + button;
    } else if (kind === 'lean') {
      family = 'Push the ' + (first === 'joystick' ? 'left' : 'right') + ' stick + button';
      title = family.replace('button',button);
    } else if (kind === 'click') {
      key = label(first) + ' + ' + label(second);
      title = 'Hold ' + label(first) + ', click ' + label(second);
      if (lesson) family = 'Menu button + stick click';
    }
    const id = JSON.stringify([kind, family || index, stack, goal, manual]);
    if (!groups.has(id)) groups.set(id,{family,items:[]});
    groups.get(id).items.push({index, key, cue:{...way,how:title}});
  });
  return [...groups.values()].map(({family,items}) => {
    if (lesson && items[0].cue.kind === 'press') {
      const order = id => id.startsWith('button_diamond/') ? 0 : id.startsWith('dpad/') ? 1 : 2;
      items.sort((a,b) => order(a.cue.controls[0]) - order(b.cue.controls[0]));
    }
    const {cue} = items[0];
    if (items.length === 1) return {items, cue, title:cue.how};
    const keys = items.map(i => i.key);
    const title = family === 'Other buttons' ? keys.slice(0,-1).join(', ') + ' or ' + keys.at(-1) : family;
    const controls = [...new Set(items.flatMap(i => i.cue.controls))];
    return {items, title, cue:{...cue, controls, how:title, output:null}};
  });
}

export function exitKey(item) {
  const key = h('button',{type:'button','aria-label':item.cue.how, 'aria-pressed':'false'},item.key);
  key.cue = item.cue;
  return key;
}
