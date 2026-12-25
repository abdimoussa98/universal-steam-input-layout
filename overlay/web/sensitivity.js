// What a sensitivity comes to: Aimlabs' own number in the dots Steam asks for, and the stick beside the gyro. Only sums,
// in the units of the layout files: RWS and the zone in hundredths, the stick in percent.

/** How many degrees Aimlabs turns for one count of a mouse, at a sensitivity of 1 and with the game profile Aimlabs. */
const YAW = 0.05;
/** As far as Steam's own sliders go. */
export const LIMITS = {rws: [0, 3000], dots: [1, 32000], zone: [0, 1500], stick: [10, 10000]};
const within = (kind, value) => Math.min(LIMITS[kind][1], Math.max(LIMITS[kind][0], Math.round(value)));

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

export class Sensitivity {
  /** `own` is what the layout has, and `chosen` what the visitor made of it, with nothing in it that is still the layout's. */
  constructor(own, chosen = {}) {
    Object.assign(this, {own, chosen});
  }
  get dots() { return this.chosen.dots ?? this.own.dots; }
  /** The layout's own dots as Aimlabs says them. In two digits, since what that leaves out is less than a hand can feel. */
  get built() { return (dotsFor(1) / this.own.dots).toFixed(2); }
  get sens() { return this.dots === this.own.dots ? this.built : String(sensFor(this.dots)); }
  get rws() { return this.chosen.rws ?? this.own.rws; }
  get zone() { return this.chosen.zone ?? this.own.zone; }
  /** Whether the stick goes with the gyro. It goes with the dots either way, or another sens would change how fast it turns. */
  get keep() { return this.chosen.keep ?? true; }
  set(kind, value) {
    if (kind === 'keep') return this.follow(value);
    if (kind === 'sens') return this.set('dots', value === Number(this.built) ? this.own.dots : dotsFor(value));
    const next = within(kind, value);
    if (next === this.own[kind]) delete this.chosen[kind];
    else this.chosen[kind] = next;
  }
  /** How much faster than the layout's own the stick has to be. */
  get factor() { return this.dots / this.own.dots * (this.keep ? this.rws / this.own.rws : 1); }
  /** What each of the three comes to before Steam's limits: Base, and the two layers that turn faster. */
  get wanted() { return this.own.stick.map((value, i) => (this.chosen.stick?.[i] ?? value) * this.factor); }
  get stick() { return this.wanted.map(value => within('stick', value)); }
  /** A stick value by hand. From here on it follows as the others do. */
  type(index, value) {
    const stick = this.chosen.stick ?? this.own.stick.map(() => null);
    stick[index] = within('stick', value) / (this.factor || 1);
    this.chosen.stick = stick;
  }
  /** What was typed stays as it is now, and the rest is worked out anew. */
  follow(keep) {
    const typed = this.stick;
    if (keep) delete this.chosen.keep;
    else this.chosen.keep = false;
    this.chosen.stick?.forEach((value, i) => { if (value !== null) this.type(i, typed[i]); });
  }
  /** Whether Steam's limit cut the stick short, so that its three speeds no longer go together. */
  get capped() { return this.wanted.some(value => value < LIMITS.stick[0] - 0.5 || value > LIMITS.stick[1] + 0.5); }
  /** A zone for this RWS in which a small movement feels as it does in the layout. In tenths of a degree, as it is shown. */
  get suggested() { return within('zone', Math.round(this.own.zone * this.rws / this.own.rws / 10) * 10); }
  /** RWS, horizontal and vertical, for a hand this fast. The gyro weakens evenly below the zone. */
  at(speed, zone = this.zone) {
    const gain = zone ? Math.min(1, speed / zone) : 1;
    return mixed(this.own.mixer).map(share => this.rws * share * gain);
  }
  /** What goes into the files, or nothing where it is all as the layout has it. */
  get values() {
    const {own, rws, dots, zone, stick} = this;
    const same = rws === own.rws && dots === own.dots && zone === own.zone && stick.every((value, i) => value === own.stick[i]);
    return same ? null : {rws, dots, zone, stick, named: this.named};
  }
  /** What tells one such file from another: the two that matter always, and the others where they aren't what follows. */
  get named() {
    const {own, chosen, rws, dots, zone, stick} = this;
    return [['rws', (rws / 100).toFixed(2)], ['dots', String(dots)],
      ...(zone === own.zone ? [] : [['zone', String(zone / 100)]]), ...(chosen.stick || !this.keep ? [['stick', stick.join('-')]] : [])];
  }
}
