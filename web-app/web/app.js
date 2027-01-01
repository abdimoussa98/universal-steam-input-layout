// The page: one loop that asks the layout how things stand and shows it. Nothing here decides what a press means.
import {currentPage, h, mark, press, put, s} from './dom.js';
import {Guide} from './guide.js';
import {Speed, picker, summaryActions, systemPicker} from './controls.js';
import {Controller, ownerOf} from './controller.js';
import {paintExample, paintBeyond, paintEvents, paintLabels, paintState} from './paint.js';
import {installHands} from './hands.js';
import {Panels} from './panels.js';
import {Lookup} from './lookup.js';
import {Scenes} from './scenes.js';
import {WaysOut} from './ways-out.js';
import {Outputs} from './outputs.js';
import {Motion} from './motion.js';
import {PadLesson} from './pad-lesson.js';
import {Pointer} from './pointer.js';
import {Player} from './player.js';
import {Tilt} from './tilt.js';
import {Keep, Size, Stage} from './stage.js';
import {downloadInputs, SensitivityPanel} from './sensitivity-panel.js';
import {Strip} from './strip.js';
import {gyros} from './downloads.js';
import {cancelSound, enableSound, tick} from './sound.js';

const find = id => document.getElementById(id);
const titles = {ibex: 'Steam Controller', neptune: 'Steam Deck', dse: 'DualSense Edge', generic: 'Generic controller'};
export class Page {
  constructor(app) {
    this.app = app;
    this.frame = this.frame.bind(this);
    this.seen = {labels: -1, event: 0, epoch: -1};
    this.panels = new Panels(find);
    this.scenes = new Scenes(find, app, json => this.read(json));
    this.guide = new Guide(find,this.scenes,(path,related) => this.navigate(path,related));
    this.scenes.visit = path => this.guide.visit(path,true);
    this.speed = new Speed(find,'speed',scale => this.act('scale',scale));
    this.exits = new WaysOut(find, (revision, index) => this.act('play_exit', revision, index));
    this.lookup = new Lookup(find, app);
    this.outputs = new Outputs(find, subject => this.lookup.show(subject));
    this.strip = new Strip(find, goal => this.act('goto', goal));
    this.stage = new Stage(find);
    this.size = new Size(find, this.stage, () => this.controller && this.draw());
    this.keep = new Keep(find);
    this.lesson = new PadLesson(find, app);
    this.pointer = new Pointer(find, () => this.wake());
    this.motion = new Motion(find);
    this.files = downloadInputs(find);
    this.sensitivity = new SensitivityPanel(find, () => {
      this.files.copyFrom(this.sensitivity);
      this.download(true);
    });
    this.player = new Player(find, (...how) => this.act(...how));
    this.tilt = new Tilt(find, app, {pointer: this.pointer, wake: () => this.wake(), aims: () => !this.away && this.view.gyro.state === 'on' && (!this.view.live || this.view.beyond.includes('gyro'))});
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
    this.catalog = JSON.parse(this.app.catalog());
    const {layout} = this;
    this.seen = {labels: -1, event: 0, epoch: -1};
    this.base = JSON.parse(this.app.layer_labels('base'));
    this.draw();
    this.lesson.load(this.base.pads, this.controller.art.pads);
    this.pointer.load(layout.feels, this.controller);
    this.lookup.forget(this.controller);
    this.coloured = 0;
    for (const node of find('controllers').children) press(node, node.dataset.controller === layout.controller);
    for (const node of find('gyros').children) press(node, node.dataset.gyro === layout.gyro);
    for (const node of find('variants').children) press(node, node.dataset.variant === layout.variant);
    put(find('controller-name'), titles[layout.controller]);
    put(find('gyro-name'), layout.gyro === 'hold' ? 'Hold' : 'Always');
    put(find('variant-name'), find('variants').querySelector('[aria-pressed=true]').textContent);

    this.files.load(layout.aim);
    this.motion.load(layout);
    this.sensitivity.load(layout, this.catalog.layouts.map(({controller, gyro, variant, aim}) => [titles[controller] ?? controller, `${gyros[gyro]}, ${variant}`, aim.style]));
    this.exits.clear();
    find('pad-sensitivity').hidden = !this.base.pads.right_trackpad;
    this.scenes.load(this.catalog.scenes,this.catalog.selection,layout,this.base);
    this.guide.load(this.scenes.lessons,this.base);
    if (this.away) this.turn(true);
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
    const words = Stage.words(this.controller);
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
    picker(find('layout-choice'),find('layouts'));
    systemPicker(find);
    summaryActions();
    const {layouts} = JSON.parse(this.app.catalog());
    const each = name => [...new Set(layouts.map(l => l[name]))];
    find('controllers').append(...each('controller').map(name => h('button', {type: 'button', 'data-controller': name, 'aria-label': titles[name] ?? name, onclick: () => this.choose({controller: name})}, titles[name], h('span', {class: 'quiet'}, layouts.find(l => l.controller === name).tag))));
    const kinds = each('gyro');
    find('gyros').hidden = kinds.length < 2;
    find('gyros').append(...kinds.map(name => h('button', {type: 'button', 'data-gyro': name, 'aria-label': gyros[name], onclick: () => this.choose({gyro: name})}, gyros[name].split(' ')[0], h('span', {}, ' gyro'))));
    find('variants').append(...each('variant').map(name => h('button', {type: 'button', 'data-variant': name, onclick: () => this.choose({variant: name})}, name[0].toUpperCase() + name.slice(1))));
  }
  buttons() {
    const on = (id, act) => find(id).addEventListener('click', act);
    on('reset', () => this.resetPlayground());
    for (const event of ['pointerdown', 'pointerup', 'keydown', 'click']) {
      document.addEventListener(event, enableSound, {capture: true});
    }
    on('download', () => this.download());
  }
  /** A fresh Playground with the same layout, live device and Guide drafts. */
  resetPlayground() {
    cancelSound();
    this.release();
    this.exits.clear();
    this.exits.open = true;
    this.tilt.reset();
    this.outputs.reset();
    this.keep.set(false);
    this.pointer.set('click');
    this.size.set(100);
    this.stage.node.scrollTo(0, 0);
    for (const part of this.controller.parts.values()) {
      if (part.map) {
        part.map.clear();
        part.map.hover(null);
      }
    }
    this.seen.labels = -1;
    this.lookup.reset(this.controller);
    this.seen.event = 0;
    this.act('reset');
    const status = find('reset-status');
    this.dismissReset?.();
    status.replaceChildren('Playground reset');
    const dismiss = this.dismissReset = () => {
      clearTimeout(timer);
      put(status, '');
      document.removeEventListener('pointerdown', dismiss);
      document.removeEventListener('keydown', dismiss);
      this.dismissReset = null;
    };
    document.addEventListener('pointerdown', dismiss);
    document.addEventListener('keydown', dismiss);
    const timer = setTimeout(dismiss, 1600);
  }
  /** The layouts to download, with the visitor's sensitivity in them where that isn't the layout's own. */
  download(transferred = false) {
    window.openLayoutDownloads({panel: this.files, transferred, change: () => {
      this.sensitivity.copyFrom(this.files);
      if (location.hash === '#sensitivity') find('sensitivity').focus();
      else location.hash = 'sensitivity';
    }});
  }
  /** Run the same stick and engine on a separate clock, without moving the playground. */
  replays() {
    cancelAnimationFrame(this.exampleFrame);
    const demo = new Controller(this.layout.controller, {form: 'whole', words: 1});
    paintLabels(demo, this.base, this.base, true);
    const part = demo.parts.get('joystick'), r = part.ring * 1.1;
    part.node.removeAttribute('transform');
    part.node.removeAttribute('tabindex');
    for (const node of part.node.querySelectorAll('[tabindex]')) node.removeAttribute('tabindex');
    document.querySelector('.travel').replaceChildren(s('svg', {viewBox: `${-r} ${-r} ${2*r} ${2*r}`}, part.node));
    const slider = find('lean'), result = find('result');
    let origin = performance.now();
    const show = (elapsed, distance) => {
      const state = JSON.parse(this.app.lean_example(elapsed, distance));
      paintExample(part, distance, state);
      slider.value = Math.round(distance * 100);
      put(result, state.active ? (state.forward ? 'Modifier + W' : 'Modifier alone') : state.forward ? 'W alone' : 'No key held');
      return state;
    };
    const reset = () => {
      cancelAnimationFrame(this.exampleFrame);
      origin = performance.now();
      show(0, 0);
    };
    const play = duration => {
      reset();
      // Sample the whole motion even if a browser frame arrives late.
      let position = 0, engaged = false;
      const move = now => {
        const end = Math.min(duration, Math.floor((now - origin) / 10));
        while (position < end) {
          position = Math.min(end, position + 4);
          const state = show(position, position / duration);
          engaged ||= state.active;
        }
        if (position < duration) this.exampleFrame = requestAnimationFrame(move);
        else put(result, !engaged ? 'W alone. The flick skipped the modifier.' : 'W alone at the edge. The modifier released.');
      };
      this.exampleFrame = requestAnimationFrame(move);
    };
    slider.oninput = () => {
      cancelAnimationFrame(this.exampleFrame);
      const distance = slider.valueAsNumber / 100, start = performance.now();
      const move = now => {
        show(Math.round(now - origin), distance);
        if (now - start < 100) this.exampleFrame = requestAnimationFrame(move);
      };
      move(start);
    };
    find('slow').onclick = () => play(800);
    find('fast').onclick = () => play(40);
    slider.value = 0;
    paintExample(part, 0, JSON.parse(this.app.lean_example(0, 0)));
    put(result, 'Lean the stick or play either push at one tenth speed.');
  }
  // Only selecting a lesson writes history. Preserve the exact simulation clock
  // on the departing entry. The next entry always owns an independent demo.
  navigate(path,related = false) {
    if (this.scenes.demo) {
      history.replaceState({bookmark:this.scenes.bookmark()},'');
    }
    const origin = related ? this.scenes.selected.label : null;
    history.pushState({origin},'','#'+path);
    this.turn();
  }
  pages() {
    const [home] = document.querySelectorAll('.pages a');
    if (location.hash.startsWith('#companion=')) home.href = location.hash;
    this.hash = () => this.turn();
    addEventListener('hashchange',this.hash);
    this.route = event => {
      const link = event.target.closest('a[href^="#"]');
      if (!link || event.defaultPrevented || event.ctrlKey || event.metaKey || event.shiftKey || event.altKey) return;
      if (link.hash === location.hash) {
        event.preventDefault();
        scrollTo({top:0,behavior:'instant'});
        this.focusPage();
      } else if (this.scenes.demo && !link.hash.startsWith('#companion=')) {
        event.preventDefault();
        this.navigate(link.hash.slice(1));
      }
    };
    document.addEventListener('click',this.route);
    this.turn();
  }
  focusPage() {
    if (!this.away) return;
    (this.guide.mobile.matches ? this.guide.row : this.part).focus({preventScroll:true});
  }
  turn(changed = false) {
    const [home,guide] = document.querySelectorAll('.pages a');
    const requested = location.hash.slice(1), path = this.guide.resolve(requested);
    const [page] = path.split('/');
    const section = ['touchpad','right-pad'].includes(page) ? 'trackpads' : page;
    this.away = !!path;
    for (const panel of document.querySelectorAll('[popover]')) if (!changed) panel.hidePopover?.();
    currentPage(home, !path);
    currentPage(guide, !!path);
    document.querySelector('.play').hidden = this.away;
    find('guide').hidden = !path;
    this.part = find(section);
    for (const child of find('guide-content').children) child.hidden = child !== this.part;
    cancelAnimationFrame(this.exampleFrame);
    this.exits.clear();
    this.lesson.stop();
    if (page === 'gestures') this.scenes.select(path);
    const saved = !changed && history.state?.bookmark;
    const bookmark = saved?.selection === this.catalog.selection ? saved : null;
    const unsupported = path && requested !== path && !['gestures','modes','controls','guide','steam','sticks'].includes(requested)
      && !(requested === 'trackpads' && path === 'touchpad');
    if (changed || unsupported) history.replaceState(null,'','#'+path);
    this.scenes.show(page === 'gestures',bookmark,history.state?.origin);
    if (path) {
      if (section === 'trackpads' && page !== 'touchpad') this.lesson.selectPad(page === 'right-pad');
      if (page === 'wasd') this.replays();
      document.title = this.guide.select(path);
      guide.href = location.hash;
      if (unsupported) {
        const status = find('guide-notice');
        status.hidden = false;
        put(status,'That lesson isn’t available on this layout. Showing ' + (page === 'gestures' ? this.scenes.selected.label : document.title) + '.');
      }
      cancelSound();
      this.release();
      if (!changed) this.focusPage();
    } else {
      this.guide.disclose(false);
      document.title = 'Layout playground';
      this.draw();
    }
    if (!changed) scrollTo({top:bookmark?.y ?? 0,behavior:'instant'});
    this.wake();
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
    // A controller that is connected or used brings its own screen.
    if (view.selection !== this.catalog.selection) {
      this.load();
      view = this.next();
    }
    // Nobody sees or hears the playground now. It only has to keep up with a controller that is connected.
    if (this.away) {
      this.player.update(view);
      this.seen.event = view.sequence;
      this.sleeping = setTimeout(() => this.wake(), 200);
      return;
    }
    this.view = view;
    if (view.routes || view.busy) this.dismissReset?.();
    if (view.epoch !== this.seen.epoch) this.controller.flights.replaceChildren();
    this.seen.epoch = view.epoch;
    this.show(view);
    this.seen.event = view.sequence;
    this.seen.labels = view.revision;
    // The comparison table only needs layers that change button bindings.
    const binds = view.chips.filter(chip => chip.bindings), reading = this.lookup.read(binds);
    this.lookup.draw(binds, view.modifier);
    if (!reading && this.coloured !== this.lookup.layers.size) {
      this.coloured = this.lookup.layers.size;
      this.outputs.colour(id => this.lookup.layerOf(id));
    }
    // Nothing moves by itself any more: look again now and then for a controller being plugged in.
    if (view.still && !reading && !this.controller.waitingForLabel) this.sleeping = setTimeout(() => this.wake(), 200);
    else this.wake();
  }
  next() { return this.read(this.app.frame(performance.now(), this.seen.labels, this.seen.event)); }
  show(view) {
    this.player.update(view);
    this.pointer.update(view);
    if (view.labels) paintLabels(this.controller, view.labels, this.base, this.seen.labels < 0 || this.mode !== view.mode, view.scale);
    this.mode = view.mode;
    paintState(this.controller, view, this.pointer.mode);
    paintBeyond(this.controller, view.beyond);
    paintEvents(this.controller, view.events);
    this.panels.update(view, this.controller, this.player.line || this.pointer.hint(view.gyro.state === 'on'));
    this.exits.update(view, this.controller);
    this.outputs.update(view);
    this.tilt.update(this.controller, view);
    this.motion.update(view, this.pointer.mode);
    this.strip.update(view);
    this.controls(view);
    if (!view.paused) for (const event of view.events) if (['haptic', 'beep', 'gyro_tick'].includes(event.kind)) tick(event.at, view.scale, event.kind);
  }
  controls(view) {
    this.speed.set(view.scale,view.live);
    put(find('trouble'), view.error ?? '');
    mark(this.stage.node, 'data-live', view.live);
  }
  stop() {
    removeEventListener('hashchange',this.hash);
    document.removeEventListener('click',this.route);
    this.guide.destroy();
    this.lesson.stop();
    this.scenes.show(false);
    clearTimeout(this.sleeping);
    cancelAnimationFrame(this.coming);
    this.coming = 1;
  }
}
