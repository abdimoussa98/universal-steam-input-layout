// What a sensitivity comes to: Aimlabs' own number in the dots Steam asks for, and the stick beside the gyro. Only sums,
// in the units of the layout files: RWS and the zone in hundredths, the stick in percent.

/** How many degrees Aimlabs turns for one count of a mouse, at a sensitivity of 1 and with the game profile Aimlabs. */
const YAW = 0.05;
/** As far as Steam's own sliders go. */
export const LIMITS = {rws: [0, 3000], dots: [1, 32000], zone: [0, 1500], stick: [10, 10000]};
/** A value as Steam's slider takes it. */
export const within = (kind, value) => Math.min(LIMITS[kind][1], Math.max(LIMITS[kind][0], Math.round(value)));
/** Preserve a layer's share of the normal speed, with the same bounds in preview and download. */
export const scaledStick = (value, normal, chosen) => within('stick', value * chosen / normal);

/** The mouse counts of a full turn, from what the menu of Aimlabs says. */
export const dotsFor = sens => 360 / (YAW * sens);
/** The shortest number to type into that menu that comes to these dots. */
export function sensFor(dots) {
  const exact = dotsFor(1) / dots;
  for (let digits = 0; digits < 6; digits++) {
    const short = Number(exact.toFixed(digits));
    if (short && Math.round(dotsFor(short)) === dots) return short;
  }
  return Number(exact.toPrecision(6));
}
/** Steam's Vertical/Horizontal Output Mixer, 0 to 800: how much is left of a horizontal turn and of a vertical one. In the middle both are whole. */
export const mixed = mixer => [800 - mixer, mixer].map(side => Math.min(1, Math.max(0, side / 400)));

/** What is tied to the gyro, by its box, and where the visitor's own ratio of it is kept: what it is at the layout's own RWS. */
const FOLLOWS = {keep: 'stick', keepZone: 'zone'}, KEPT = {stick: 'base', zone: 'slow'};
/** A stick that is pushed all the way, in the units of the layout files. */
const WHOLE = 32767;
/** The stick's dead zones, in percent of the way: nothing up to the inner, and full speed from the outer. As far as each goes, and what is left between them. */
const ZONES = {inner: [0, 80], outer: [20, 100]}, BETWEEN = 5;
const percent = way => Number((way / WHOLE * 100).toFixed(1));
const tenths = zone => Math.round(zone / 10) * 10;

export class Sensitivity {
  /** `own` is what the layout has, and `chosen` what the visitor made of it, with nothing in it that is still the layout's. */
  constructor(own, chosen = {}) {
    Object.assign(this, {own, chosen});
    // What an earlier visit kept: a zone as it was, whatever the RWS, and a value for each of the stick's three speeds.
    const {zone, stick} = chosen;
    delete chosen.zone;
    delete chosen.stick;
    if (zone !== undefined) this.type('zone', zone);
    if (stick?.[0]) chosen.base = stick[0];
  }
  get dots() { return this.chosen.dots ?? this.own.dots; }
  /** The layout's own dots as Aimlabs says them. In two digits, since what that leaves out is less than a hand can feel. */
  get built() { return (dotsFor(1) / this.own.dots).toFixed(2); }
  get sens() { return this.dots === this.own.dots ? this.built : String(sensFor(this.dots)); }
  get rws() { return this.chosen.rws ?? this.own.rws; }
  /** Whether the stick, and the zone, are tied to the gyro: then a change of one changes the other by as much. The stick goes with the dots either way, or another sens would change how fast it turns. */
  get keep() { return this.chosen.keep ?? true; }
  get keepZone() { return this.chosen.keepZone ?? true; }
  set(kind, value) {
    if (kind in FOLLOWS) return this.follow(kind, value);
    if (kind in KEPT) return (kind === 'zone' ? this.keepZone : this.keep) ? this.pull(kind, value) : this.type(kind, value);
    if (kind in ZONES) return this.reaching(kind, value);
    if (kind === 'sens') return this.set('dots', value === Number(this.built) ? this.own.dots : dotsFor(value));
    const next = within(kind, value);
    if (next === this.own[kind]) delete this.chosen[kind];
    else this.chosen[kind] = next;
  }
  get inner() { return this.chosen.inner ?? this.own.reach[0]; }
  get outer() { return this.chosen.outer ?? this.own.reach[1]; }
  /** Both dead zones in percent, as they are shown and typed. */
  get zones() { return {inner: percent(this.inner), outer: percent(this.outer)}; }
  /** A dead zone from a percentage. It stops short of the other one. */
  reaching(kind, value) {
    const [least, most] = ZONES[kind], {inner, outer} = this.zones, own = this.own.reach[kind === 'inner' ? 0 : 1];
    const next = kind === 'inner' ? Math.max(least, Math.min(most, outer - BETWEEN, value)) : Math.min(most, Math.max(least, inner + BETWEEN, value));
    if (percent(next / 100 * WHOLE) === percent(own)) delete this.chosen[kind];
    else this.chosen[kind] = Math.round(next / 100 * WHOLE);
  }
  /** How many times the layout's own each of them is, for what it goes with. */
  get factor() {
    const pace = this.rws / this.own.rws;
    return {stick: this.dots / this.own.dots * (this.keep ? pace : 1), zone: this.keepZone ? pace : 1};
  }
  /** The zone in which a small movement feels as it does in the layout, or as the visitor made it, at any RWS. In tenths of a degree, as it is shown. */
  get zone() {
    if (this.chosen.off) return 0;
    const zone = (this.chosen.slow ?? this.own.zone) * this.factor.zone;
    return zone === this.own.zone ? zone : within('zone', tenths(zone));
  }
  /** What each of the three comes to before Steam's limits: Base, and the two layers that turn faster, always by as much. */
  get wanted() {
    const times = (this.chosen.base ?? this.own.stick[0]) / this.own.stick[0] * this.factor.stick;
    return this.own.stick.map(value => value * times);
  }
  get stick() { return this.wanted.map(value => within('stick', value)); }
  /** The zone or the stick while it is tied: it goes as far as an RWS can take it, and all that is tied goes along. */
  pull(kind, value) {
    const next = within(kind, kind === 'zone' ? tenths(value) : value), {own, chosen} = this;
    if (kind === 'zone' && !next) return this.type(kind, 0);
    delete chosen.off;
    // Worked out from the layout's own each time, so that a slider that goes there and back ends where it began.
    const at = kind === 'zone' ? chosen.slow || own.zone : (chosen.base ?? own.stick[0]) * this.dots / own.dots;
    this.set('rws', own.rws * next / at);
  }
  /** The zone or the stick alone, by hand. No zone is no ratio, so the one from before is there again after it. */
  type(kind, value) {
    const next = within(kind, kind === 'zone' ? tenths(value) : value), now = () => kind === 'zone' ? this.zone : this.stick[0];
    if (kind === 'zone') {
      delete this.chosen.off;
      if (!next) return void (this.chosen.off = true);
    }
    delete this.chosen[KEPT[kind]];
    if (now() !== next) this.chosen[KEPT[kind]] = next / (this.factor[kind] || 1);
  }
  /** Tied or let go, what was typed stays as it is now, and the rest is worked out anew. */
  follow(box, keep) {
    const kind = FOLLOWS[box], typed = KEPT[kind] in this.chosen && !(kind === 'zone' && this.chosen.off), now = kind === 'zone' ? this.zone : this.stick[0];
    if (keep) delete this.chosen[box];
    else this.chosen[box] = false;
    if (typed) this.type(kind, now);
  }
  /** Whether Steam's limit cut the stick short, so that its three speeds no longer go together. */
  get capped() { return this.wanted.some(value => value < LIMITS.stick[0] - 0.5 || value > LIMITS.stick[1] + 0.5); }
  /** RWS, horizontal and vertical, for a hand this fast. The gyro weakens evenly below the zone. */
  at(speed) {
    const gain = this.zone ? Math.min(1, speed / this.zone) : 1;
    return mixed(this.own.mixer).map(share => this.rws * share * gain);
  }
  /** How far the stick has to go before it turns, before it turns at full speed, and before it turns faster: each a share of the whole way. */
  get reach() { return [this.inner, this.outer, this.own.reach[2]].map(way => way / WHOLE); }
  /** The stick, horizontal and vertical, pushed this share of the way. It rises evenly from where it starts, at the speed of Base. */
  pushed(share) {
    const [start, full] = this.reach, across = this.stick[0] * Math.min(1, Math.max(0, (share - start) / (full - start)));
    return [across, across * this.own.vertical[0] / 100];
  }
  /** The same all the way out, so many milliseconds after it got to its edge. */
  held(ms) {
    const step = ms < this.own.after ? 1 : 2;
    return [this.stick[step], this.stick[step] * this.own.vertical[step] / 100];
  }
  /** What goes into the files, or nothing where it is all as the layout has it. */
  get values() {
    const {own, rws, dots, zone, stick, inner, outer} = this;
    const same = rws === own.rws && dots === own.dots && zone === own.zone && stick.every((value, i) => value === own.stick[i]) && inner === own.reach[0] && outer === own.reach[1];
    return same ? null : {rws, dots, zone, stick, inner, outer, named: this.named};
  }
  /** What tells one such file from another: the two that matter always, and the others where they aren't what follows. */
  get named() {
    const {chosen, rws, dots, zone, stick, zones} = this;
    return [['rws', (rws / 100).toFixed(2)], ['dots', String(dots)],
      ...('slow' in chosen || chosen.off || !this.keepZone ? [['zone', String(zone / 100)]] : []), ...('base' in chosen || !this.keep ? [['stick', String(stick[0])]] : []),
      ...('inner' in chosen || 'outer' in chosen ? [['deadzone', `${zones.inner}-${zones.outer}`]] : [])];
  }
}
