// The same cue on the Playground controller and the Guide's demonstration.
import {mark, s} from './dom.js';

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
  if (node.textContent === (target?.name ?? '')) return;
  node.replaceChildren();
  if (target) node.append(s('svg', {class:'way-arrow', viewBox:'0 0 20 20', 'aria-hidden':'true'},
    s('path', {d:'M2.5 10H17M11 4l6 6-6 6'})), target.name);
}

// Use the physical control ID, never a binding's output, to name a button.
export function printed(art, id) {
  const face = art.buttons.find(button => button.id === id);
  return face?.name?.text ?? art.sticks[id.split('/')[0]]?.name;
}

const arrows = {dpad_north:'↑',dpad_east:'→',dpad_south:'↓',dpad_west:'←'};

// Both players consume the same typed, fully simulated routes. A collection
// of alternatives is only a preview. Only individual routes have an index.
const order = ['sticks','vertical','lean','click','press','hold','release'];
const cluster = id => /^(button_diamond|dpad)\//.test(id);
const byFace = id => id.startsWith('button_diamond/') ? 0 : cluster(id) ? 1 : 2;

export function exitGroups(ways, art) {
  const groups = new Map();
  const label = id => arrows[id.split('/')[1]] ?? printed(art,id);
  ways.forEach((way,index) => {
    const {kind, controls, stack, goal, manual} = way;
    const [first, second] = controls;
    let family = index, how = way.how, key = label(controls.at(-1));
    if (kind === 'press') {
      family = cluster(first) ? 'cluster' : 'other';
      how = 'Press ' + key;
    } else if (kind === 'lean') {
      family = first === 'joystick' ? 'Left stick out' : 'Right stick out';
      how = family + ' + ' + key;
    } else if (kind === 'click') {
      family = 'pair';
      key = label(first) + ' + ' + label(second);
      how = 'Hold ' + label(first) + ', click ' + label(second);
    } else if (kind === 'release') how = 'Release ' + key;
    const id = JSON.stringify([kind, family, stack, goal, manual]);
    if (!groups.has(id)) groups.set(id,{family,items:[]});
    groups.get(id).items.push({index, key, cue:{...way,how}});
  });
  return [...groups.values()].map(({family,items}) => {
    const first = items[0].cue;
    if (items.length === 1) return {items, cue:first};
    const rank = i => byFace(i.cue.controls.at(-1));
    items.sort((a,b) => rank(a) - rank(b));
    const controls = [...new Set(items.flatMap(i => i.cue.controls))];
    const cue = {...first, controls, output:null};
    const prefix = first.kind === 'lean' ? family : '';
    if (family === 'pair' && items.length === 4) {
      const names = position => [...new Set(items.map(i => label(i.cue.controls[position])))].join(' or ');
      cue.how = 'Hold ' + names(0) + ', click ' + names(1);
      return {items, cue, pair:[names(0),names(1)]};
    }
    const full = items.length === 8 && items.every(i => cluster(i.cue.controls.at(-1)));
    const keys = full ? ['Face buttons','D-pad'] : items.map(i => i.key);
    cue.how = (prefix ? prefix + ' + ' : '') + keys.join(' or ');
    return {items, cue, prefix, keys};
  }).sort((a,b) => order.indexOf(a.cue.kind) - order.indexOf(b.cue.kind) ||
    (a.cue.kind === 'press' ? byFace(a.cue.controls[0]) - byFace(b.cue.controls[0]) : 0));
}
