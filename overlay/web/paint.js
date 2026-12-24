// What the layout says, put on the drawing: the labels, what is held, how long is left, and what was just sent.
import {animate, mark, put, s, width} from './dom.js';
import {say} from './controller.js';

const words = parts => parts.filter(Boolean).join(', ');
const layers = {'Modifier 0': 'mod0', 'Modifier 1': 'mod1', 'Modifier 2': 'mod2', 'Fn Layer': 'fn', 'Menu Keys': 'menu', 'mode Gyro': 'gyro',
  'mode Cursor Gyro': 'cursor', 'mode Steering': 'steering', 'mode Gamepad': 'gamepad'};
/** A label wears the colour of the layer that put it there, unless it says the same as on Base. */
const ids = does => does.flat().map(one => one?.id ?? one).join();
const tone = (now, base, layer) => ids(now) === ids(base) ? 'base' : layer;
/** The words on every control, beside what Base says there. Called only when a label changed. */
export function paintLabels(controller, labels, base) {
  for (const [control, does] of Object.entries(labels.buttons)) paintButton(controller.parts.get(control), does, base.buttons[control]);
  for (const [source, stick] of Object.entries(labels.sticks)) paintStick(controller.parts.get(source), stick, base.sticks[source]);
  for (const [source, pad] of Object.entries(labels.pads)) {
    paintTouch(controller.parts.get(source), pad, base.pads[source]);
    paintPress(controller.parts.get(`${source}/press`), pad, base.pads[source]);
  }
}
function paintButton(part, {tap, hold, full, layer}, base) {
  if (!part) return;
  const second = hold ? `hold ${hold.cap}` : full && tap ? 'full pull' : '';
  part.tap(tap?.cap ?? '');
  part.hold?.(second);
  part.lower?.(second);
  mark(part.node, 'data-tone', tap || hold ? tone([tap, hold], [base.tap, base.hold], layer) : 'base');
  if (part.hold) mark(part.hold.node, 'data-tone', layers[hold?.id]);
  // While it is held, it wears the colour of what it brings.
  mark(part.node, 'data-brings', layers[hold?.id]);
  mark(part.node, 'data-empty', !tap && !hold);
  mark(part.node, 'aria-label', `${part.title}: ${words([say(tap), hold && `hold for ${hold.text}`])}`);
}
function paintStick(part, {ways, whole, gyro, rings, layer}, base) {
  const four = ways.some(Boolean);
  part.labels.forEach((label, i) => label(ways[i]?.cap ?? ''));
  part.arrows.forEach((arrow, i) => mark(arrow, 'hidden', four || !whole || i === 2));
  part.label(four ? '' : whole?.cap ?? '');
  [part.start, part.edge].forEach((circle, i) => mark(circle, 'r', rings[i] ? Math.round(rings[i] * part.ring * 10) / 10 : 0));
  mark(part.node, 'data-tone', tone([ways, whole], [base.ways, base.whole], layer));
  mark(part.node, 'data-gyro', gyro);
  mark(part.node, 'aria-label', `${part.title}: ${four ? ways.map(say).join(', ') : say(whole)}`);
}
function paintTouch(part, {touch, swipe, circle, touch_layer: layer}, base) {
  const any = swipe.some(Boolean);
  part.labels.forEach((label, i) => label(swipe[i]?.cap ?? ''));
  part.arrows.forEach((arrow, i) => mark(arrow, 'hidden', !swipe[i]));
  part.label(touch?.cap ?? '');
  part.scroll(circle ? 'Scroll' : '');
  mark(part.circle, 'hidden', !circle);
  part.hint(any && !touch ? 'swipe' : any || touch || circle ? '' : 'nothing');
  mark(part.node, 'data-tone', tone([touch, swipe, circle], [base.touch, base.swipe, base.circle], layer));
  mark(part.node, 'data-empty', !any && !touch && !circle);
  const swipes = any && `swipe up ${say(swipe[0])}, right ${say(swipe[1])}, down ${say(swipe[2])}, left ${say(swipe[3])}`;
  mark(part.node, 'aria-label', `${part.title}, touched: ${words([touch?.text, circle && 'scroll in a circle', swipes]) || 'nothing'}`);
}
function paintPress(part, {centre, ring, inner, outer, press_layer: layer}, base) {
  const all = [centre, ...ring], one = all.every(d => d && d.id === all[0]?.id), split = ring.some(Boolean) && !one;
  part.chips.forEach((chip, i) => {
    chip.set(split ? ring[i]?.cap ?? '' : '');
    mark(chip.node, 'hidden', !split || !ring[i]);
    mark(part.zones[i], 'hidden', !split || !ring[i]);
  });
  part.label((one ? all[0] : centre)?.cap ?? '');
  mark(part.disc, 'hidden', !split);
  mark(part.disc, 'rx', Math.round(part.half[0] * (inner || outer)));
  mark(part.disc, 'ry', Math.round(part.half[1] * (inner || outer)));
  part.reach = split ? inner || outer : 2;
  part.none(all.some(Boolean) ? '' : 'nothing');
  mark(part.node, 'data-tone', tone([centre, ring], [base.centre, base.ring], layer));
  mark(part.node, 'data-empty', all.every(d => !d));
  mark(part.node, 'aria-label', `${part.title}, pressed: ${one ? say(centre) : words([`centre ${say(centre)}`,
    ring.some(Boolean) && `up ${say(ring[0])}, right ${say(ring[1])}, down ${say(ring[2])}, left ${say(ring[3])}`])}`);
}

/** What is held, where the thumbs are, and how far each timer has run. */
export function paintState(controller, view) {
  const held = new Set(view.held), kept = new Set(view.latched), parked = new Set(view.parked);
  const due = new Map();
  for (const timer of view.timers) for (const control of timer.controls) {
    if (!due.has(control) || due.get(control).due > timer.due) due.set(control, timer);
  }
  for (const [id, part] of controller.parts) {
    if (!part.timer) continue;
    mark(part.node, 'data-held', held.has(id));
    mark(part.node, 'data-kept', kept.has(id));
    mark(part.node, 'aria-pressed', held.has(id) ? 'true' : 'false');
    const timer = due.get(id);
    mark(part.timer, 'data-tone', timer?.family);
    mark(part.timer, 'stroke-dasharray', timer ? `${Math.max(0, 1 - timer.progress).toFixed(3)} 1` : '0 1');
  }
  for (const source of Object.keys(controller.art.sticks)) paintLean(controller.parts.get(source), view.surfaces[source], parked.has(source), held.has(`${source}/touch`));
  for (const source of Object.keys(controller.art.pads)) {
    paintThumb(controller.parts.get(source), view.surfaces[source], false);
    paintThumb(controller.parts.get(`${source}/press`), view.surfaces[source], true);
  }
}
function paintLean(part, surface, parked, touched) {
  const {x = 0, y = 0} = surface ?? {}, far = (part.ring - part.cap) * 0.45, leaning = Boolean(x || y);
  mark(part.top, 'transform', `translate(${(x * far).toFixed(1)} ${(y * far).toFixed(1)})`);
  mark(part.thumb, 'cx', (x * part.ring).toFixed(1));
  mark(part.thumb, 'cy', (y * part.ring).toFixed(1));
  mark(part.node, 'data-leaning', leaning);
  mark(part.node, 'data-parked', parked);
  mark(part.node, 'data-touched', touched || leaning || surface?.touching);
  const reach = Math.hypot(x, y) >= part.start.getAttribute('r') / part.ring;
  part.labels.forEach((label, i) => mark(label.node, 'data-on', leaning && reach && [y < -0.38, x > 0.38, y > 0.38, x < -0.38][i]));
}
function paintThumb(part, surface, pressed) {
  const {x = 0, y = 0, touching, click} = surface ?? {}, here = Boolean(touching && (pressed ? click : true));
  mark(part.node, 'data-held', here);
  mark(part.thumb, 'cx', (x * part.half[0]).toFixed(1));
  mark(part.thumb, 'cy', (y * part.half[1]).toFixed(1));
  if (!pressed) return;
  const zone = Math.hypot(x, y) < part.reach ? -1 : Math.abs(x) > Math.abs(y) ? (x > 0 ? 1 : 3) : y > 0 ? 2 : 0;
  mark(part.disc, 'data-on', here && zone === -1);
  part.zones.forEach((path, i) => mark(path, 'data-on', here && zone === i));
}

const sent = new Set(['down', 'tap', 'add', 'carry']);
/** A word rises from the control that sent it, and a ripple marks each haptic tick. */
export function paintEvents(controller, events) {
  for (const event of events.slice(-24)) {
    const source = event.kind === 'haptic' ? event.id : event.causes.at(-1);
    const [surface] = source?.split('/') ?? [], map = controller.parts.get(`${surface}/press`);
    const part = controller.parts.get(source) ?? (map?.node.hasAttribute('data-held') ? map : controller.parts.get(surface));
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
  } else {
    // A stick pressed in has the stick's own words around it.
    const half = part.half?.[1] ?? controller.parts.get(id.split('/')[0])?.ring ?? u(24);
    node.spot = [x, y - half - u(part.map ? 34 : 20) - step];
  }
  write(controller, node, text);
  play(controller, node, [{transform: `translateY(${u(8)}px)`, opacity: 0}, {opacity: 1, offset: 0.15}, {opacity: 1, offset: 0.7}, {transform: `translateY(${u(-10)}px)`, opacity: 0}], RISE_MS);
}
function write(controller, node, text) {
  const [back, word] = node.children, wide = width(text, controller.size(14), 700) + controller.size(18), [x, y] = node.spot;
  put(word, text);
  mark(back, 'width', wide.toFixed(1));
  mark(back, 'x', (-wide / 2).toFixed(1));
  for (const child of [back, word]) mark(child, 'transform', `translate(${(x + (node.beside ?? 0) * wide / 2).toFixed(1)} ${y.toFixed(1)})`);
}
function play(controller, node, frames, ms) {
  controller.flights.append(node);
  const motion = animate(node, frames, ms);
  node.motion = motion;
  if (motion) motion.onfinish = () => node.remove();
  else node.remove();
}
