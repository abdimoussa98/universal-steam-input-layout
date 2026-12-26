// The chosen sensitivity, written into a layout file. Every value is found by the names Steam shows, never by where it was in
// another release, and only the value itself is replaced, so that all the rest of the file stays as it was, to the letter.

import {within} from './sensitivity.js';

const TOKEN = /"((?:[^"\\]|\\.)*)"|[{}]/g;
export const RAMPS = ['Turning Ramp Up 0', 'Turning Ramp Up 1'];
/** The layers of a held bumper or trigger outside Gyro, where the stick is a share of Base's. In Gyro it has none of its own. */
const MODIFIER = /^[LR][12]: Modifier [01]$/;

/** A VDF as nested lists of what each name has, with where in the text each value stands. */
function read(text) {
  const root = [], open = [root];
  let key = null;
  for (const {0: token, 1: string, index} of text.matchAll(TOKEN)) {
    if (token === '}') {
      if (key !== null || open.length === 1) throw new Error('it is not a whole file');
      open.pop();
    } else if (key === null) {
      if (token === '{') throw new Error('it is not a whole file');
      key = string;
    } else {
      const node = token === '{' ? {key, all: []} : {key, value: string, at: [index + 1, index + 1 + string.length]};
      open.at(-1).push(node);
      if (node.all) open.push(node.all);
      key = null;
    }
  }
  if (open.length !== 1 || key !== null) throw new Error('it is not a whole file');
  return root;
}
/** The only one of these that is so. None, or two, means the file isn't laid out as this page knows it. */
function only(nodes, what, is) {
  const found = nodes.filter(is);
  if (found.length !== 1) throw new Error(`it has ${found.length ? 'more than one' : 'no'} ${what}`);
  return found[0];
}
const named = (nodes, name, what = name) => only(nodes, what, node => node.key === name);
const block = (nodes, name) => {
  const node = named(nodes, name);
  if (!node.all) throw new Error(`its ${name} is empty`);
  return node.all;
};
const has = (nodes, name, value) => nodes.some(node => node.key === name && node.value === value);

/** Where a file keeps its title and each number: Base's gyro and stick, the stick of the two layers that turn faster, and of
 *  the modifiers, as far as they have one. */
export function places(text) {
  const root = block(read(text), 'controller_mappings'), title = named(root, 'title');
  /** The settings of what this layer does with a stick or the gyro. */
  const settings = (list, title, source) => {
    const layer = only(block(root, list), `layer called ${title}`, node => node.all && has(node.all, 'title', title));
    const preset = only(root, `preset for ${title}`, node => node.key === 'preset' && node.all && has(node.all, 'name', layer.key));
    const bound = only(block(preset.all, 'group_source_bindings'), `${source} in ${title}`, node => node.value === `${source} active`);
    const group = only(root, `group ${bound.key}`, node => node.key === 'group' && node.all && has(node.all, 'id', bound.key));
    return block(group.all, 'settings');
  };
  const setting = (list, title, source, name) => {
    const place = named(settings(list, title, source), name, `${name} in ${title}`);
    if (!/^\d+$/.test(place.value)) throw new Error(`its ${name} in ${title} is no number`);
    return place;
  };
  const gyro = name => setting('actions', 'Base', 'gyro', name);
  const stick = (list, title) => setting(list, title, 'right_joystick', 'sensitivity');
  const held = block(root, 'action_layers').flatMap(({all = []}) => all.filter(({key, value}) => key === 'title' && MODIFIER.test(value)).map(({value}) => value))
    .filter(title => settings('action_layers', title, 'right_joystick').some(({key}) => key === 'sensitivity'));
  return {title, rws: gyro('gyro_natural_sensitivity'), dots: gyro('flickstick_rotation_sensitivity'),
    zone: gyro('gyro_precision_speed'), stick: [stick('actions', 'Base'), ...RAMPS.map(title => stick('action_layers', title))],
    held: held.map(title => stick('action_layers', title))};
}
/** What the visitor typed, as a title and a file name can both have it: words, with nothing that ends a VDF value or that a system forbids in a name. */
export const suffixFrom = typed => typed.normalize('NFC').replace(/[^\p{L}\p{M}\p{N}._-]+/gu, ' ').replace(/^[^\p{L}\p{N}]+|[^\p{L}\p{M}\p{N}]+$/gu, '');
/** What a title and a file's name get at their end: the changed numbers, and after them the visitor's own suffix where there is one. */
export const inTitle = ({named: words, suffix}) => [...words.map(([name, value]) => `${name} ${value}`), ...(suffix ? [suffix] : [])].map(part => ` :: ${part}`).join('');
export const inName = ({named: words, suffix}) => [...words.map(([name, value]) => `${name}-${value}`), ...(suffix ? [suffix.replaceAll(' ', '-')] : [])].map(part => `_${part}`).join('');
/** The same file with these values, and a title of its own, by which Steam lists it. */
export function written(text, values) {
  const {rws, dots, zone, stick} = values, at = places(text);
  const changes = [[at.title, at.title.value + inTitle(values)],
    [at.rws, rws], [at.dots, dots], [at.zone, zone], ...at.stick.map((place, i) => [place, stick[i]]),
    // The modifiers keep their share of Base.
    ...at.held.map(place => [place, within('stick', place.value * stick[0] / at.stick[0].value)])];
  let next = text;
  // From the end to the start, so that no change moves the place of another.
  for (const [{at: [from, to]}, value] of changes.sort(([a], [b]) => b.at[0] - a.at[0])) next = next.slice(0, from) + value + next.slice(to);
  return next;
}
/** What to call it, so that it can stand beside the original in one folder. */
export const renamed = (filename, values) => filename.replace(/\.vdf$/, () => `${inName(values)}.vdf`);
/** The bytes of a file with these values in it. */
export function rewritten(bytes, values) {
  const text = new TextDecoder('utf-8', {fatal: true, ignoreBOM: true}).decode(bytes);
  return new TextEncoder().encode(written(text, values)).buffer;
}
