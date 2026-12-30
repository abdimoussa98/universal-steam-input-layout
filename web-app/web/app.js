// The page: one loop that asks the layout how things stand and shows it. Nothing here decides what a press means.
import {h, mark, press, put} from './dom.js';
import {Controller, ownerOf} from './controller.js';
import {paintBeyond, paintEvents, paintLabels, paintState} from './paint.js';
import {installHands} from './hands.js';
import {Panels} from './panels.js';
import {Lookup} from './lookup.js';
import {Scenes} from './scenes.js';
import {Outputs} from './outputs.js';
import {Motion} from './motion.js';
import {Pointer} from './pointer.js';
import {Player} from './player.js';
import {Tilt} from './tilt.js';
import {Keep, Size, Stage} from './stage.js';
import {SensitivityPanel} from './sensitivity-panel.js';
import {Strip} from './strip.js';
import {gyros} from './downloads.js';
import {cancelSound, enableSound, tick} from './sound.js';

const find = id => document.getElementById(id);
const titles = {ibex: 'Steam Controller', neptune: 'Steam Deck', dse: 'DualSense Edge', generic: 'Generic controller'};
/** The slider's right end is full speed, and each step to the left is half as fast. */
const FULL = 6;
const fraction = scale => scale === 1 ? '1×' : `1/${scale}×`;

/** A controller's name, of which a narrow bar spares a word: Deck, Edge and Generic say enough. */
const named = name => {
  const [maker, model] = (titles[name] ?? name).split(' ');
  if (name === 'generic') return [maker, h('span', {}, ` ${model}`)];
  return model === 'Deck' || model === 'Edge' ? [h('span', {}, `${maker} `), model] : titles[name] ?? name;
};
export class Page {
  constructor(app) {
    this.app = app;
    this.frame = this.frame.bind(this);
    this.seen = {labels: -1, event: 0, epoch: -1};
    this.panels = new Panels(find);
    this.scenes = new Scenes(find, (name, ...values) => {
      cancelSound();
      if (name === 'play') this.stage.look();
      // Where it goes to, everything that led there is told anew.
      if (name === 'back' || name === 'go_to') this.seen.event = 0;
      this.act(name, ...values);
    });
    this.lookup = new Lookup(find, app);
    this.outputs = new Outputs(find, subject => this.lookup.show(subject));
    this.strip = new Strip(find, goal => this.act('goto', goal));
    this.stage = new Stage(find);
    this.size = new Size(find, this.stage, () => this.controller && this.draw());
    this.keep = new Keep(find);
    this.pointer = new Pointer(find, () => this.wake());
    this.motion = new Motion(find);
    this.sensitivity = new SensitivityPanel(find, () => this.download());
    this.player = new Player(find, (...how) => this.act(...how));
    this.tilt = new Tilt(find, app, {pointer: this.pointer, wake: () => this.wake(), aims: () => this.view.gyro.state === 'on'});
    this.release = installHands(this.stage.node, {app, pointer: this.pointer, controller: () => this.controller, keeping: () => this.keep.use(), wake: () => this.wake()});
    this.pickers();
    this.buttons();
    this.looking();
    this.load();
    this.pages();
    addEventListener('blur', () => { this.release(); this.wake(); });
    addEventListener('resize', () => { if (!this.away) this.draw(); });
    document.addEventListener('visibilitychange', () => {
      if (document.hidden) this.release();
      else this.app.wake();
      this.wake();
    });
    this.wake();
  }
  /** The chosen layout is another one: draw its controller and read its labels afresh. */
  load() {
    this.catalog = this.read(this.app.catalog());
    const {scenes} = this.catalog, {layout} = this;
    this.seen = {labels: -1, event: 0, epoch: -1};
    this.base = JSON.parse(this.app.layer_labels('base'));
    this.draw();
    this.pointer.load(layout.feels, this.controller);
    this.lookup.forget(this.controller);
    this.coloured = 0;
    for (const node of find('controllers').children) press(node, node.dataset.controller === layout.controller);
    for (const node of find('gyros').children) press(node, node.dataset.gyro === layout.gyro);
    for (const node of find('variants').children) press(node, node.dataset.variant === layout.variant);
    put(find('version'), layout.tag);
    this.sensitivity.load(layout.aim, this.catalog.layouts.map(({controller, gyro, variant, aim}) => [titles[controller] ?? controller, `${gyros[gyro]}, ${variant}`, aim.style]));
    this.scenes.load(scenes);
  }
  /** What the layout says, in the names that are printed on this controller. */
  read(json) {
    const {printed} = this.controller?.art ?? {};
    return JSON.parse(printed ? json.replace(/\b(Select|Start)\b/g, name => printed[name]) : json);
  }
  get layout() { return this.catalog.layouts[this.catalog.selection]; }
  /** Put up the drawing for this controller and this screen, unless it is up already. */
  draw() {
    const name = this.layout.controller, {form} = this.stage, up = this.controller;
    if (up?.name !== name || up.form !== form) this.redraw(name, {form, words: 1});
    // How large it came out says how large its words have to be. That is for a new window, controller or size: a line more
    // of text over the drawing makes it a little smaller, and is no reason to let go of what is held.
    const words = this.stage.words(this.controller);
    if (words !== this.controller.words) this.redraw(name, {form, words});
  }
  redraw(name, how) {
    this.release();
    this.controller = new Controller(name, how);
    this.stage.put(this.controller);
    this.pointer.load(this.layout.feels, this.controller);
    this.seen.labels = -1;
    this.wake();
  }
  choose(change) {
    const {layouts, selection} = this.catalog, wanted = {...this.layout, ...change};
    const same = ({controller, variant}) => controller === wanted.controller && variant === wanted.variant;
    // Another controller may have been released without this gyro.
    const exact = layouts.findIndex(l => same(l) && l.gyro === wanted.gyro), index = exact < 0 && change.controller ? layouts.findIndex(same) : exact;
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
    find('controllers').append(...each('controller').map(name => h('button', {type: 'button', 'data-controller': name, 'aria-label': titles[name] ?? name, onclick: () => this.choose({controller: name})}, named(name))));
    const kinds = each('gyro');
    find('gyros').hidden = kinds.length < 2;
    find('gyros').append(...kinds.map(name => h('button', {type: 'button', 'data-gyro': name, 'aria-label': gyros[name], onclick: () => this.choose({gyro: name})}, gyros[name].split(' ')[0], h('span', {}, ' gyro'))));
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
    on('download', () => this.download());
  }
  /** The layouts to download, with the visitor's sensitivity in them where that isn't the layout's own. */
  download() {
    window.openLayoutDownloads({chosen: this.sensitivity.values, change: () => { location.hash = 'sensitivity'; find('sensitivity').focus(); }});
  }
  /** Two pages, the playground and Sensitivity. The address says which one is open, so each can be linked to, and Back works. */
  pages() {
    // The way back is to a paired companion as well, where the page was opened with one.
    if (location.hash.startsWith('#companion=')) for (const link of document.querySelectorAll('.pages [href="#"]')) link.href = location.hash;
    const turn = () => {
      this.away = location.hash === '#sensitivity';
      document.title = this.away ? 'Sensitivity' : 'Layout playground';
      mark(document.querySelector('.play'), 'hidden', this.away);
      mark(find('sensitivity'), 'hidden', !this.away);
      scrollTo({top: 0, behavior: 'instant'});
      if (this.away) {
        cancelSound();
        this.release();
        find('sensitivity').focus({preventScroll: true});
      } else this.draw();
      this.wake();
    };
    addEventListener('hashchange', turn);
    turn();
  }
  /** Point at a control to read it on every layer. */
  looking() {
    const look = event => {
      const on = ownerOf(event.target);
      if (on) this.lookup.show({control: on.id});
    };
    const {node} = this.stage;
    node.addEventListener('pointerover', event => { if (event.buttons === 0) look(event); });
    node.addEventListener('pointerdown', look);
    node.addEventListener('focusin', look);
  }
  wake() {
    clearTimeout(this.sleeping);
    if (!this.coming) this.coming = requestAnimationFrame(this.frame);
  }
  frame() {
    this.coming = 0;
    let view = this.next();
    // Nobody sees or hears the playground now. It only has to keep up with a controller that is connected.
    if (this.away) {
      this.seen.event = view.sequence;
      this.sleeping = setTimeout(() => this.wake(), 200);
      return;
    }
    // A controller that is connected or used brings its own screen.
    if (view.selection !== this.catalog.selection) {
      this.load();
      view = this.next();
    }
    this.view = view;
    if (view.epoch !== this.seen.epoch) this.controller.flights.replaceChildren();
    this.seen.epoch = view.epoch;
    this.show(view);
    this.seen.event = view.sequence;
    this.seen.labels = view.revision;
    // The gyro over a modifier leaves the buttons as the modifier has them.
    const binds = view.chips.filter(chip => chip.goal !== 'temp'), reading = this.lookup.read(binds);
    this.lookup.draw(binds);
    if (!reading && this.coloured !== this.lookup.layers.size) {
      this.coloured = this.lookup.layers.size;
      this.outputs.colour(id => this.lookup.layerOf(id));
    }
    // Nothing moves by itself any more: look again now and then for a controller being plugged in.
    if (view.still && !reading) this.sleeping = setTimeout(() => this.wake(), 200);
    else this.wake();
  }
  next() { return this.read(this.app.frame(performance.now(), this.seen.labels, this.seen.event)); }
  show(view) {
    this.player.update(view);
    if (view.labels) paintLabels(this.controller, view.labels, this.base);
    paintState(this.controller, view, this.pointer.mode);
    paintBeyond(this.controller, view.beyond);
    paintEvents(this.controller, view.events);
    this.panels.update(view, this.controller, this.player.line || this.pointer.hint);
    this.scenes.update(view, this.controller);
    this.outputs.update(view);
    this.tilt.update(this.controller, view);
    this.motion.update(view, this.pointer.mode, this.layout.feels.some(source => source.endsWith('joystick')));
    this.strip.update(view.chips);
    this.controls(view);
    if (!view.paused) for (const event of view.events) if (['haptic', 'beep', 'gyro_tick'].includes(event.kind)) tick(event.at, view.scale, event.kind);
  }
  controls(view) {
    find('speed').value = FULL - Math.log2(view.scale);
    mark(find('speed'), 'aria-valuetext', view.scale === 1 ? 'Full speed' : `${view.scale} times slower`);
    put(find('speed-now'), fraction(view.scale));
    press(find('pause'), view.paused);
    put(find('pause'), view.paused ? 'Resume' : 'Pause');
    find('replay').disabled = !view.recorded || view.live;
    put(find('trouble'), view.error ?? '');
    mark(this.stage.node, 'data-live', view.live);
  }
  stop() {
    clearTimeout(this.sleeping);
    cancelAnimationFrame(this.coming);
    this.coming = 1;
  }
}
