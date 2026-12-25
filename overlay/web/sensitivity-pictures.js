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
  const step = [0.1, 0.2, 0.5, 1, 2, 5, 10].find(size => most / size <= 5);
  return Array.from({length: Math.floor(most / step + 1e-6) + 1}, (_, i) => round(i * step, 1));
}
/** RWS at each speed of the hand: it climbs through the zone and then stays. Cursor Gyro has its own zone, which never changes. */
export class ZoneLine {
  constructor(find) {
    Object.assign(this, {node: find('sens-line'), said: find('sens-said'), rows: find('sens-steps')});
    const line = name => s('path', {class: name});
    Object.assign(this, {grid: s('g', {class: 'grid'}), cursor: line('of-cursor'), knee: line('knee'), aim: line('of-aim'), dots: s('g', {class: 'dots'}), over: s('g', {class: 'over', hidden: true}, line('hair'), s('circle', {r: 4}))});
    this.svg = s('svg', {role: 'img', 'aria-labelledby': 'sens-line-title sens-said'}, this.grid, this.cursor, this.knee, this.aim, this.dots, this.over);
    this.node.append(this.svg);
    for (const name of ['pointermove', 'pointerdown']) this.svg.addEventListener(name, event => this.point(event));
    this.svg.addEventListener('pointerleave', () => this.point());
    // It is drawn as wide as it is shown, so that its words are as large as the page's.
    new ResizeObserver(() => this.sens && this.update(this.sens)).observe(this.node);
  }
  update(sens) {
    this.sens = sens;
    this.wide = this.node.clientWidth;
    this.fast = Math.max(sens.zone, sens.own.cursor) > 800 ? 20 : 10;
    // A little room over the line. A gyro that is off still has an axis.
    this.high = Math.max(0.5, sens.rws / 100) * 1.12;
    const {wide} = this, floor = this.y(0), full = this.y(sens.rws / 100), bend = zone => `M${this.x(0)} ${zone ? floor : full}L${this.x(zone / 100)} ${full}H${wide - 6}`;
    mark(this.svg, 'viewBox', `0 0 ${wide} ${TALL}`);
    this.grid.replaceChildren(...marks(this.high).flatMap(value => [s('path', {d: `M${LEFT} ${this.y(value)}H${wide - 6}`}), s('text', {x: LEFT - 7, y: this.y(value) + 4, 'text-anchor': 'end'}, String(value))]),
      ...marks(this.fast).map(value => s('text', {x: this.x(value), y: floor + 16, 'text-anchor': 'middle'}, String(value))),
      s('text', {x: wide - 6, y: floor + 31, 'text-anchor': 'end'}, 'Speed of the hand, °/s'),
      s('text', {class: 'full', x: wide - 6, y: full - 6, 'text-anchor': 'end'}, (sens.rws / 100).toFixed(2)));
    mark(this.aim, 'd', bend(sens.zone));
    mark(this.cursor, 'd', bend(sens.own.cursor));
    mark(this.knee, 'd', `M${this.x(sens.zone / 100)} ${full}V${floor}`);
    this.steps(sens);
    this.point();
  }
  x(speed) { return round(LEFT + (this.wide - LEFT - 6) * speed / this.fast, 1); }
  y(rws) { return round(TALL - UNDER - (TALL - UNDER - TOP) * rws / this.high, 1); }
  /** The zone in six steps, on the line and in the table under it. */
  steps(sens) {
    const speeds = Array.from({length: 6}, (_, i) => sens.zone * (i + 1) / 6), all = speeds.map(speed => sens.at(speed).map(rws => rws / 100));
    this.dots.replaceChildren(...sens.zone ? speeds.map((speed, i) => s('circle', {cx: this.x(speed / 100), cy: this.y(all[i][0]), r: 4})) : []);
    const [hand, across, up] = this.rows.children, cells = (row, texts) => texts.forEach((text, i) => put(row.children[i + 1], text));
    cells(hand, speeds.map((speed, i) => `${round(speed / 100, 2)}${i === 5 ? '+' : ''}`));
    cells(across, all.map(([rws]) => rws.toFixed(2)));
    cells(up, all.map(([, rws]) => rws.toFixed(2)));
  }
  /** What a hand as fast as the place under the pointer gets, or what the line is about. */
  point(event) {
    const {sens} = this, box = this.svg.getBoundingClientRect(), speed = event ? round((event.clientX - box.x - LEFT) / (this.wide - LEFT - 6) * this.fast, 1) : -1;
    const on = speed >= 0 && speed <= this.fast;
    mark(this.over, 'hidden', !on);
    if (!on) return put(this.said, sens.zone ? `Below ${round(sens.zone / 100, 2)} °/s the gyro gets weaker, evenly down to nothing.` : 'No zone: the gyro is at full strength at any speed.');
    const [across, up] = sens.at(speed * 100), [cursor] = sens.at(speed * 100, sens.own.cursor), [hair, dot] = this.over.children;
    mark(hair, 'd', `M${this.x(speed)} ${TOP}V${this.y(0)}`);
    mark(dot, 'cx', this.x(speed));
    mark(dot, 'cy', this.y(across / 100));
    put(this.said, `At ${speed} °/s: ${[across, up].map(rws => (rws / 100).toFixed(2)).join(' sideways, ')} up and down. Cursor Gyro ${(cursor / 100).toFixed(2)}.`);
  }
}
