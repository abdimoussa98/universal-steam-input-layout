// Where everything is on each controller. Positions were measured on the real ones; the drawing is our own.
//
// One controller is a list of parts in its own units:
//   button  a control you press          key   where its label goes, and how much room it has
//   stick   a ring to lean, and the cap in its middle to click
//   pad     a surface to touch, swipe and press
// A button's `name` is what is printed on the real one. It stands in a tag: `at` its middle, `inline` in front of the
// key's word (1) or after it (-1), or `out` beside the key, that way from its middle.
// `view` is all of it, and `controls` only what a hand can press, for a low screen that has no room for the grips.
// `printed` is what its two menu buttons are called, where that isn't Select and Start.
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
const names = {L1: 'R1', L2: 'R2', L4: 'R4', L5: 'R5', Select: 'Start', Create: 'Options'};
function mirror(parts, axis) {
  const over = ([x, y]) => [round(2 * axis - x), y], middle = part => part.key.middle && {middle: round(2 * axis - part.key.middle)};
  return parts.flatMap(part => {
    const id = part.id.startsWith('switch/') ? `switch/${sides[part.id.slice(7)]}`
      : part.id.startsWith('left_') ? part.id.replace('left_', 'right_') : part.id;
    const other = {...part, id, path: flip(part.path, axis), key: {...part.key, at: over(part.key.at), ...middle(part)}};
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
/** A shoulder button, a bar that runs along the edge of the shell and stands clear of it. Its name goes `at` the outer end. */
const shoulder = (id, name, path, [x, y, w], at) => ({id, kind: 'plate', path, key: {at: [x, y], w}, name: {text: name, at}});
const plate = (id, name, x, y, w, h, extra = {}) => ({id, kind: 'plate', path: box(x, y, w, h, 13), key: {at: [x, y], w}, name: {text: name, inline: 1}, ...extra});
/** A menu button, which has a sign printed on it. What holding it does has all of its width. */
const menu = (x, y, w, h) => plate('switch/button_menu', 'Select', x, y, w, h, {path: box(x, y, w, h, h * 0.42), key: {at: [x, y], w, wide: w - 24}, sign: 'view'});

const ibex = {
  title: 'Steam Controller 2', view: [322, 51, 856, 769], controls: [328, 53, 844, 617], unit: 1, most: {buttons: 1.25, pads: 1.12}, axis: 750,
  shell: whole('M750 180C706 180 662 180 618 182C600 182 580 183 564 185C540 187 512 189 488 194C470 198 452 205 443 213C434 221 427 226 421 235C407 256 397 296 390 322C360 420 331 524 332 628C333 679 340 744 391 771C401 776 411 779 422 781C431 783 440 784 448 783C509 775 488 679 542 653C560 644 591 648 610 648L750 648Z', 750),
  deck: whole('M750 368L560 368C505 368 470 380 455 430C440 490 424 590 413 676C410 720 420 752 446 768C492 756 486 676 542 653C560 644 591 648 610 648L750 648Z', 750),
  dots: [{at: [750, 284], r: 26}, {pill: [750, 507, 70, 28]}],
  buttons: [
    ...mirror([
      shoulder('left_trigger/edge', 'L2', 'M606 100.2V75.2Q606 59.2 589.8 59.9C544.7 62.4 498.6 66.1 454.6 76.3Q425 85.1 428.7 114.8L430 125.6Q432 141.5 448.8 135.5C493.3 121.1 543.4 117.6 590.4 114.9Q606 114.2 606 100.2Z', [542, 91.7, 120], [450, 106.9]),
      shoulder('switch/left_bumper', 'L1', 'M606 161.3V135.2Q606 121.2 590.8 121.9C541.2 124.8 489.5 127.7 442.6 145.3Q417 157.8 425.7 182.3L429.3 192.2Q436 211 454 199.6C492.9 180.9 548.6 178.5 591.7 176Q606 175.3 606 161.3Z', [542, 154.4, 120], [446, 174.0]),
      menu(619, 219, 126, 50),
      {...plate('switch/button_back_left_upper', 'L4', 409, 590, 128, 42), behind: true},
      {...plate('switch/button_back_left', 'L5', 409, 642, 128, 42), behind: true},
    ], 750),
    ...cross([489, 288], 66, 23),
    ...diamond([1011, 288], 48, 29),
  ],
  sticks: {joystick: {at: [627, 335], ring: 65, cap: 42, name: 'L3'}, right_joystick: {at: [873, 335], ring: 65, cap: 42, name: 'R3'}},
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
      shoulder('left_trigger/edge', 'L2', 'M286 -68V-94Q286 -110 270 -110C201.4 -110 129.8 -112.9 62.1 -99.5Q31 -91.4 34.6 -61.6L36.1 -50.2Q38 -34.3 55.4 -39.9C121.9 -58.3 202.5 -54 272 -54Q286 -54 286 -68Z', [182, -81.7, 184], [62, -76]),
      shoulder('switch/left_bumper', 'L1', 'M286 -8V-32Q286 -46 272 -46C237 -46 201.7 -46.2 166.7 -45.5C124.2 -44.5 87.7 -42.2 47.2 -28.8Q22 -18.3 33 5.3L35.5 10.6Q44 28.7 62.8 20.8C97.8 8.8 131.3 7.4 167.8 6.4C202.5 5.8 237.3 6 272 6Q286 6 286 -8Z', [182, -19.6, 184], [56, -4]),
      menu(242, 51, 138, 60),
      {...plate('switch/button_back_left_upper', 'L4', 90, 408, 140, 50), behind: true},
      {...plate('switch/button_back_left', 'L5', 90, 470, 140, 50), behind: true},
    ], middle),
    ...cross([67 * D, 74 * D], 66, 23),
    ...diamond([2 * middle - 67 * D, 74 * D], 51, 31),
  ],
  sticks: {joystick: {at: [286, 161], ring: 73, cap: 47.5, name: 'L3'}, right_joystick: {at: [2 * middle - 286, 161], ring: 73, cap: 47.5, name: 'R3'}},
  pads: {left_trackpad: {at: [267, 355], size: [188, 188], angle: 0, corner: 24}, right_trackpad: {at: [2 * middle - 267, 355], size: [188, 188], angle: 0, corner: 24}},
};
const dse = {
  title: 'DualSense Edge', printed: {Select: 'Create', Start: 'Options', A:'Cross'}, view: [270, -13, 1043, 837], controls: [296, -7, 991, 645], unit: 1.18, most: {buttons: 1.15, pads: 1.3}, axis: 791.5,
  shell: whole('M791 128C734 129 677 131 620 136C596 137 574 140 553 143C500 150 448 158 410 168C400 171 396 172 393 176C382 191 359 250 352 271C311 378 281 503 289 618C293 668 307 762 361 783C374 788 386 789 400 785C451 770 469 708 486 663C491 650 495 639 500 627C506 610 512 588 528 577C538 571 585 566 595 568L791 568Z', 791.5),
  deck: whole('M791 128C734 129 677 131 620 136C604 136.9 589 138.5 576 140.3L592.7 330C597 378 537 395 537 455C537 530 492 590 462 660C440 712 428 765 400 785C451 770 469 708 486 663C491 650 495 639 500 627C506 610 512 588 528 577C538 571 585 566 595 568L791 568Z', 791.5),
  dots: [{at: [791.5, 440], r: 20}],
  buttons: [
    ...mirror([
      shoulder('left_trigger/edge', 'L2', 'M594 45.8V12.7Q594 -3.3 576.1 -1.8C526.2 3.5 478.6 10.5 429.3 19.6Q398 26 401.3 55.8L403.2 72.7Q405 88.6 421.7 85.4C473.3 74.7 525.7 67.2 577.9 61.3Q594 59.8 594 45.8Z', [526, 36.2, 126], [434, 51.5]),
      shoulder('switch/left_bumper', 'L1', 'M594 116.1V81.8Q594 67.8 578.8 69.3C523.8 75.4 468.4 83.2 414.4 95.2Q387 102.2 394.8 127L400 143.7Q406 162.7 426.4 156.1C476.6 144.7 528.3 137.7 579.3 131.6Q594 130.1 594 116.1Z', [526, 107.3, 126], [425, 124.5]),
      {...plate('switch/button_menu', 'Create', 516, 208, 96, 50), path: box(516, 208, 96, 50, 16), key: {at: [516, 208], w: 78, brief: true}, name: {text: 'Create', at: [516, 167]}, sign: 'create'},
      plate('switch/button_back_left_upper', 'L4', 631, 584, 132, 44),
      {...plate('switch/button_back_left', 'L5', 371, 610, 132, 46), behind: true},
    ], 791.5),
    ...cross([470, 351], 74, 26),
    ...diamond([1113, 351], 66, 32, {y: 'Triangle', b: 'Circle', a: 'Cross', x: 'Square'}),
    plate('switch/button_capture', 'Mute', 791.5, 506, 152, 42),
  ],
  sticks: {joystick: {at: [630, 455], ring: 75, cap: 45, name: 'L3'}, right_joystick: {at: [953, 455], ring: 75, cap: 45, name: 'R3'}},
  pads: {center_trackpad: {at: [791.5, 252], size: [384, 206], angle: 0, corner: 22, taper: 0.09, arch: 10}},
};
// The shape most other controllers share: the left stick over the D-pad, the right one under the face keys.
const generic = {
  title: 'Generic controller', view: [306, 51, 888, 765], controls: [318, 53, 864, 617], unit: 1.02, most: {buttons: 1.25, pads: 1}, axis: 750,
  shell: whole('M750 184C700 184 652 183 606 183C566 183 524 187 488 195C450 204 422 226 404 260C368 334 339 462 330 580C323 668 334 748 388 768C428 782 462 768 487 730C508 698 524 672 552 660C570 652 592 652 612 652L750 652Z', 750),
  deck: whole('M750 412L664 412C600 412 560 436 541 482C512 552 470 640 452 700C445 724 440 748 433 772C458 768 472 753 487 730C508 698 524 672 552 660C570 652 592 652 612 652L750 652Z', 750),
  dots: [{at: [750, 232], r: 25}, {pill: [750, 372, 58, 24]}],
  buttons: [
    ...mirror([
      ...ibex.buttons.filter(({id}) => /^(left_trigger|switch\/left_bumper)/.test(id)),
      menu(669, 302, 122, 50),
      {...plate('switch/button_back_left_upper', 'L4', 409, 590, 128, 42), behind: true},
      {...plate('switch/button_back_left', 'L5', 409, 642, 128, 42), behind: true},
    ], 750),
    ...cross([632, 516], 72, 25),
    ...diamond([1014, 318], 58, 31),
  ],
  sticks: {joystick: {at: [490, 318], ring: 73, cap: 46, name: 'L3'}, right_joystick: {at: [868, 516], ring: 73, cap: 46, name: 'R3'}},
  pads: {},
};
export const controllers = {ibex, neptune, dse, generic};
/** A pad's outline around its own centre: a rounded square, or the Edge's, which is narrower at the bottom by `taper` and has
 *  a top that bends up by `arch`, as the shell over it does. */
export function padPath({size: [w, h], corner, taper = 0, arch = 0}, middle = false) {
  const [x, y, r] = [w / 2, h / 2, corner], low = x * (1 - taper), slope = (x - low) / h * r, top = round(arch - y), turn = round(top + 2 * arch * r / (x - r));
  // Square pads and their moving click regions use the same circular corners.
  if (!taper && !arch) {
    const arc = 'A' + r + ' ' + r + ' 0 0 1 ';
    return `M${middle ? 0 : r-x} ${-y}H${x-r}${arc}${x} ${r-y}V${y-r}${arc}${x-r} ${y}H${r-x}${arc}${-x} ${y-r}V${r-y}${arc}${r-x} ${-y}Z`;
  }
  // The top bends as one curve. From its middle on that is two halves of it.
  const mid = round((top - y - arch) / 2), [first, last] = middle ? [`M0 ${mid}Q${(x - r) / 2} ${mid}`, `Q${(r - x) / 2} ${mid} 0 ${mid}`] : [`M${-x + r} ${top}Q0 ${-y - arch}`, ''];
  return `${first} ${x - r} ${top}Q${x} ${turn} ${round(x - slope)} ${round(turn + r)}L${round(low + slope)} ${y - r}Q${low} ${y} ${round(low - r)} ${y}H${round(-low + r)}Q${-low} ${y} ${round(-low - slope)} ${y - r}L${round(-x + slope)} ${round(turn + r)}Q${-x} ${turn} ${-x + r} ${top}${last}Z`;
}
