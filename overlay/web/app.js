// The page: one loop that asks the layout how things stand and shows it. Nothing here decides what a press means.
import {h, mark, press, put, touch} from './dom.js';
import {Controller, ownerOf} from './controller.js';
import {paintEvents, paintLabels, paintState} from './paint.js';
import {installHands} from './hands.js';
import {Panels} from './panels.js';
import {Lookup} from './lookup.js';
import {Outputs} from './outputs.js';
import {Tilt} from './tilt.js';
import {Keep, Sides, Size} from './sides.js';
import {cancelSound, enableSound, tick} from './sound.js';

const find = id => document.getElementById(id);
const titles = {ibex: 'Steam Controller', neptune: 'Steam Deck', dse: 'DualSense Edge'};
/** The slider's right end is full speed, and each step to the left is half as fast. */
const FULL = 6;
const fraction = scale => scale === 1 ? '1×' : `1/${scale}×`;

export class Page {
  constructor(app) {
    this.app = app;
    this.frame = this.frame.bind(this);
    this.seen = {labels: -1, event: 0, epoch: -1};
    this.panels = new Panels(find);
    this.lookup = new Lookup(find, app);
    this.outputs = new Outputs(find, subject => this.lookup.show(subject));
    this.stage = find('stage');
    this.sides = new Sides(find);
    this.size = new Size(find, this.sides);
    this.keep = new Keep(find);
    this.tilt = new Tilt(find, app, () => this.wake());
    this.release = installHands(this.stage, {app, controller: () => this.controller, keeping: () => this.keep.use(), wake: () => this.wake()});
    this.pickers();
    this.buttons();
    this.looking();
    this.load();
    addEventListener('blur', () => { this.release(); this.wake(); });
    addEventListener('resize', () => this.draw());
    document.addEventListener('visibilitychange', () => {
      if (document.hidden) this.release();
      else this.app.wake();
      this.wake();
    });
    this.wake();
  }
  /** The chosen layout is another one: draw its controller and read its labels afresh. */
  load() {
    this.catalog = JSON.parse(this.app.catalog());
    const {layouts, selection, recipes} = this.catalog, layout = layouts[selection];
    this.seen = {labels: -1, event: 0, epoch: -1};
    this.base = JSON.parse(this.app.layer_labels('base'));
    this.draw();
    this.lookup.forget(this.controller);
    this.coloured = 0;
    for (const node of find('controllers').children) press(node, node.dataset.controller === layout.controller);
    for (const node of find('variants').children) press(node, node.dataset.variant === layout.variant);
    put(find('version'), layout.tag);
    find('recipes').replaceChildren(...recipes.map(({name, how}, i) => h('li', {}, h('button', {type: 'button', 'data-recipe': i, title: how, onclick: () => { this.sides.look(); this.act('play', i); }}, name))));
  }
  /** Put up the drawing for this controller and this screen, unless it is up already. */
  draw() {
    const {layouts, selection} = this.catalog, name = layouts[selection].controller, {form} = this.sides;
    if (this.controller?.name === name && this.controller.form === form) return;
    this.release();
    this.controller = new Controller(name, form);
    this.stage.replaceChildren(this.controller.body);
    mark(this.stage, 'data-controller', name);
    this.sides.load(this.controller);
    this.seen.labels = -1;
    this.wake();
  }
  choose(change) {
    const {layouts, selection} = this.catalog, wanted = {...layouts[selection], ...change};
    const index = layouts.findIndex(l => l.controller === wanted.controller && l.variant === wanted.variant);
    if (index < 0 || index === selection) return;
    this.release();
    this.app.choose(index);
    this.load();
    this.wake();
  }
  act(name, ...values) {
    this.app[name](...values);
    this.wake();
  }
  pickers() {
    const {layouts} = JSON.parse(this.app.catalog());
    const each = name => [...new Set(layouts.map(l => l[name]))];
    find('controllers').append(...each('controller').map(name => h('button', {type: 'button', 'data-controller': name, onclick: () => this.choose({controller: name})}, titles[name] ?? name)));
    find('variants').append(...each('variant').map(name => h('button', {type: 'button', 'data-variant': name, onclick: () => this.choose({variant: name})}, name[0].toUpperCase() + name.slice(1))));
  }
  buttons() {
    const on = (id, act) => find(id).addEventListener('click', act);
    on('pause', () => { cancelSound(); this.act('pause', !this.view.paused); });
    find('speed').addEventListener('input', event => this.act('scale', 2 ** (FULL - event.target.value)));
    on('step', () => this.act('step'));
    on('replay', () => this.act('replay'));
    on('reset', () => { cancelSound(); this.release(); this.act('reset'); });
    on('sound', () => {
      const next = find('sound').getAttribute('aria-pressed') !== 'true';
      press(find('sound'), next);
      enableSound(next);
    });
    on('connect', () => this.act(this.view.input.source ? 'disconnect' : 'connect'));
    on('calibrate', () => this.act('calibrate'));
    on('gyro-thumb', () => this.act('aim'));
    on('download', () => window.openLayoutDownloads());
    find('device').addEventListener('change', event => this.act('select', event.target.value || undefined));
  }
  /** Point at a control to read it on every layer. */
  looking() {
    const look = event => {
      const on = ownerOf(event.target);
      if (on) this.lookup.show({control: on.id});
    };
    this.stage.addEventListener('pointerover', event => { if (event.buttons === 0) look(event); });
    this.stage.addEventListener('pointerdown', look);
    this.stage.addEventListener('focusin', look);
  }
  wake() {
    clearTimeout(this.sleeping);
    if (!this.coming) this.coming = requestAnimationFrame(this.frame);
  }
  frame() {
    this.coming = 0;
    const view = JSON.parse(this.app.frame(performance.now(), this.seen.labels, this.seen.event));
    this.view = view;
    if (view.epoch !== this.seen.epoch) this.controller.flights.replaceChildren();
    this.seen.epoch = view.epoch;
    this.show(view);
    this.seen.event = view.sequence;
    this.seen.labels = view.revision;
    const reading = this.lookup.read(view.chips);
    this.lookup.draw(view.chips);
    if (!reading && this.coloured !== this.lookup.layers.size) {
      this.coloured = this.lookup.layers.size;
      this.outputs.colour(id => this.lookup.layerOf(id));
    }
    // Nothing moves by itself any more: look again now and then for a controller being plugged in.
    if (view.still && !reading) this.sleeping = setTimeout(() => this.wake(), 200);
    else this.wake();
  }
  show(view) {
    if (view.labels) paintLabels(this.controller, view.labels, this.base);
    paintState(this.controller, view);
    paintEvents(this.controller, view.events);
    this.panels.update(view, this.controller);
    this.outputs.update(view);
    this.tilt.update(this.controller, view);
    this.sides.follow(view);
    this.chips(view.chips);
    this.controls(view);
    if (!view.paused) for (const event of view.events) if (['haptic', 'beep', 'gyro_tick'].includes(event.kind)) tick(event.at, view.scale, event.kind);
  }
  chips(chips) {
    const bar = find('chips');
    if (bar.children.length !== chips.length) {
      bar.replaceChildren(...chips.map(({goal}) => h('button', {type: 'button', 'data-goal': goal, 'data-tone': goal, onclick: () => this.act('goto', goal)}, h('b'), h('span'))));
    }
    chips.forEach(({name, how, possible, active}, i) => {
      const node = bar.children[i];
      put(node.children[0], name);
      put(node.children[1], how);
      node.disabled = !possible;
      press(node, active);
    });
  }
  controls(view) {
    find('speed').value = FULL - Math.log2(view.scale);
    mark(find('speed'), 'aria-valuetext', view.scale === 1 ? 'Full speed' : `${view.scale} times slower`);
    put(find('speed-now'), fraction(view.scale));
    press(find('pause'), view.paused);
    put(find('pause'), view.paused ? 'Resume' : 'Pause');
    find('replay').disabled = !view.recorded || view.live;
    for (const node of find('recipes').children) press(node.firstChild, view.recipe === Number(node.firstChild.dataset.recipe));
    const {source, devices, remote, status, reporting, error} = view.input, device = find('device');
    put(find('connect'), source ? 'Disconnect' : 'Connect a controller');
    // A phone has no way to read a controller's own reports, so there is nothing to connect there.
    find('connect').hidden = remote || (!navigator.hid && touch.matches);
    const names = devices.map(([id, name]) => `${id} ${name}`).join('\n');
    if (device.dataset.names !== names) {
      device.dataset.names = names;
      device.replaceChildren(h('option', {value: ''}, 'The one on this page'), ...devices.map(([id, name]) => h('option', {value: id}, name)));
    }
    device.value = source ?? '';
    device.hidden = remote || !devices.length;
    find('calibrate').hidden = !source;
    put(find('input-status'), error || (source || remote ? reporting ? 'Playing with your controller' : status : ''));
    mark(find('input-status'), 'data-error', Boolean(error));
    put(find('trouble'), view.error ?? '');
    mark(this.stage, 'data-live', view.live);
  }
  stop() {
    clearTimeout(this.sleeping);
    cancelAnimationFrame(this.coming);
    this.coming = 1;
  }
}
