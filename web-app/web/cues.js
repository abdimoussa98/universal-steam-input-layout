// The same cue on the Playground controller and the Guide's demonstration.
import {mark, put, s} from './dom.js';

const icons = {restart: 'M2 6a6 6 0 1 1 0 4M2 2v4h4', back: 'M4 3v10M13 3 6 8l7 5Z', play: 'M5 3l8 5-8 5Z', pause: 'M5.5 3.5v9M10.5 3.5v9', next: 'M12 3v10M3 3l7 5-7 5Z'};
export const icon = name => s('svg', {viewBox: '0 0 16 16', 'aria-hidden': 'true', class: name}, s('path', {d: icons[name]}));

export function outline(controller, cue, entering = false) {
  if (!controller) return;
  const controls = new Set(cue?.controls);
  for (const [id, part] of controller.parts) {
    const active = controls.has(id) || (id.endsWith('/edge') && controls.has(id.split('/')[0]));
    mark(part.node, 'data-enter', active && entering);
    mark(part.node, 'data-exit', active && !entering && 'taken');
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
