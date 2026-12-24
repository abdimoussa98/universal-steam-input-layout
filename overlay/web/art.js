// Where everything is on each controller. Positions were measured on the real ones; the drawing is our own.
//
// One controller is a list of parts in its own units:
//   button  a control you press          key   where its label goes, and how much room it has
//   stick   a ring to lean, and the cap in its middle to click
//   pad     a surface to touch, swipe and press
// A button's `name` is what is printed on the real one. It stands in a tag: `at` its middle, `inline` in front of the
// key's word (1) or after it (-1), or `out` beside the key, that way from its middle.
// `view` is all of it, and `controls` only what a hand can press, for a low screen that has no room for the grips.
// `share` is how much of the room it takes where there is plenty, `unit` the size of its words, and `most` how much larger they can be where the drawing is small.
// The right half is always the left one mirrored, so the two sides can't drift apart.

/** One decimal is as fine as a screen shows. */
export const round = n => Math.round(n * 10) / 10;
/** Numbers for a path or a move, as text. */
export const xy = (...numbers) => numbers.map(round).join(' ');
/** Up, right, down and left, in the order the layout's labels have them. */
export const ways = [[0, -1], [1, 0], [0, 1], [-1, 0]];
export const wayNames = ['up', 'right', 'down', 'left'];
/** The same four as the layout's inputs call them. */
export const compass = ['north', 'east', 'south', 'west'];
/** The way a point lies from the middle. */
export const wayOf = (x, y) => Math.abs(x) > Math.abs(y) ? (x > 0 ? 1 : 3) : y > 0 ? 2 : 0;

/** A rounded box around a centre. */
export function box(x, y, w, h, r) {
  const [l, t, R, b] = [x - w / 2, y - h / 2, x + w / 2, y + h / 2].map(round);
  return `M${l + r} ${t}H${R - r}Q${R} ${t} ${R} ${t + r}V${b - r}Q${R} ${b} ${R - r} ${b}H${l + r}Q${l} ${b} ${l} ${b - r}V${t + r}Q${l} ${t} ${l + r} ${t}Z`;
}
export const circle = (x, y, r) => `M${x} ${y - r}a${r} ${r} 0 1 1 -0.01 0Z`;
/** A small arrowhead that points one of the four ways, around its own middle. */
export function chevron(way, size) {
  const [dx, dy] = ways[way], [a, b] = [size, size / 2];
  return `M${-dy * a - dx * b} ${-dx * a - dy * b}L${dx * b} ${dy * b}L${dy * a - dx * b} ${dx * a - dy * b}`;
}
/** The quarter of a ring that lies one way, from `near` to `far` out. The `gap` to the next one is as wide all the way. */
export function quarter(way, near, far, gap) {
  const middle = way * Math.PI / 2 - Math.PI / 2;
  const at = (r, side) => {
    const angle = middle + side * (Math.PI / 4 - Math.asin(gap / 2 / r));
    return xy(r * Math.cos(angle), r * Math.sin(angle));
  };
  return `M${at(far, -1)}A${far} ${far} 0 0 1 ${at(far, 1)}L${at(near, 1)}A${near} ${near} 0 0 0 ${at(near, -1)}Z`;
}
/** One arm of a cross around a point, from `near` to `far` out and `half` wide to each side. It is open where it meets the middle. */
export function arm([x, y], way, near, far, half, r) {
  const [dx, dy] = ways[way], turn = (out, side) => xy(x + dx * out - dy * side, y + dy * out + dx * side);
  return `M${turn(near, -half)}L${turn(far - r, -half)}Q${turn(far, -half)} ${turn(far, r - half)}L${turn(far, half - r)}Q${turn(far, half)} ${turn(far - r, half)}L${turn(near, half)}`;
}
/** An arrow that goes round. */
export const spin = r => `M${r * 0.7} ${-r * 0.7}A${r} ${r} 0 1 0 ${r} ${r * 0.2}M${r * 0.75} ${-r * 1.5}V${-r * 0.65}H${-r * 0.1}`;
const steps = path => [...path.matchAll(/([MLCQHVZ])([^MLCQHVZ]*)/g)]
  .map(([, command, rest]) => [command, (rest.match(/-?\d+(\.\d+)?/g) ?? []).map(Number)]);
/** A path mirrored about a vertical line. Commands must be absolute. */
function flip(path, axis) {
  return steps(path).map(([command, numbers]) => {
    const every = command === 'H' ? 1 : command === 'V' ? Infinity : 2;
    return command + numbers.map((n, i) => i % every ? n : command === 'V' ? n : round(2 * axis - n)).join(' ');
  }).join('');
}
/** A closed outline from its left half, drawn from the middle of one edge round to the middle of the other. */
function whole(half, axis) {
  return half.split('Z').filter(Boolean).map(part => {
    const points = [], back = [];
    for (const [, numbers] of steps(part)) points.push(numbers);
    // Walk back along the mirrored half: each curve's own points, in reverse.
    for (let i = points.length - 1; i > 0; i--) {
      const own = [...points[i - 1].slice(-2), ...points[i]].map((n, j) => j % 2 ? n : round(2 * axis - n));
      const reversed = [];
      for (let j = own.length - 4; j >= 0; j -= 2) reversed.push(own[j], own[j + 1]);
      back.push((points[i].length === 6 ? 'C' : points[i].length === 4 ? 'Q' : 'L') + reversed.join(' '));
    }
    return part + back.join('') + 'Z';
  }).join('');
}
const sides = {left_bumper: 'right_bumper', button_back_left_upper: 'button_back_right_upper',
  button_back_left: 'button_back_right', button_menu: 'button_escape'};
const names = {L1: 'R1', L2: 'R2', L4: 'R4', L5: 'R5', Select: 'Start'};
function mirror(parts, axis) {
  const over = ([x, y]) => [round(2 * axis - x), y], middle = part => part.key.middle && {middle: round(2 * axis - part.key.middle)};
  return parts.flatMap(part => {
    const id = part.id.startsWith('switch/') ? `switch/${sides[part.id.slice(7)]}`
      : part.id.startsWith('left_') ? part.id.replace('left_', 'right_') : part.id;
    const other = {...part, id, path: flip(part.path, axis), rim: part.rim && flip(part.rim, axis), key: {...part.key, at: over(part.key.at), ...middle(part)}};
    other.name = {...part.name, text: names[part.name.text], at: part.name.at && over(part.name.at), inline: part.name.inline && -part.name.inline};
    if (part.sign) other.sign = 'menu';
    return [part, other];
  });
}
const faces = {y: [0, -1], b: [1, 0], a: [0, 1], x: [-1, 0]};
/** Where their names stand: up and left of the upper two, down and right of the lower, clear of the keys and of the edge. */
const beside = {y: [-0.8, -0.6], x: [-0.85, -0.53], b: [0.72, 0.69], a: [0.72, 0.69]};
function diamond([x, y], reach, r, print) {
  return Object.entries(faces).map(([letter, [dx, dy]]) => {
    const at = [x + dx * reach, y + dy * reach];
    return {id: `button_diamond/button_${letter}`, kind: 'face', path: circle(...at, r), key: {at, w: r * 1.38},
      name: {text: print?.[letter] ?? letter.toUpperCase(), out: beside[letter], r}, sign: print?.[letter].toLowerCase()};
  });
}
const dpad = compass.map((name, i) => [`dpad/dpad_${name}`, ways[i]]);
/** A D-pad in one piece. Each arm runs in to the dimple in the middle, and has a line only round its `outer` edge. */
function cross([x, y], reach, half) {
  const r = 9, dimple = 8 * Math.SQRT1_2, outer = round(2 * (reach - 2 * r + 1.623 * r));
  return dpad.map(([id, [dx, dy]], way) => {
    const turn = (u, v) => xy(x + dx * u - dy * v, y + dy * u + dx * v), far = (reach + half) / 2;
    const path = `${arm([x, y], way, half, reach, half, r)}L${turn(dimple, dimple)}Q${turn(dimple * 1.6, 0)} ${turn(dimple, -dimple)}Z`;
    return {id, kind: 'arm', path, outer, key: {at: [x + dx * far, y + dy * far], w: 2 * half - 8}};
  });
}
/** The Edge's four separate arrow keys, each a house pointing at the middle. */
function arrows([x, y], reach, half) {
  return dpad.map(([id, [dx, dy]]) => {
    const turn = (u, v) => `${round(x + dx * u - dy * v)} ${round(y + dy * u + dx * v)}`;
    const [far, near, tip] = [reach + half, reach - half * 0.55, reach - half * 1.35];
    const path = `M${turn(far - 9, -half)}Q${turn(far, -half)} ${turn(far, -half + 9)}L${turn(far, half - 9)}Q${turn(far, half)} ${turn(far - 9, half)}`
      + `L${turn(near, half)}L${turn(tip, 0)}L${turn(near, -half)}Z`;
    return {id, kind: 'arm', path, key: {at: [x + dx * reach, y + dy * reach], w: half * 1.6}};
  });
}
/** A shoulder button, tucked behind what is in front of it, which begins at `low` on its inner side. A line round it runs
 *  only where it can be seen: `rim` is its outline from there to where its outer side ends. */
const shoulder = (id, name, path, low, [x, y, w], at) => ({id, kind: 'plate', under: true, path, key: {at: [x, y], w}, name: {text: name, at},
  rim: path.replace(/^M(\S+) [-\d.]+/, `M$1 ${low}`).replace(/L[^L]*$/, '')});
const plate = (id, name, x, y, w, h, extra = {}) => ({id, kind: 'plate', path: box(x, y, w, h, 13), key: {at: [x, y], w}, name: {text: name, inline: 1}, ...extra});
/** A menu button, which has a sign printed on it. What holding it does has all of its width. */
const menu = (x, y, w, h) => plate('switch/button_menu', 'Select', x, y, w, h, {path: box(x, y, w, h, h * 0.42), key: {at: [x, y], w, wide: w - 24}, sign: 'view'});

const ibex = {
  title: 'Steam Controller 2', view: [322, 64, 856, 756], controls: [328, 66, 844, 604], unit: 1, most: {buttons: 1.25, pads: 1.12}, axis: 750,
  shell: whole('M750 180C706 180 662 180 618 182C600 182 580 183 564 185C540 187 512 189 488 194C470 198 452 205 443 213C434 221 427 226 421 235C407 256 397 296 390 322C360 420 331 524 332 628C333 679 340 744 391 771C401 776 411 779 422 781C431 783 440 784 448 783C509 775 488 679 542 653C560 644 591 648 610 648L750 648Z', 750),
  deck: whole('M750 368L560 368C505 368 470 380 455 430C440 490 424 590 413 676C410 720 420 752 446 768C492 756 486 676 542 653C560 644 591 648 610 648L750 648Z', 750),
  dots: [{at: [750, 284], r: 26}, {pill: [750, 507, 70, 28]}],
  buttons: [
    ...mirror([
      shoulder('left_trigger/edge', 'L2', 'M606 170V88Q606 74 592 74C536 74 494 80 464 98C436 116 420 139 414 169L440 190Z', 145, [536, 103, 120], [461, 128]),
      shoulder('switch/left_bumper', 'L1', 'M606 206V145Q606 132 593 132C530 132 480 136 446 152C418 166 402 191 397 219Q395 236 410 238L450 236Z', 182, [540, 160.5, 124], [432, 189]),
      menu(619, 219, 126, 50),
      {...plate('switch/button_back_left_upper', 'L4', 409, 590, 128, 42), behind: true},
      {...plate('switch/button_back_left', 'L5', 409, 642, 128, 42), behind: true},
    ], 750),
    ...cross([489, 288], 66, 23),
    ...diamond([1011, 288], 48, 29),
  ],
  sticks: {joystick: {at: [627, 335], ring: 64, cap: 38, name: 'L3'}, right_joystick: {at: [873, 335], ring: 64, cap: 38, name: 'R3'}},
  pads: {left_trackpad: {at: [588.5, 507], size: [176, 176], angle: 9, corner: 26}, right_trackpad: {at: [911.5, 507], size: [176, 176], angle: -9, corner: 26}},
};
const D = 1.75;
/** Where the Deck's screen is cut short: how far the edge goes to the right or left, by how far down it is. */
const jags = [[14, -4], [52, 9], [88, -7], [139, 12], [171, -10], [236, 6], [262, -12], [327, 11], [371, -6], [402, 9], [450, -12], [489, 8], [534, -8], [582, 5]];
/** That edge from one height to another, down or up, around `x`. */
function torn(x, from, to) {
  const at = y => {
    const next = Math.max(1, jags.findIndex(([depth]) => depth >= y)), [[y0, x0], [y1, x1]] = jags.slice(next - 1, next + 1);
    return [x + x0 + (x1 - x0) * (y - y0) / (y1 - y0), y];
  };
  const [top, low] = [Math.min(from, to), Math.max(from, to)], between = jags.filter(([y]) => y > top && y < low).map(([y, dx]) => [x + dx, y]);
  return [at(top), ...between, at(low)][from < to ? 'slice' : 'reverse']().map(point => `L${xy(...point)}`).join('');
}
const middle = 454, apart = 11;
/** The slots that the sound comes out of. */
const speaker = x => [-3, -2, -1, 0, 1, 2, 3].map(i => ({pill: [x + i * 11, 532, 4.5, 24 - 4 * Math.abs(i)]}));
/** Both sides of something that the cut goes through: what is left of it, and the same mirrored, up to the edge. */
function cut(half, top, low) {
  const side = (path, x) => `${path}${torn(x, low, top)}Z`;
  return side(half, middle - apart) + side(flip(half, middle), middle + apart);
}
// All of the Deck but the middle of its screen, which is cut out so that the two sides a hand is on stand close together,
// and with less under them than the real one has.
const neptune = {
  title: 'Steam Deck', view: [-16, -116, 940, 710], controls: [-12, -112, 932, 618], share: 0.9, unit: 1.1, most: {buttons: 1.2, pads: 1.1}, axis: middle,
  shell: cut('M440 14L215 14C120 14 72 16 34 44C10 62 5 96 5 150L8 440C9 500 16 530 46 553C80 578 140 582 300 582L440 582', 14, 582),
  deck: cut('M440 196L236 196C190 196 170 236 164 300C154 400 150 520 214 582L440 582', 196, 582),
  glass: [['bezel', cut('M430 48L402 48Q382 48 382 68L382 528Q382 548 402 548L430 548', 48, 548)], ['screen', cut('M440 65L404 65Q398 65 398 71L398 525Q398 531 404 531L440 531', 65, 531)]],
  dots: [...speaker(267), ...speaker(2 * middle - 267)],
  buttons: [
    ...mirror([
      shoulder('left_trigger/edge', 'L2', 'M286 0V-88Q286 -104 270 -104H150C100 -104 64 -94 42 -70C26 -52 18 -30 14 0L60 20Z', -24, [178, -71, 180], [66, -52]),
      shoulder('switch/left_bumper', 'L1', 'M286 40V-24Q286 -40 270 -40H130C80 -40 42 -30 18 -2C4 16 -5 44 -6 78Q-6 94 10 94L60 70Z', 14, [172, -14, 180], [44, 14]),
      menu(242, 51, 138, 60),
      {...plate('switch/button_back_left_upper', 'L4', 90, 408, 140, 50), behind: true},
      {...plate('switch/button_back_left', 'L5', 90, 470, 140, 50), behind: true},
    ], middle),
    ...cross([67 * D, 74 * D], 66, 23),
    ...diamond([2 * middle - 67 * D, 74 * D], 51, 31),
  ],
  sticks: {joystick: {at: [286, 161], ring: 72, cap: 43, name: 'L3'}, right_joystick: {at: [2 * middle - 286, 161], ring: 72, cap: 43, name: 'R3'}},
  pads: {left_trackpad: {at: [267, 355], size: [188, 188], angle: 0, corner: 24}, right_trackpad: {at: [2 * middle - 267, 355], size: [188, 188], angle: 0, corner: 24}},
};
const dse = {
  title: 'DualSense Edge', view: [270, 2, 1043, 822], controls: [296, 12, 991, 626], unit: 1.18, most: {buttons: 1.15, pads: 1.3}, axis: 791.5,
  shell: whole('M791 128C734 129 677 131 620 136C596 137 574 140 553 143C500 150 448 158 410 168C400 171 396 172 393 176C382 191 359 250 352 271C311 378 281 503 289 618C293 668 307 762 361 783C374 788 386 789 400 785C451 770 469 708 486 663C491 650 495 639 500 627C506 610 512 588 528 577C538 571 585 566 595 568L791 568Z', 791.5),
  deck: whole('M791 372L640 372C622 372 612 360 606 340L586 170C584 152 580 146 566 143L620 136C677 131 734 129 791 128ZM791 372L640 372C600 380 560 400 520 470C480 540 420 640 398 730C390 768 384 782 366 786C420 800 462 730 486 663C500 627 506 588 528 577C538 571 585 566 595 568L791 568Z', 791.5),
  dots: [{at: [791.5, 440], r: 20}],
  buttons: [
    ...mirror([
      shoulder('left_trigger/edge', 'L2', 'M594 130V30Q594 16 580 16C526 17 480 24 446 40C412 57 394 82 386 118L430 134Z', 91, [524, 50, 116], [434, 76]),
      shoulder('switch/left_bumper', 'L1', 'M594 170V91Q594 78 581 78C522 80 462 88 420 105C391 118 371 142 361 178Q358 197 374 199L430 191Z', 138, [522, 114, 128], [405, 143]),
      menu(511, 198, 132, 54),
      plate('switch/button_back_left_upper', 'L4', 631, 584, 132, 44),
      {...plate('switch/button_back_left', 'L5', 371, 610, 132, 46), behind: true},
    ], 791.5),
    ...arrows([470, 341], 54, 27),
    ...diamond([1113, 341], 66, 32, {y: 'Triangle', b: 'Circle', a: 'Cross', x: 'Square'}),
    plate('switch/button_capture', 'Mute', 791.5, 506, 152, 42),
  ],
  sticks: {joystick: {at: [630, 455], ring: 75, cap: 45, name: 'L3'}, right_joystick: {at: [953, 455], ring: 75, cap: 45, name: 'R3'}},
  pads: {center_trackpad: {at: [791.5, 252], size: [384, 206], angle: 0, corner: 22, taper: 0.09}},
};
export const controllers = {ibex, neptune, dse};
/** A pad's outline around its own centre: a rounded square, or the Edge's, narrower at the bottom. */
export function padPath({size: [w, h], corner, taper = 0}) {
  const [x, y, r] = [w / 2, h / 2, corner], low = x * (1 - taper), slope = (x - low) / h * r;
  return `M${-x + r} ${-y}H${x - r}Q${x} ${-y} ${round(x - slope)} ${-y + r}L${round(low + slope)} ${y - r}Q${low} ${y} ${round(low - r)} ${y}H${round(-low + r)}Q${-low} ${y} ${round(-low - slope)} ${y - r}L${round(-x + slope)} ${-y + r}Q${-x} ${-y} ${-x + r} ${-y}Z`;
}
