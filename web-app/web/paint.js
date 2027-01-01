// What the layout says, put on the drawing: the labels, what is held, how long is left, and what was just sent.
import {animate, countDown, mark, press, put, s, width} from './dom.js';
import {compass, wayNames, wayOf, ways as out, xy} from './art.js';

const say = does => does ? does.text : 'nothing';
/** Whether a control does one thing wherever it is pressed or leaned, so that saying it once will do. */
export const same = all => all.every(does => does && does.id === all[0].id);
const list = parts => parts.filter(Boolean).join(', ');
const each = ways => ways.map((does, i) => `${wayNames[i]} ${say(does)}`).join(', ');
const layers = {'Modifier 0': 'mod0', 'Modifier 1': 'mod1', 'Modifier 2': 'mod2', 'Fn Layer': 'fn', 'Menu': 'menu', 'mode Gyro': 'gyro',
  'mode Gyro Cursor': 'cursor', 'mode Steering': 'steering', 'mode Gamepad': 'gamepad'};
/** A label wears the colour of the layer that put it there, unless it says the same as on Base. */
const ids = does => does.flat().map(one => one?.id ?? one).join();
const tone = (now, base, layer) => ids(now) === ids(base) ? 'base' : layer;
/** What a quick press takes from the other controls is back before it can be read. So a word that only goes away does so
 *  this much later, in milliseconds, and not at all if it is back by then. What is new shows at once. */
const STAYS = 250;
function settle(part, was, now, paint, fresh, scale) {
  const less = !fresh && was && now.some((id, i) => id !== was[i]) && now.every((id, i) => !id || id === was[i]);
  part.next = () => {
    part.going = clearTimeout(part.going);
    mark(part.node, 'data-settling', false);
    part.says = now;
    paint();
  };
  mark(part.node, 'data-settling', less);
  if (less) part.going ??= setTimeout(() => part.next(), STAYS * scale);
  else part.next();
}
/** The words on every control, beside what Base says there. Called only when a label changed. `fresh` is for another layout. */
export function paintLabels(controller, labels, base, fresh, scale = 1) {
  for (const [control, does] of Object.entries(labels.buttons)) {
    const part = controller.parts.get(control);
    if (part) settle(part, part.says, [does.tap?.id, does.hold?.id], () => paintButton(part, does, base.buttons[control]), fresh, scale);
  }
  for (const [source, stick] of Object.entries(labels.sticks)) {
    const part = controller.parts.get(source), {ways, whole, gyro, holds, aims} = stick;
    Object.assign(part, {gyro, holds, aims});
    settle(part, part.says, [...ways, whole].map(does => does?.id), () => paintStick(part, stick, base.sticks[source]), fresh, scale);
  }
  for (const [source, pad] of Object.entries(labels.pads)) paintPad(controller.parts.get(source), pad, base.pads[source]);
}
function paintButton(part, {tap, hold, full, layer}, base) {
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
/** What touching or swiping a pad does, and what pressing it does. */
function paintPad(part, {touch, swipe, circle, centre, ring, inner, outer, touch_layer, press_layer}, base) {
  const swipes = swipe.some(Boolean), all = [...ring, centre], one = same(all), cap = does => does?.cap ?? '';
  part.write({touch: cap(touch), swipe: swipe.map(does => does?.text ?? ''), circle, keys: all.map(does => one && does !== centre ? '' : cap(does))});
  // How far out the middle ends and the four ways begin, from 0 to 1. Past that it is all middle.
  part.pad = {touch, swipe, circle, centre, ring, inner, outer};
  part.reach = one || !ring.some(Boolean) ? 2 : inner || outer;
  part.swipes = swipes;
  mark(part.node, 'data-tone', tone([touch, swipe, circle], [base.touch, base.swipe, base.circle], touch_layer));
  mark(part.press.node, 'data-tone', all.some(Boolean) ? tone([centre, ring], [base.centre, base.ring], press_layer) : 'base');
  part.circle = circle;
  mark(part.node, 'aria-label', `${part.title}, touched: ${list([touch?.text, circle && 'after a tap, touched again at the top or bottom, scroll in a circle', swipes && `swipe ${each(swipe)}`]) || 'nothing'}`);
  mark(part.press.node, 'aria-label', `${part.title}, pressed: ${one ? say(centre) : list([`middle ${say(centre)}`, ring.some(Boolean) && each(ring)])}`);
}

/** What is held, where the thumbs are, and how far each timer has run. `mode` is what the pointer does. */
export function paintState(controller, view, mode) {
  const held = new Set(view.held), kept = new Set(view.latched), parked = new Set(view.parked);
  const due = new Map();
  for (const timer of view.timers) for (const control of timer.controls) {
    if (!due.has(control) || due.get(control).due > timer.due) due.set(control, timer);
  }
  for (const [id, part] of controller.parts) {
    if (!part.timer) continue;
    mark(part.node, 'data-held', held.has(id));
    mark(part.node, 'data-kept', kept.has(id));
    press(part.node, held.has(id));
    const timer = due.get(id);
    mark(part.node, 'data-timed', Boolean(timer));
    countDown(part.lines, timer);
  }
  controller.waitingForLabel = false;
  const swiping = Object.keys(controller.art.pads).some(source => view.surfaces[source]?.touching);
  for (const source of Object.keys(controller.art.sticks)) {
    const part = controller.parts.get(source), surface = view.surfaces[source];
    if (part.modifier) {
      const usingStick = surface?.touching || surface?.click || surface?.x || surface?.y;
      paintModifier(part, usingStick ? view.modifier : null);
    }
    paintLean(part, surface, parked.has(source), way => held.has(`${source}/${way}`));
    if (paintFelt(part, parked.has(source), swiping, view.scale)) controller.waitingForLabel = true;
    // The clicks and the keys are easier to reach than what a touch alone does. A thumb decides, and so does the pointer.
    const click = controller.parts.get(`${source}/click`).node, presses = part.node.hasAttribute('data-leaning') || ['held', 'kept'].some(is => click.hasAttribute(`data-${is}`));
    mark(part.node, 'data-lead', !presses && (mode === 'touch' || view.surfaces[source]?.felt) ? 'touch' : 'click');
  }
  for (const source of Object.keys(controller.art.pads)) {
    const part = controller.parts.get(source), timer = due.get(`${source}/touch`);
    paintThumb(part, view.surfaces[source], parked.has(source));
    // The time in which a touch still counts as a tap is told over the drawing. Here it would be a second line, run once more.
    countDown(part.lines, timer?.kind === 'window' ? timer : null);
    // Where the second touch of a double tap counts, for as long as it does.
    const open = part.circle && timer?.kind === 'window';
    mark(part.node, 'data-open', open);
    part.lead(view.surfaces[source] ?? {}, mode, open);
    if (part.map) {
      const contact = view.surfaces[source] ?? {};
      const ready = part.pad.centre && part.reach <= 1 || contact.capture || contact.circling || contact.swiped != null || open;
      mark(part.node, 'data-mapped', !!ready);
      if (!ready) part.map.node.remove();
      else if (!part.map.node.parentNode) part.node.append(part.map.node);
      if (ready) part.map.paint(part.pad, contact, mode, open ? timer : null);
    }
  }
}
/** What the real controller that plays doesn't have. It stands back, and the pointer can still press it. */
export function paintBeyond(controller, beyond) {
  const lacking = new Set(beyond);
  for (const [id, {node}] of controller.parts) {
    mark(node, 'data-beyond', lacking.has(id));
    if (node.matches('.stick')) mark(node, 'data-untouched', lacking.has(`${id}/touch`));
  }
}
/** Give what shows a timer away from its control the colour it has there: the control's own while that is held, and after
 *  that its layer's. */
export function paintTimer(node, controller, control, family) {
  const part = controller.parts.get(control), held = part?.node.hasAttribute('data-held');
  mark(node, 'data-tone', held ? part.node.dataset.brings ?? part.node.dataset.tone : family ?? part?.timer?.dataset.tone);
}
export function paintModifier(part, modifier) {
  mark(part.modifier, 'r', (modifier?.edge ?? 0) * part.ring);
  mark(part.modifier, 'data-on', modifier?.preview ?? modifier?.active);
}
export function paintExample(part, distance, state) {
  paintModifier(part, distance ? state : null);
  paintLean(part, {y: -distance}, false, way => way === 'dpad_north' && state.forward);
}
/** Where the thumb has the stick, and the ways that the layout counts as pressed. */
function paintLean(part, surface, parked, held) {
  const {x = 0, y = 0} = surface ?? {}, far = (part.ring - part.cap) * 0.3, leaning = Boolean(x || y);
  mark(part.top, 'transform', `translate(${xy(x * far, y * far)})`);
  mark(part.thumb, 'cx', x * part.ring);
  mark(part.thumb, 'cy', y * part.ring);
  mark(part.node, 'data-leaning', leaning);
  mark(part.node, 'data-parked', parked);
  mark(part.node, 'data-touched', surface?.felt);
  part.labels.forEach((label, i) => {
    const on = Boolean(label.node.textContent) && held(`dpad_${compass[i]}`);
    mark(label.node, 'data-on', on);
    mark(part.quarters[i], 'data-on', on);
  });
}
/** How a thumb has the gyro on by touching a stick that feels one, or how it ends that. The layer of a swipe is over with
 *  the swipe: what it takes from the sticks for that moment stays written there, and so does what a quick press takes. */
function paintFelt(part, parked, swiping, scale) {
  const how = !part.node.hasAttribute('data-feels') ? '' : part.holds ? parked ? 'tap to stop' : 'lift to stop' : [null, 'touch', 'double tap', 'touch + trigger'][part.gyro] ?? '';
  if (!how && !part.hadFelt) return false;
  if (how) part.without = null;
  else part.without ??= performance.now();
  if (!how && (swiping || performance.now() - part.without < STAYS * scale)) return !swiping;
  part.hadFelt = Boolean(how);
  part.felt(how, how && 'Gyro', Boolean(how && part.holds), part.aims);
  return false;
}
/** The thumb on a pad: which way a swipe went, or which key a press is on. */
function paintThumb(part, surface, parked) {
  const {x = 0, y = 0, touching, click, circling} = surface ?? {};
  mark(part.node, 'data-held', Boolean(touching));
  mark(part.node, 'data-parked', parked);
  mark(part.node, 'data-circling', Boolean(circling));
  mark(part.press.node, 'data-held', Boolean(touching && click));
  part.follow(surface ?? {}, Math.hypot(x, y) < part.reach ? 4 : wayOf(x, y));
}

const sent = new Set(['down', 'tap', 'add', 'carry']);
/** A word rises from the control that sent it, and a ripple marks each haptic tick, on a pad where the thumb is. */
export function paintEvents(controller, events) {
  for (const event of events.slice(-24)) {
    const source = event.kind === 'haptic' ? event.id : event.causes.at(-1);
    const part = controller.parts.get(source) ?? controller.parts.get(source?.split('/')[0]);
    if (!part) continue;
    if (event.kind === 'haptic') part.ripple ? part.ripple() : ripple(controller, part);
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
  } else if (part.press) {
    // Over a pad is a stick, and on its edge are words.
    node.spot = [x, y + part.half[1] + u(44) + step];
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
