// The two pictures of a sensitivity: how far the game turns for a turn of the hand, and how strong the gyro is at each speed.
import {mark, put, s} from './dom.js';

/** The turn of the hand that the dials show, in degrees. */
const HAND = 10;
const round = (n, digits = 0) => Number(n.toFixed(digits));

/** A turn as a slice of a circle, from straight ahead, which is up when seen from above and to the right when seen from the side. */
function slice(radius, degrees, side) {
  const end = side ? -degrees : degrees - 90, start = side ? 0 : -90, turn = Math.min(359.9, degrees);
  const at = angle => [Math.cos(angle * Math.PI / 180) * radius, Math.sin(angle * Math.PI / 180) * radius].map(n => round(n, 2));
  return `M0 0L${at(start)}A${radius} ${radius} 0 ${turn > 180 ? 1 : 0} ${side ? 0 : 1} ${at(turn < degrees ? start + (side ? -turn : turn) : end)}Z`;
}
/** One dial: a hand that turns a little, and the game that turns much more. */
export class Dial {
  constructor(node, side) {
    Object.assign(this, {side, game: s('path', {class: 'game'}), hand: s('path', {class: 'hand'}), told: node.querySelector('figcaption span')});
    node.prepend(s('svg', {viewBox: '-52 -52 104 104', 'aria-hidden': 'true'}, s('circle', {r: 50}), this.game, this.hand));
  }
  update(rws) {
    const turn = HAND * rws / 100;
    mark(this.game, 'd', slice(50, turn, this.side));
    mark(this.hand, 'd', slice(50, HAND, this.side));
    put(this.told, `${HAND}° of the hand turn the game ${round(turn, 1)}°.${rws ? ` A full turn takes ${round(36000 / rws)}°.` : ''}`);
  }
}

const [TALL, LEFT, TOP, UNDER] = [178, 30, 12, 34];
/** Marks for an axis up to this: at round numbers, and few enough to read. */
function marks(most) {
  const step = [0.1, 1, 10, 100, 1000].flatMap(size => [size, size * 2, size * 5]).find(size => most / size <= 5);
  return Array.from({length: Math.floor(most / step + 1e-6) + 1}, (_, i) => round(i * step, 1));
}
/** A line over an axis, with what it is at the place under the pointer. Each has a `draw`, and a `say` for that place or for none. */
class Graph {
  constructor(node, said, label, ...lines) {
    Object.assign(this, {node, said, grid: s('g', {class: 'grid'}), hair: s('path', {class: 'hair'}), dot: s('circle', {r: 4})});
    this.lines = lines.map(name => s('path', {class: name}));
    this.over = s('g', {class: 'over', hidden: true}, this.hair, this.dot);
    this.svg = s('svg', {role: 'img', 'aria-labelledby': `${label} ${said.id}`}, this.grid, ...this.lines, this.over);
    node.append(this.svg);
    for (const name of ['pointermove', 'pointerdown']) this.svg.addEventListener(name, event => this.point(event));
    this.svg.addEventListener('pointerleave', () => this.point());
    // It is drawn as wide as it is shown, so that its words are as large as the page's.
    new ResizeObserver(() => this.sens && this.update(this.sens)).observe(node);
  }
  update(sens) {
    this.sens = sens;
    this.wide = this.node.clientWidth;
    this.draw(sens);
    this.point();
  }
  /** The axes: from where to where, how high with a little room over the line, what stands under it, and words of its own. */
  axes([from, to], most, under, title, ...words) {
    Object.assign(this, {from, to, high: most * 1.12});
    const {wide} = this, floor = this.y(0);
    mark(this.svg, 'viewBox', `0 0 ${wide} ${TALL}`);
    this.grid.replaceChildren(...marks(this.high).flatMap(value => [s('path', {d: `M${LEFT} ${this.y(value)}H${wide - 6}`}), s('text', {x: LEFT - 7, y: this.y(value) + 4, 'text-anchor': 'end'}, value < 1000 ? String(value) : `${value / 1000}k`)]),
      ...under.map(([at, text]) => s('text', {x: this.x(at), y: floor + 16, 'text-anchor': 'middle'}, text)),
      s('text', {x: wide - 6, y: floor + 31, 'text-anchor': 'end'}, title), ...words);
  }
  x(at) { return round(LEFT + (this.wide - LEFT - 6) * (at - this.from) / (this.to - this.from), 1); }
  y(value) { return round(TALL - UNDER - (TALL - UNDER - TOP) * value / this.high, 1); }
  point(event) {
    const box = this.svg.getBoundingClientRect(), at = event ? this.from + (event.clientX - box.x - LEFT) / (this.wide - LEFT - 6) * (this.to - this.from) : NaN;
    const on = at >= this.from && at <= this.to, [value, text] = this.say(this.sens, on ? at : null);
    mark(this.over, 'hidden', !on);
    put(this.said, text);
    if (!on) return;
    mark(this.hair, 'd', `M${this.x(at)} ${TOP}V${this.y(0)}`);
    mark(this.dot, 'cx', this.x(at));
    mark(this.dot, 'cy', this.y(value));
  }
}
/** RWS at each speed of the hand: it climbs through the zone and then stays. */
export class ZoneLine extends Graph {
  constructor(find) {
    super(find('sens-line'), find('sens-said'), 'sens-line-title', 'knee', 'of-aim');
    Object.assign(this, {rows: find('sens-steps'), dots: s('g', {class: 'dots'})});
    this.over.before(this.dots);
  }
  draw(sens) {
    const fast = sens.zone > 800 ? 20 : 10, rws = sens.rws / 100, zone = sens.zone / 100, [knee, aim] = this.lines;
    const full = s('text', {class: 'full', 'text-anchor': 'end'}, rws.toFixed(2));
    // A gyro that is off still has an axis.
    this.axes([0, fast], Math.max(0.5, rws), marks(fast).map(value => [value, String(value)]), 'Speed of the hand, °/s', full);
    mark(full, 'x', this.wide - 6);
    mark(full, 'y', this.y(rws) - 6);
    mark(aim, 'd', `M${this.x(0)} ${this.y(zone ? 0 : rws)}L${this.x(zone)} ${this.y(rws)}H${this.wide - 6}`);
    mark(knee, 'd', `M${this.x(zone)} ${this.y(rws)}V${this.y(0)}`);
    this.steps(sens);
  }
  /** The zone in six steps, on the line and in the table under it. */
  steps(sens) {
    const speeds = Array.from({length: 6}, (_, i) => sens.zone * (i + 1) / 6), all = speeds.map(speed => sens.at(speed).map(rws => rws / 100));
    this.dots.replaceChildren(...sens.zone ? speeds.map((speed, i) => s('circle', {cx: this.x(speed / 100), cy: this.y(all[i][0]), r: 4})) : []);
    const [hand, across, up] = this.rows.children, cells = (row, texts) => texts.forEach((text, i) => put(row.children[i + 1], text));
    cells(hand, speeds.map((speed, i) => `${round(speed / 100, 2)}${i === 5 ? '+' : ''}`));
    cells(across, all.map(([rws]) => rws.toFixed(2)));
    cells(up, all.map(([, rws]) => rws.toFixed(2)));
  }
  say(sens, at) {
    if (at === null) return [0, sens.zone ? `Below ${round(sens.zone / 100, 2)} °/s the gyro gets weaker, evenly down to nothing.` : 'No zone: the gyro is at full strength at any speed.'];
    const speed = round(at, 1), [across, up] = sens.at(speed * 100).map(rws => rws / 100);
    return [across, `At ${speed} °/s: ${across.toFixed(2)} horizontal, ${up.toFixed(2)} vertical.`];
  }
}
/** The stick over time: it gets to its edge at 0, turns faster at once, and faster still a moment later. */
export class RampLine extends Graph {
  constructor(find) {
    super(find('sens-ramp'), find('sens-ramp-said'), 'sens-ramp-title', 'of-up', 'of-aim');
  }
  draw(sens) {
    const {after} = sens.own, [from, to] = [-after, after * 3], starts = [from, 0, after], ends = [0, after, to];
    const speeds = starts.map(at => sens.turning(at)), words = speeds.map(([across]) => s('text', {class: 'full', 'text-anchor': 'middle'}, String(across)));
    const seconds = at => String(round(at / 1000, 2));
    this.axes([from, to], speeds[2][0], [0, after, after * 2, to].map(at => [at === to ? to - after * 0.08 : at, seconds(at)]), 'Seconds at the edge', ...words);
    words.forEach((word, i) => {
      mark(word, 'x', this.x((starts[i] + ends[i]) / 2));
      mark(word, 'y', this.y(speeds[i][0]) - 6);
    });
    [1, 0].forEach((way, line) => mark(this.lines[line], 'd', speeds.map((speed, i) => `${i ? 'V' : `M${this.x(from)} `}${this.y(speed[way])}H${this.x(ends[i])}`).join('')));
  }
  say(sens, at) {
    if (at === null) return [0, `It turns faster at once, and again after ${sens.own.after / 1000} s. The dashed line is vertical, which stays the same.`];
    const ms = Math.round(at / 10) * 10, [across, up] = sens.turning(ms);
    return [across, `${ms < 0 ? 'Before the edge' : `After ${round(ms / 1000, 2)} s at the edge`}: ${across} horizontal, ${Math.round(up)} vertical.`];
  }
}
