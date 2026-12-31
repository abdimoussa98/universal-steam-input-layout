// The page Sensitivity: the numbers to choose, what they come to, and where Steam has them.
import {h, mark, press, put} from './dom.js';
import {LIMITS, Sensitivity, mixed} from './sensitivity.js';
import {Dial, StickCurve, ZoneLine} from './sensitivity-pictures.js';

/** What a slider says from one end to the other. Each step of these is as large a change as the next, so that the usual ones have the most room. */
const LIST = new Intl.ListFormat('en-GB');
const evenly = (least, most) => ({to: at => least * (most / least) ** at, from: value => Math.min(1, Math.log(Math.max(least, value) / least) / Math.log(most / least))});
const slide = {
  rws: evenly(50, 3000),
  stick: evenly(15, 1500),
  inner: {to: at => Math.round(at * 100), from: way => way / 100},
  outer: {to: at => Math.round(at * 100), from: way => way / 100},
  zone: {to: at => Math.round(at * LIMITS.zone[1] / 10) * 10, from: zone => zone / LIMITS.zone[1]},
};
const SLIDERS = ['rws', 'zone', 'stick', 'inner', 'outer'], UNIT = {rws: 100, zone: 100, stick: 1, inner: 1, outer: 1};
const BOXES = [['keep', 'keep'], ['keep-zone', 'keepZone']];
const plain = hundredths => String(Number((hundredths / 100).toFixed(2)));
/** What each slider is at, and how that is written. */
const reading = ({rws, zone, stick, zones: {inner, outer}}) => ({rws: [rws, (rws / 100).toFixed(2)], zone: [zone, plain(zone)], stick: [stick[0], String(stick[0])], inner: [inner, String(inner)], outer: [outer, String(outer)]});
const both = (rws, mixer) => mixed(mixer).map(share => (rws * share / 100).toFixed(2));
/** Steam's 3DOF to 2D Conversion Styles, by their numbers in the layout. */
const STYLES = [['Yaw', 'only turning moves the aim horizontally'], ['Roll', 'only leaning moves the aim horizontally'], ['Yaw + Roll', 'turning and leaning both move the aim horizontally, and add up'],
  ['Local Space', 'all of it goes by the controller, however it is held'], ['Player Space', 'turning and leaning both move the aim horizontally, measured from gravity'], ['World Space', 'all of it is measured from gravity'],
  ['Laser Pointer', 'the controller points at the screen']];
const times = n => `${Number(n.toFixed(2))}×`;

/** The two editors share controls and arithmetic. Each owns its choices. */
class SensitivityInputs {
  constructor(find, prefix) {
    this.find = name => find(`${prefix}-${name}`);
    this.chosen = {};
    this.find('reset').addEventListener('click', () => { this.chosen = {}; this.begin(this.sens.own); this.changed?.(this.values); });
    for (const [box, kind] of BOXES) this.find(box).addEventListener('change', event => this.change(kind, event.target.checked));
    this.number('sens', value => value > 0 && this.change('sens', value));
    this.number('dots', value => this.change('dots', value));
    for (const kind of SLIDERS) {
      this.number(kind, value => this.change(kind, value * UNIT[kind]));
      this.find(`${kind}-slide`).addEventListener('input', event => this.change(kind, slide[kind].to(event.target.value / 1000)));
    }
  }
  /** A field to type a number in. What is typed counts at once, and is put in order when the field is left. */
  number(name, use) {
    const field = this.find(name);
    field.addEventListener('input', () => { if (field.value !== '') use(Number(field.value)); });
    field.addEventListener('change', () => this.show(true));
  }
  load(own) {
    const built = reading(new Sensitivity(own));
    for (const kind of SLIDERS) this.find(`${kind}-slide`).style.setProperty('--own', slide[kind].from(built[kind][0]).toFixed(4));
    this.begin(own);
  }
  copyFrom(other) {
    this.chosen = {...other.chosen};
    this.begin(other.sens.own);
  }
  begin(own) {
    this.sens = new Sensitivity(own, this.chosen);
    this.show(true);
  }
  change(kind, value) {
    this.sens.set(kind, value);
    this.show();
    this.changed?.(this.values);
  }
  /** What goes into the files, or nothing where all is as the layout has it. */
  get values() { return this.sens.values; }
  /** `all` puts even the field that is being typed in as it is kept. */
  show(all = false) {
    const {sens, find} = this;
    const field = (name, value) => { const node = find(name); if (all || node !== document.activeElement) node.value = value; };
    field('sens', sens.sens);
    field('dots', sens.dots);
    const now = reading(sens);
    for (const kind of SLIDERS) {
      const [value, text] = now[kind], slider = find(`${kind}-slide`);
      field(kind, text);
      slider.value = slide[kind].from(value) * 1000;
      mark(slider, 'aria-valuetext', text);
    }
    for (const [box, kind] of BOXES) find(box).checked = sens[kind];
    mark(find('reset'), 'disabled', !Object.keys(sens.chosen).length);
  }
}

export class SensitivityPanel extends SensitivityInputs {
  constructor(find, download) {
    super(find, 'sens');
    this.dials = [new Dial(this.find('across'), false), new Dial(this.find('up'), true)];
    this.pictures = [new ZoneLine(find), new StickCurve(find)];
    const cases = [...this.find('case').children];
    const outcomes = [
      ['Gyro pauses', 'If you’re aiming without a button, gyro pauses through both speed increases. Hold already needs a button to aim.'],
      ['Gyro keeps aiming', 'Hold a mouse button before full tilt. Both increases still occur while you aim.'],
      ['No speed ramps', 'Neither extra speed layer engages. Mod 0 and Mod 1 use half of Base. Held Gyro Cursor may also activate.']
    ];
    cases.forEach((button, i) => button.onclick = () => {
      cases.forEach((item, j) => press(item, i === j));
      mark(this.find('ramps'), 'data-blocked', i === 2);
      const [title, body] = this.find('turn').children;
      put(title, outcomes[i][0]);
      put(body, outcomes[i][1]);
    });
    cases[0].click();
    this.find('download').addEventListener('click', download);
  }
  /** `styles` has a name, which of its layouts it is and the conversion style of each layout. */
  load(own, styles) {
    this.styles(styles);
    super.load(own);
  }
  /** Which controllers turn by which style, and which layout where a controller's own differ. */
  styles(all) {
    const by = new Map();
    for (const [name, variant, style] of all) {
      const both = all.every(other => other[0] !== name || other[2] === style);
      by.set(style, (by.get(style) ?? new Set()).add(both ? name : `${name} (${variant})`));
    }
    this.find('styles').replaceChildren(...[...by].map(([style, names]) => h('li', {}, h('b', {}, STYLES[style][0]), ` on ${LIST.format([...names])}: ${STYLES[style][1]}.`)));
  }
  show(all = false) {
    super.show(all);
    const {sens} = this, {own} = sens;
    this.notes(sens);
    [...this.find('ramps').children].forEach((bar, i) => {
      bar.style.setProperty('--height', 100 * sens.stick[i] / sens.stick[2] + '%');
      put(bar.firstElementChild, sens.stick[i] + '%');
    });
    this.steps(sens);
    both(sens.rws, own.mixer).forEach((rws, i) => this.dials[i].update(rws * 100));
    for (const picture of this.pictures) picture.update(sens);
  }
  notes({own, rws, dots, zone, keep, keepZone, capped, stick}) {
    const {find} = this, [across, up] = both(rws, own.mixer), pointer = rws * dots / own.rws / own.dots;
    put(find('dots-note'), dots === LIMITS.dots[1] ? 'Steam stops at 32,000 dots, so a lower sens can’t be matched.' : 'The two are one number. Dots are the mouse counts that a full turn takes.');
    put(find('rws-note'), `${across} horizontal, ${up} vertical.`);
    put(find('zone-note'), keepZone ? 'Moving the zone moves the RWS by as much, and the other way round, so fine aim feels the same.' : `The zone stays at ${plain(zone)} °/s, so a higher RWS makes fine aim faster too.`);
    mark(find('capped'), 'hidden', !capped);
    mark(find('cursor-note'), 'hidden', Math.abs(pointer - 1) < 0.005);
    put(find('cursor-note'), `Gyro Cursor goes by the same RWS and dots, so with these its pointer is ${times(pointer)} as fast.`);
    put(find('stick-note'), `Turning ramps follow the stick setting at ${stick[1]}% and ${stick[2]}%.${keep ? ' Changing stick speed changes RWS by the same proportion and vice versa.' : ' Dots per turn still affect stick speed when untied.'}`);
  }
  /** Where Steam has each of them, with what is chosen now. */
  steps({own, inner, outer, built, rws, dots, zone, stick, wanted, capped}) {
    const {find} = this, told = {'built-sens': built, built: both(own.rws, own.mixer)[0], 'built-up': both(own.rws, own.mixer)[1], 'at-dots': dots, 'at-rws': (rws / 100).toFixed(2), 'at-zone': plain(zone), 'at-inner': inner, 'at-outer': outer, 'at-mixer': `${(own.mixer - 400) / 4}%`.replace('-', '−')};
    const [across, up] = mixed(own.mixer);
    told['at-share'] = `${Math.round(up / across * 100)}%`;
    for (const [name, text] of Object.entries(told)) put(find(name), String(text));
    stick.forEach((value, i) => put(find(`at-stick-${i}`), i ? `${value}, ${times(capped ? value / stick[0] : wanted[i] / wanted[0])} Base` : String(value)));
    put(find('at-vertical'), own.vertical.slice(1).join(' and '));
  }
}

class DownloadInputs extends SensitivityInputs {
  preferCustom = false;

  selectCustom(on) {
    this.preferCustom = on;
  }
}

/** Reuse the Guide's units, limits and labels without its figures or notes. */
export function downloadInputs(find) {
  const fields = find('file-fields');
  const copy = node => {
    const clone = node.cloneNode(true);
    for (const input of clone.querySelectorAll('input')) input.id = input.id.replace('sens-', 'file-');
    return clone;
  };
  fields.querySelector('.game').replaceWith(copy(find('sens-sens').closest('.game')));
  const grid = fields.querySelector('.adjustments');
  for (const kind of SLIDERS) {
    const slider = find(`sens-${kind}-slide`);
    const label = slider.labels[0].cloneNode(true);
    label.htmlFor = `file-${kind}-slide`;
    const unit = {rws: 'RWS', zone: '°/s', stick: '%', inner: '%', outer: '%'};
    label.querySelector('span').textContent = `(${unit[kind]})`;
    const row = h('div', {}, label, copy(slider.closest('.set')));
    if (kind === 'zone' || kind === 'stick') {
      row.append(copy(find(kind === 'zone' ? 'sens-keep-zone' : 'sens-keep').closest('label')));
    }
    grid.append(row);
  }
  return new DownloadInputs(find, 'file');
}
