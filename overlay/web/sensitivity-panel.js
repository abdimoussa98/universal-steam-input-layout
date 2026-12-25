// The sensitivity section under the playground: the numbers to choose, what they come to, and where Steam has them.
import {glide, h, mark, put, remember, remembered} from './dom.js';
import {GAMES, LIMITS, Sensitivity, dotsFor, mixed, sensFor} from './sensitivity.js';
import {Dial, ZoneLine} from './sensitivity-pictures.js';

/** RWS from one end of its slider to the other. Each step is as large a change as the next, so that the usual ones have the most room. */
const [SLOW, QUICK] = [50, 3000];
const slide = {
  rws: {to: at => SLOW * (QUICK / SLOW) ** at, from: rws => Math.log(Math.max(SLOW, rws) / SLOW) / Math.log(QUICK / SLOW)},
  zone: {to: at => Math.round(at * LIMITS.zone[1] / 10) * 10, from: zone => zone / LIMITS.zone[1]},
};
const plain = hundredths => String(Number((hundredths / 100).toFixed(2)));
const both = (rws, mixer) => mixed(mixer).map(share => (rws * share / 100).toFixed(2));
const times = n => `${Number(n.toFixed(2))}×`;

export class SensitivityPanel {
  constructor(find, download) {
    this.find = name => find(`sens-${name}`);
    this.node = find('sensitivity');
    this.chosen = JSON.parse(remembered('sensitivity') ?? '{}');
    this.dials = [new Dial(this.find('across'), false), new Dial(this.find('up'), true)];
    this.line = new ZoneLine(find);
    this.find('game').append(...Object.entries(GAMES).map(([id, [name]]) => h('option', {value: id}, name)), h('option', {value: 'other'}, 'Another game'));
    this.find('reset').addEventListener('click', () => { this.chosen = {}; this.load(this.sens.own); });
    this.find('download').addEventListener('click', download);
    this.find('suggest').addEventListener('click', () => this.change('zone', this.sens.suggested));
    this.find('keep').addEventListener('change', event => this.change('keep', event.target.checked));
    this.find('game').addEventListener('change', event => this.change('game', event.target.value));
    this.number('sens', value => value > 0 && this.change('dots', dotsFor(this.sens.game, value)));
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
  load(own) {
    this.sens = new Sensitivity(own, this.chosen);
    for (const kind of ['rws', 'zone']) this.find(`${kind}-slide`).style.setProperty('--own', slide[kind].from(own[kind]).toFixed(4));
    this.show(true);
  }
  change(kind, value) {
    this.sens.set(kind, value);
    this.show();
  }
  get values() { return this.sens.values; }
  look() {
    this.node.focus({preventScroll: true});
    this.node.scrollIntoView({block: 'start', behavior: glide()});
  }
  /** `all` puts even the field that is being typed in as it is kept. */
  show(all = false) {
    const {sens, find} = this, {own, stick} = sens;
    const field = (name, value) => { const node = find(name); if (all || node !== document.activeElement) node.value = value; };
    remember('sensitivity', JSON.stringify(sens.chosen));
    find('game').value = sens.game;
    mark(find('sens').parentNode, 'hidden', !GAMES[sens.game]);
    if (GAMES[sens.game]) field('sens', sensFor(sens.game, sens.dots));
    field('dots', sens.dots);
    for (const kind of ['rws', 'zone']) {
      field(kind, kind === 'rws' ? (sens.rws / 100).toFixed(2) : plain(sens.zone));
      const slider = find(`${kind}-slide`);
      slider.value = slide[kind].from(sens[kind]) * 1000;
      mark(slider, 'aria-valuetext', plain(sens[kind]));
    }
    stick.forEach((value, i) => field(`stick-${i}`, value));
    find('keep').checked = sens.keep;
    mark(find('reset'), 'disabled', !Object.keys(sens.chosen).length);
    this.notes(sens);
    this.steps(sens);
    both(sens.rws, own.mixer).forEach((rws, i) => this.dials[i].update(rws * 100));
    this.line.update(sens);
  }
  notes({own, rws, dots, zone, suggested, capped}) {
    const {find} = this, [across, up] = both(rws, own.mixer), pointer = rws * dots / own.rws / own.dots;
    put(find('dots-note'), dots === LIMITS.dots[1] ? 'Steam stops at 32,000 dots, so a lower sens can’t be matched.' : 'The two are one number: how many mouse counts, or dots, the game takes for a full turn.');
    put(find('rws-note'), `${across} sideways, ${up} up and down.`);
    mark(find('suggest'), 'hidden', suggested === zone);
    put(find('suggest'), `Use ${plain(suggested)} °/s, which goes with RWS ${plain(rws)}`);
    mark(find('capped'), 'hidden', !capped);
    put(find('zone-key'), `Aiming, full from ${plain(zone)} °/s`);
    put(find('cursor-key'), `Cursor Gyro, always ${plain(own.cursor)} °/s`);
    put(find('cursor-note'), `The pointer in Cursor Gyro goes by the same RWS and dots${Math.abs(pointer - 1) < 0.005 ? '' : `, so with these it is ${times(pointer)} as fast`}. Its zone and its small steps never change.`);
  }
  /** Where Steam has each of them, with what is chosen now. */
  steps({own, rws, dots, stick}) {
    const {find} = this, told = {built: both(own.rws, own.mixer)[0], 'built-up': both(own.rws, own.mixer)[1], 'at-dots': dots, 'at-rws': (rws / 100).toFixed(2), 'at-mixer': `${(own.mixer - 400) / 4}%`.replace('-', '−')};
    for (const [name, text] of Object.entries(told)) put(find(name), String(text));
    stick.forEach((value, i) => put(find(`at-stick-${i}`), i ? `${value}, ${times(value / stick[0])} Base` : String(value)));
    put(find('at-vertical'), own.vertical.slice(1).join(' and '));
  }
}
