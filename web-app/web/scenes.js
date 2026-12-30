// The Guide plays a layout in its own session. Only the visual cues are shared with live input.
import {h, mark, put, s} from './dom.js';
import {Stage} from './stage.js';
import {Controller} from './controller.js';
import {paintLabels, paintState, paintBeyond, paintEvents} from './paint.js';

const icons = {restart: 'M2 6a6 6 0 1 1 0 4M2 2v4h4', back: 'M4 3v10M13 3 6 8l7 5Z', play: 'M5 3l8 5-8 5Z', pause: 'M5.5 3.5v9M10.5 3.5v9', next: 'M12 3v10M3 3l7 5-7 5Z'};
const icon = name => s('svg', {viewBox: '0 0 16 16', 'aria-hidden': 'true', class: name}, s('path', {d: icons[name]}));

function outline(controller, cue) {
  if (!controller) return;
  const controls = new Set(cue?.controls);
  for (const [id, part] of controller.parts) {
    const active = controls.has(id) || (id.endsWith('/edge') && controls.has(id.split('/')[0]));
    mark(part.node, 'data-exit', active && 'taken');
    if (!part.stick) continue;
    const show = active && cue.sticks;
    if (show && !part.direction) {
      const side = id === 'joystick' ? -1 : 1;
      part.direction = s('g', {class: 'direction', transform: 'scale(' + side * part.cap / 42 + ' ' + part.cap / 42 + ')'},
        s('circle', {r: 41}), s('path', {d: 'M-21 0H21M4 -17L21 0L4 17'}));
      part.node.append(part.direction);
    }
    if (part.direction) mark(part.direction, 'display', show ? null : 'none');
  }
}
function destination(node, target) {
  mark(node, 'data-tone', target?.goal);
  put(node, target ? '→  ' + target.name : '');
}

export class WaysOut {
  constructor(find) {
    this.find = find;
    const box = this.box = find('routes'), toggle = this.toggle = find('show-exits');
    this.open = true;
    this.more = h('button', {id: 'more-routes', type: 'button', hidden: true, 'aria-controls': 'routes',
      onclick: () => {
        this.clear();
        const end = box.scrollTop + box.clientHeight >= box.scrollHeight - 1;
        const next = [...box.children].find(b => b.offsetTop >= box.scrollTop + box.clientHeight - 8);
        box.scrollTop = end ? 0 : next?.offsetTop ?? box.scrollHeight;
      }});
    toggle.before(this.more);
    this.measure = () => {
      this.more.hidden = box.hidden || box.scrollHeight <= box.clientHeight;
      const end = box.scrollTop + box.clientHeight >= box.scrollHeight - 1;
      put(this.more, end ? 'First' : 'More');
      mark(this.more, 'aria-label', end ? 'First ways out' : 'More ways out');
    };
    box.onscroll = this.measure;
    new ResizeObserver(this.measure).observe(box);
    toggle.onclick = () => {
      this.clear();
      this.open = !this.open;
      box.hidden = !this.open;
      this.measure();
      mark(toggle, 'aria-expanded', String(this.open));
    };
    const point = e => this.preview(document.elementFromPoint(e.clientX, e.clientY)?.closest('#routes button'));
    box.onpointerdown = e => {
      if (e.pointerType === 'mouse' || this.pointer != null) return;
      e.preventDefault();
      this.pointer = e.pointerId;
      box.setPointerCapture(this.pointer);
      point(e);
    };
    box.onpointermove = box.onpointerover = e => {
      if (e.pointerId === this.pointer || (e.pointerType === 'mouse' && this.pointer == null)) point(e);
    };
    box.onpointerleave = () => { if (this.pointer == null) this.clear(); };
    box.onpointerup = box.onpointercancel = box.onlostpointercapture = e => {
      if (e.pointerId === this.pointer) this.clear();
    };
    box.addEventListener('focusin', e => { if (e.target.matches(':focus-visible')) this.preview(e.target); });
    box.addEventListener('focusout', () => this.clear());
    box.onkeydown = e => { if (e.key === 'Escape') this.clear(); };
    window.addEventListener('blur', () => this.clear());
    document.addEventListener('visibilitychange', () => this.clear());
  }
  preview(button) {
    if (this.current === button) return;
    if (this.current) this.current.removeAttribute('data-preview');
    this.current = button;
    if (button) mark(button, 'data-preview', true);
    outline(this.controller, button?.cue);
  }
  clear() {
    this.pointer = null;
    this.preview(null);
  }
  update({routes, rail, busy, epoch, route_revision: revision}, controller) {
    const active = !busy && routes;
    const key = [epoch, busy, revision].join();
    if (active) {
      put(this.find('rail-title'), active.name);
      put(this.find('held-note'), rail?.headline ?? '');
    }
    if (key === this.key && controller === this.controller) return;
    this.clear();
    this.controller = controller;
    this.key = key;
    this.toggle.hidden = !active;
    this.box.hidden = !active || !this.open;
    mark(this.find('rail'), 'data-routes', !!active);
    if (!active) {
      put(this.find('held-note'), '');
      put(this.find('rail-title'), rail?.headline ?? 'Nothing is held');
    }
    this.box.scrollTop = 0;
    this.box.replaceChildren(...(active?.ways ?? []).map(cue => {
      const result = h('span');
      destination(result, cue);
      const node = h('button', {type: 'button'}, h('b', {}, cue.how), result);
      node.cue = cue;
      return node;
    }));
    this.measure();
  }
}

export class Scenes {
  constructor(find, app, read) {
    Object.assign(this, {find, app, read, picker: find('scenes'), stage: find('demo-stage'), speed: find('demo-speed')});
    new ResizeObserver(() => {
      if (this.demo && Stage.words(this.drawing) !== this.drawing.words) {
        this.renderController();
        this.draw();
      }
    }).observe(this.stage);
    this.picker.onchange = () => this.play();
    this.speed.onchange = () => this.act('scale', Number(this.speed.value));
    const button = (name, label, run, ...icons) => h('button', {type: 'button', id: 'scene-' + name, title: label,
      'aria-label': label, onclick: run}, icons.map(icon));
    this.back = button('back', 'Previous step', () => this.act('back'), 'back');
    this.on = button('play', 'Play', () => this.scene.playing ? this.act('pause', !this.paused) : this.play(), 'play', 'pause');
    this.on.append(h('span'));
    this.next = button('next', 'Next step', () => this.act('next'), 'next');
    this.speed.before(button('restart', 'Restart', () => this.play(), 'restart'), this.back, this.on, this.next);
    document.addEventListener('visibilitychange', () => {
      if (this.demo && !document.hidden) { this.demo.wake(); this.draw(); }
    });
  }
  load(groups, selection, controller, base) {
    Object.assign(this, {selection, controller, base});
    const previous = this.picker.selectedOptions[0]?.textContent;
    this.picker.replaceChildren(...groups.filter(g => g.scenes.length).map(({title, scenes}) =>
      h('optgroup', {label: title}, scenes.map(({index, name}) => h('option', {value: index, selected: name === previous}, name)))));
    if (this.demo) this.show(true);
  }
  show(open) {
    cancelAnimationFrame(this.frame);
    this.demo?.free();
    this.demo = null;
    this.stage.replaceChildren();
    if (!open) return;
    this.scene = null;
    this.demo = this.app.demonstration(this.selection);
    this.demo.scale(Number(this.speed.value));
    this.renderController();
    this.play();
  }
  renderController() {
    this.revision = -1;
    let drawing = new Controller(this.controller, {form: 'whole', words: 1});
    this.stage.replaceChildren(drawing.body);
    const words = Stage.words(drawing);
    if (words !== 1) drawing = new Controller(this.controller, {form: 'whole', words});
    this.drawing = drawing;
    // The live controller also has SVG paths with these names.
    const svg = this.drawing.node;
    for (const node of svg.querySelectorAll('[id]')) node.id = 'demo-' + node.id;
    for (const node of svg.querySelectorAll('[href]')) mark(node, 'href', '#demo-' + node.getAttribute('href').slice(1));
    this.stage.replaceChildren(this.drawing.body);
  }
  play() {
    this.revision = -1;
    this.sequence = 0;
    this.drawing.flights.replaceChildren();
    this.act('play', Number(this.picker.value));
  }
  act(name, ...args) {
    if (name === 'go_to' || name === 'back') {
      this.drawing.flights.replaceChildren();
      this.revision = -1;
      this.sequence = 0;
    }
    this.demo[name](...args);
    this.draw();
  }
  draw() {
    cancelAnimationFrame(this.frame);
    const view = this.read(this.demo.frame(performance.now(), this.revision, this.sequence));
    const {scene, paused, labels, revision, sequence, scale, events} = view;
    if (labels) paintLabels(this.drawing, labels, this.base, this.revision < 0 || this.mode !== view.mode, scale);
    this.mode = view.mode;
    paintState(this.drawing, view, 'click');
    paintBeyond(this.drawing, view.beyond);
    paintEvents(this.drawing, events);
    this.tell(scene, view.now);
    Object.assign(this, {scene, paused, revision, sequence});
    const running = scene.playing && !paused;
    this.back.disabled = !scene.begun;
    this.next.disabled = !scene.playing;
    mark(this.on, 'data-goes', running);
    const title = running ? 'Pause' : scene.playing ? 'Play' : 'Replay';
    put(this.on.lastChild, title);
    mark(this.on, 'aria-label', title);
    mark(this.on, 'title', title);
    if (running) this.frame = requestAnimationFrame(() => this.draw());
  }
  tell(scene, now) {
    const {at, beats, cue, playing} = scene, beat = beats[at], leaving = beat?.part === 'leave';
    const [info, steps, line] = this.find('scene').children;
    if (this.scene?.index !== scene.index || this.scene?.beats.length !== beats.length) {
      steps.replaceChildren(...beats.map(({act}, i) => h('li', {}, h('button', {type: 'button', title: act,
        'aria-label': 'Step ' + (i + 1) + ', ' + act, onclick: () => this.act('go_to', i)}, h('b')))));
    }
    [...steps.children].forEach((node, i) => {
      mark(node, 'aria-current', i === at && 'step');
      mark(node, 'data-done', i < at);
      mark(node, 'data-part', beats[i].part);
      if (i === at) node.style.setProperty('--progress', (now - cue.start) / Math.max(1, cue.end - cue.start));
    });
    put(info.firstChild, playing ? 'Step ' + (at + 1) + ' of ' + beats.length : 'Complete');
    put(info.lastChild, (leaving ? 'Exit ' : '') + scene.name);
    mark(line, 'data-leaving', leaving);
    put(line.firstChild, beat?.act ?? 'Gesture complete');
    destination(line.children[1], cue?.target);
    put(line.lastChild, beat?.result ?? 'Replay or choose another gesture.');
    outline(this.drawing, leaving ? cue : null);
  }
}
