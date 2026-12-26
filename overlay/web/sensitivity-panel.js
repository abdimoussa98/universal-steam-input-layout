// The page Sensitivity: the numbers to choose, what they come to, and where Steam has them.
import {h, mark, put, remember, remembered} from './dom.js';
import {LIMITS, Sensitivity, mixed} from './sensitivity.js';
import {inName, inTitle, suffixFrom} from './sensitivity-file.js';
import {Dial, ZoneLine} from './sensitivity-pictures.js';

/** RWS from one end of its slider to the other. Each step is as large a change as the next, so that the usual ones have the most room. */
const [SLOW, QUICK] = [50, 3000];
const slide = {
  rws: {to: at => SLOW * (QUICK / SLOW) ** at, from: rws => Math.log(Math.max(SLOW, rws) / SLOW) / Math.log(QUICK / SLOW)},
  zone: {to: at => Math.round(at * LIMITS.zone[1] / 10) * 10, from: zone => zone / LIMITS.zone[1]},
};
const plain = hundredths => String(Number((hundredths / 100).toFixed(2)));
const both = (rws, mixer) => mixed(mixer).map(share => (rws * share / 100).toFixed(2));
/** Steam's 3DOF to 2D Conversion Styles, by their numbers in the layout. */
const STYLES = [['Yaw', 'only turning moves the aim horizontally'], ['Roll', 'only leaning moves the aim horizontally'], ['Yaw + Roll', 'turning and leaning both move the aim horizontally, and add up'],
  ['Local Space', 'all of it goes by the controller, however it is held'], ['Player Space', 'turning and leaning both move the aim horizontally, measured from gravity'], ['World Space', 'all of it is measured from gravity'],
  ['Laser Pointer', 'the controller points at the screen']];
const times = n => `${Number(n.toFixed(2))}×`;

export class SensitivityPanel {
  constructor(find, download) {
    this.find = name => find(`sens-${name}`);
    this.chosen = JSON.parse(remembered('sensitivity') ?? '{}');
    this.dials = [new Dial(this.find('across'), false), new Dial(this.find('up'), true)];
    this.line = new ZoneLine(find);
    this.suffix = remembered('sensitivity-suffix') ?? '';
    this.find('reset').addEventListener('click', () => { this.chosen = {}; this.name(''); this.begin(this.sens.own); });
    this.find('download').addEventListener('click', () => { if (this.unnamed) this.ask(); else download(); });
    this.find('suffix').addEventListener('input', event => { this.name(event.target.value); this.naming(); });
    this.find('suffix').addEventListener('change', () => this.show(true));
    this.find('suggest').addEventListener('click', () => this.change('zone', this.sens.suggested));
    this.find('keep').addEventListener('change', event => this.change('keep', event.target.checked));
    this.number('sens', value => value > 0 && this.change('sens', value));
    this.number('dots', value => this.change('dots', value));
    for (const kind of ['rws', 'zone']) {
      this.number(kind, value => this.change(kind, value * 100));
      this.find(`${kind}-slide`).addEventListener('input', event => this.change(kind, slide[kind].to(event.target.value / 1000)));
    }
    for (const index of [0, 1, 2]) this.number(`stick-${index}`, value => { this.sens.type(index, value); this.show(); });
  }
  /** A field to type a number in. What is typed counts at once, and is put in order when the field is left. */
  number(name, use) {
    const field = this.find(name);
    field.addEventListener('input', () => { if (field.value !== '') use(Number(field.value)); });
    field.addEventListener('change', () => this.show(true));
  }
  /** `styles` has a name, a variant and the conversion style of each layout. */
  load(own, styles) {
    for (const kind of ['rws', 'zone']) this.find(`${kind}-slide`).style.setProperty('--own', slide[kind].from(own[kind]).toFixed(4));
    this.styles(styles);
    this.begin(own);
  }
  begin(own) {
    this.sens = new Sensitivity(own, this.chosen);
    this.show(true);
  }
  /** Which controllers turn by which style, and which variant where a controller's two differ. */
  styles(all) {
    const by = new Map();
    for (const [name, variant, style] of all) {
      const both = all.every(other => other[0] !== name || other[2] === style);
      by.set(style, (by.get(style) ?? new Set()).add(both ? name : `${name} (${variant})`));
    }
    this.find('styles').replaceChildren(...[...by].map(([style, names]) => h('li', {}, h('b', {}, STYLES[style][0]), ` on ${[...names].join(' and ')}: ${STYLES[style][1]}.`)));
  }
  change(kind, value) {
    this.sens.set(kind, value);
    this.show();
  }
  /** What goes into the files, with the suffix for their names. That is empty until there is one. */
  get values() { return this.sens.values && {...this.sens.values, suffix: this.suffix}; }
  /** Whether the numbers are changed and have no suffix yet, without which none of it can be downloaded. */
  get unnamed() { return Boolean(this.sens.values) && !this.suffix; }
  name(typed) {
    this.suffix = suffixFrom(typed);
    remember('sensitivity-suffix', this.suffix);
    this.asked = false;
  }
  /** Go to the field for the suffix, which is what is missing. */
  ask() {
    this.asked = true;
    this.naming();
    this.find('suffix').focus();
  }
  naming() {
    const {find, suffix, unnamed} = this, field = find('suffix');
    mark(field, 'disabled', !this.sens.values);
    mark(field, 'aria-invalid', unnamed && this.asked && 'true');
    mark(find('suffix-note'), 'data-needed', unnamed);
    put(find('suffix-note'), !this.sens.values ? 'A layout with changed numbers needs one. As it comes, it keeps its own name.'
      : unnamed ? 'You changed the layout, so it needs a suffix before you can download it.'
        : `The title in Steam ends in “${inTitle(suffix).trim()}”, and the file name in “${inName(suffix)}.vdf”.`);
  }
  /** `all` puts even the field that is being typed in as it is kept. */
  show(all = false) {
    const {sens, find} = this, {own, stick} = sens;
    const field = (name, value) => { const node = find(name); if (all || node !== document.activeElement) node.value = value; };
    remember('sensitivity', JSON.stringify(sens.chosen));
    field('sens', sens.sens);
    field('dots', sens.dots);
    for (const kind of ['rws', 'zone']) {
      field(kind, kind === 'rws' ? (sens.rws / 100).toFixed(2) : plain(sens.zone));
      const slider = find(`${kind}-slide`);
      slider.value = slide[kind].from(sens[kind]) * 1000;
      mark(slider, 'aria-valuetext', plain(sens[kind]));
    }
    stick.forEach((value, i) => field(`stick-${i}`, value));
    find('keep').checked = sens.keep;
    field('suffix', this.suffix);
    this.naming();
    mark(find('reset'), 'disabled', !Object.keys(sens.chosen).length);
    this.notes(sens);
    this.steps(sens);
    both(sens.rws, own.mixer).forEach((rws, i) => this.dials[i].update(rws * 100));
    this.line.update(sens);
  }
  notes({own, rws, dots, zone, suggested, capped, stick}) {
    const {find} = this, [across, up] = both(rws, own.mixer), pointer = rws * dots / own.rws / own.dots;
    put(find('dots-note'), dots === LIMITS.dots[1] ? 'Steam stops at 32,000 dots, so a lower sens can’t be matched.' : 'The two are one number. Dots are the mouse counts that a full turn takes.');
    put(find('rws-note'), `${across} horizontal, ${up} vertical.`);
    mark(find('suggest'), 'hidden', suggested === zone);
    put(find('suggest'), `Use ${plain(suggested)} °/s, which goes with RWS ${plain(rws)}`);
    mark(find('capped'), 'hidden', !capped);
    mark(find('cursor-note'), 'hidden', Math.abs(pointer - 1) < 0.005);
    put(find('cursor-note'), `Cursor Gyro goes by the same RWS and dots, so with these its pointer is ${times(pointer)} as fast.`);
    // Vertical is a share of the number above it, and in the layout it comes to the same in all three.
    const vertical = stick.map((value, i) => Math.round(value * own.vertical[i] / 100));
    vertical.forEach((value, i) => put(find(`vertical-${i}`), `Vertical ${own.vertical[i]}%: ${value}`));
    put(find('stick-note'), vertical.every(value => Math.abs(value - vertical[0]) <= 1) ? 'A ramp-up is faster horizontally only. Vertical stays the same.' : 'Each vertical is Steam’s Vertical Scale, a share of the number above it.');
  }
  /** Where Steam has each of them, with what is chosen now. */
  steps({own, built, rws, dots, stick}) {
    const {find} = this, told = {'built-sens': built, built: both(own.rws, own.mixer)[0], 'built-up': both(own.rws, own.mixer)[1], 'at-dots': dots, 'at-rws': (rws / 100).toFixed(2), 'at-mixer': `${(own.mixer - 400) / 4}%`.replace('-', '−')};
    const [across, up] = mixed(own.mixer);
    told['at-share'] = `${Math.round(up / across * 100)}%`;
    for (const [name, text] of Object.entries(told)) put(find(name), String(text));
    stick.forEach((value, i) => put(find(`at-stick-${i}`), i ? `${value}, ${times(value / stick[0])} Base` : String(value)));
    put(find('at-vertical'), own.vertical.slice(1).join(' and '));
  }
}
