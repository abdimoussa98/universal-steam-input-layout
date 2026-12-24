// What the layout says, put on the drawing: the labels, what is held, how long is left, and what was just sent.
import {animate, mark, press, put, s, width} from './dom.js';
import {compass, wayNames, wayOf, ways as out, xy} from './art.js';

const say = does => does ? does.text : 'nothing';
/** Whether a control does one thing wherever it is pressed or leaned, so that saying it once will do. */
export const same = all => all.every(does => does && does.id === all[0].id);
const list = parts => parts.filter(Boolean).join(', ');
const each = ways => ways.map((does, i) => `${wayNames[i]} ${say(does)}`).join(', ');
const layers = {'Modifier 0': 'mod0', 'Modifier 1': 'mod1', 'Modifier 2': 'mod2', 'Fn Layer': 'fn', 'Menu Keys': 'menu', 'mode Gyro': 'gyro',
  'mode Cursor Gyro': 'cursor', 'mode Steering': 'steering', 'mode Gamepad': 'gamepad'};
/** A label wears the colour of the layer that put it there, unless it says the same as on Base. */
const ids = does => does.flat().map(one => one?.id ?? one).join();
const tone = (now, base, layer) => ids(now) === ids(base) ? 'base' : layer;
/** The words on every control, beside what Base says there. Called only when a label changed. */
export function paintLabels(controller, labels, base) {
  for (const [control, does] of Object.entries(labels.buttons)) paintButton(controller.parts.get(control), does, base.buttons[control]);
  for (const [source, stick] of Object.entries(labels.sticks)) paintStick(controller.parts.get(source), stick, base.sticks[source]);
  for (const [source, pad] of Object.entries(labels.pads)) paintPad(controller.parts.get(source), pad, base.pads[source]);
}
function paintButton(part, {tap, hold, full, layer}, base) {
  if (!part) return;
  const second = hold ? `hold ${hold.cap}` : full && tap ? 'full pull' : '';
  part.say(tap?.cap ?? '', second);
  mark(part.node, 'data-tone', tap || hold ? tone([tap, hold], [base.tap, base.hold], layer) : 'base');
  if (part.hold) mark(part.hold.node, 'data-tone', layers[hold?.id]);
  // While it is held, it wears the colour of what it brings.
  mark(part.node, 'data-brings', layers[hold?.id]);
  mark(part.node, 'data-empty', !tap && !hold);
  mark(part.node, 'aria-label', `${part.title}: ${list([say(tap), hold && `hold for ${hold.text}`])}`);
}
function paintStick(part, {ways, whole, rings, layer}, base) {
  const all = whole ?? (same(ways) ? ways[0] : null), four = !all && ways.some(Boolean);
  part.labels.forEach((label, i) => {
    const word = four ? ways[i]?.cap ?? '' : '', [dx, dy] = out[i];
    label(word);
    // The ring curves in on a long word, which has more room beside the cap.
    label.move(dx * part.gap, dy * (part.gap - (word.length > 2 ? 3 : 0)));
  });
  mark(part.node, 'data-whole', !four);
  part.label(all?.cap ?? '');
  [part.start, part.edge].forEach((circle, i) => mark(circle, 'r', rings[i] * part.ring));
  mark(part.node, 'data-tone', tone([ways, whole], [base.ways, base.whole], layer));
  mark(part.node, 'aria-label', `${part.title}: ${four ? each(ways) : say(all)}`);
}
/** What touching or swiping a pad does, in plain words, and what pressing it does, on keys. */
function paintPad(part, {touch, swipe, circle, centre, ring, inner, outer, touch_layer, press_layer}, base) {
  const swipes = swipe.some(Boolean), all = [...ring, centre], one = same(all);
  const words = [...swipe.map(does => does?.cap ?? ''), ''], keys = all.map(does => does && !(one && does !== centre) ? does.cap : '');
  const keyed = keys.some(Boolean), hint = keyed || touch ? '' : swipes ? 'swipe' : 'nothing';
  // The middle is where the keys are. What a touch does goes over them.
  words[keyed ? 0 : 4] ||= touch?.cap ?? hint;
  if (circle) words[2] = 'Scroll';
  part.write(words, keys, swipes, circle);
  // How far out the middle ends and the four ways begin, from 0 to 1. Past that it is all middle.
  part.reach = one || !ring.some(Boolean) ? 2 : inner || outer;
  part.swipes = swipes;
  part.slides = Boolean(swipes || touch || circle);
  mark(part.words[4], 'data-hint', Boolean(hint));
  mark(part.node, 'data-tone', tone([touch, swipe, circle], [base.touch, base.swipe, base.circle], touch_layer));
  mark(part.press.node, 'data-tone', tone([centre, ring], [base.centre, base.ring], press_layer));
  part.circle = circle;
  mark(part.press.node, 'hidden', !keyed);
  mark(part.node, 'aria-label', `${part.title}, touched: ${list([touch?.text, circle && 'after a tap, touched again at the top or bottom, scroll in a circle', swipes && `swipe ${each(swipe)}`]) || 'nothing'}`);
  mark(part.press.node, 'aria-label', `${part.title}, pressed: ${one ? say(centre) : list([`middle ${say(centre)}`, ring.some(Boolean) && each(ring)])}`);
}

/** What is held, where the thumbs are, and how far each timer has run. */
export function paintState(controller, view) {
  const held = new Set(view.held), kept = new Set(view.latched), parked = new Set(view.parked);
  const due = new Map();
  for (const timer of view.timers) for (const control of timer.controls) {
    if (!due.has(control) || due.get(control).due > timer.due) due.set(control, timer);
  }
  const run = (lines, timer) => {
    for (const line of lines) mark(line, 'stroke-dasharray', timer ? `${Math.max(0, 1 - timer.progress).toFixed(5)} 1` : '0 1');
    mark(lines[1], 'data-tone', timer?.family);
  };
  for (const [id, part] of controller.parts) {
    if (!part.timer) continue;
    mark(part.node, 'data-held', held.has(id));
    mark(part.node, 'data-kept', kept.has(id));
    press(part.node, held.has(id));
    const timer = due.get(id);
    mark(part.node, 'data-timed', Boolean(timer));
    run(part.lines, timer);
  }
  for (const source of Object.keys(controller.art.sticks)) paintLean(controller.parts.get(source), view.surfaces[source], parked.has(source), way => held.has(`${source}/${way}`));
  for (const source of Object.keys(controller.art.pads)) {
    const part = controller.parts.get(source), timer = due.get(`${source}/touch`);
    paintThumb(part, view.surfaces[source], parked.has(source));
    run(part.lines, timer);
    // Where the second touch of a double tap counts, for as long as it does.
    const open = part.circle && timer?.kind === 'window';
    mark(part.node, 'data-open', open);
    for (const i of [0, 2]) mark(part.zones[i], 'data-open', open);
  }
}
/** Give what shows a timer away from its control the colour it has there: the control's own while that is held, and after
 *  that its layer's. */
export function paintTimer(node, controller, control, family) {
  const part = controller.parts.get(control), held = part?.node.hasAttribute('data-held');
  mark(node, 'data-tone', held ? part.node.dataset.brings ?? part.node.dataset.tone : family ?? part?.timer?.dataset.tone);
}
/** Where the thumb has the stick, and the ways that the layout counts as pressed. */
function paintLean(part, surface, parked, held) {
  const {x = 0, y = 0} = surface ?? {}, far = (part.ring - part.cap) * 0.3, leaning = Boolean(x || y);
  mark(part.top, 'transform', `translate(${xy(x * far, y * far)})`);
  mark(part.thumb, 'cx', x * part.ring);
  mark(part.thumb, 'cy', y * part.ring);
  mark(part.node, 'data-leaning', leaning);
  mark(part.node, 'data-parked', parked);
  mark(part.node, 'data-touched', held('touch') || leaning || surface?.touching);
  part.labels.forEach((label, i) => {
    const on = Boolean(label.node.textContent) && held(`dpad_${compass[i]}`);
    mark(label.node, 'data-on', on);
    mark(part.quarters[i], 'data-on', on);
  });
}
/** The thumb on a pad: how far a swipe has come and which way it went, or which key a press is on. */
function paintThumb(part, surface, parked) {
  const {x = 0, y = 0, from = [0, 0], touching, click, swiped, circling} = surface ?? {}, pressed = Boolean(touching && click);
  const [px, py] = [x * part.half[0], y * part.half[1]], start = from.map((n, i) => n * part.half[i]);
  const way = Math.hypot(x, y) < part.reach ? 4 : wayOf(x, y), swiping = Boolean(touching && part.swipes && !click);
  mark(part.node, 'data-held', Boolean(touching));
  mark(part.node, 'data-parked', parked);
  mark(part.node, 'data-circling', Boolean(circling));
  mark(part.press.node, 'data-held', pressed);
  mark(part.thumb, 'cx', px);
  mark(part.thumb, 'cy', py);
  mark(part.track, 'd', swiping && `M${xy(...start)}L${xy(px, py)}`);
  mark(part.track, 'data-on', swiping && swiped !== null);
  part.words.forEach((word, i) => mark(word, 'data-on', swiping && swiped === i));
  part.zones.forEach((zone, i) => mark(zone, 'data-on', pressed ? i === 4 && part.reach > 1 : swiping && swiped === i));
  part.press.chips.forEach((chip, i) => mark(chip, 'data-on', pressed && way === i));
}

const sent = new Set(['down', 'tap', 'add', 'carry']);
/** A word rises from the control that sent it, and a ripple marks each haptic tick. */
export function paintEvents(controller, events) {
  for (const event of events.slice(-24)) {
    const source = event.kind === 'haptic' ? event.id : event.causes.at(-1);
    const part = controller.parts.get(source) ?? controller.parts.get(source?.split('/')[0]);
    if (!part) continue;
    if (event.kind === 'haptic') ripple(controller, part);
    else if (sent.has(event.kind) && event.what !== 'layer' && !['add', 'pointer'].includes(event.kind)) rise(controller, part, event);
  }
}
function ripple(controller, {at}) {
  const ring = s('circle', {class: 'ripple', cx: at[0], cy: at[1], r: controller.size(26)});
  play(controller, ring, [{transform: 'scale(.7)', opacity: 0.8}, {transform: 'scale(1.6)', opacity: 0}], 380);
}
const RISE_MS = 900;
/** One word at a time per control. A scroll that repeats keeps its word up, and counts. */
function rise(controller, part, {text}) {
  const up = [...controller.flights.children].filter(node => node.sentBy === part), same = up.find(node => node.says === text);
  if (same) {
    write(controller, same, `${text} ×${same.times += 1}`);
    same.motion.currentTime = RISE_MS * 0.15;
    return;
  }
  if (up.length > 2) return;
  const u = n => controller.size(n), node = s('g', {class: 'sent'}, [s('rect', {height: u(24), y: u(-12), rx: u(7)}), s('text', {'font-size': u(14)})]);
  Object.assign(node, {sentBy: part, says: text, times: 1});
  const [x, y] = part.at, step = up.length * u(28), id = part.node.dataset.control ?? '';
  if (/_(bumper|trigger)/.test(id)) {
    // Above one of these is the next. Between the two sides nothing is written.
    const key = part.node.getBBox(), left = x < controller.art.axis;
    node.beside = left ? 1 : -1;
    node.spot = [left ? key.x + key.width + u(10) : key.x - u(10), y - step];
  } else if (part.track) {
    // Over a pad is a stick.
    node.spot = [x, y + part.half[1] + u(32) + step];
  } else {
    // A stick pressed in has the stick's own words around it.
    const half = part.half?.[1] ?? controller.parts.get(id.split('/')[0])?.ring ?? u(24);
    node.spot = [x, y - half - u(20) - step];
  }
  write(controller, node, text);
  play(controller, node, [{transform: `translateY(${u(8)}px)`, opacity: 0}, {opacity: 1, offset: 0.15}, {opacity: 1, offset: 0.7}, {transform: `translateY(${u(-10)}px)`, opacity: 0}], RISE_MS);
}
function write(controller, node, text) {
  const [back, word] = node.children, wide = width(text, controller.size(14), 700) + controller.size(18), [x, y] = node.spot;
  put(word, text);
  mark(back, 'width', wide);
  mark(back, 'x', -wide / 2);
  for (const child of [back, word]) mark(child, 'transform', `translate(${xy(x + (node.beside ?? 0) * wide / 2, y)})`);
}
function play(controller, node, frames, ms) {
  controller.flights.append(node);
  const motion = animate(node, frames, ms);
  node.motion = motion;
  if (motion) motion.onfinish = () => node.remove();
  else node.remove();
}
