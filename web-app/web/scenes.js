// The Guide plays a layout in its own session. Only the visual cues are shared with live input.
import {h, mark, put, s} from './dom.js';
import {centerBinding} from './strip.js';
import {Rotation} from './aim.js';
import {Stage} from './stage.js';
import {Controller} from './controller.js';
import {paintLabels, paintState, paintBeyond, paintEvents} from './paint.js';

const icons = {restart: 'M2 6a6 6 0 1 1 0 4M2 2v4h4', back: 'M4 3v10M13 3 6 8l7 5Z', play: 'M5 3l8 5-8 5Z', pause: 'M5.5 3.5v9M10.5 3.5v9', next: 'M12 3v10M3 3l7 5-7 5Z'};
const icon = name => s('svg', {viewBox: '0 0 16 16', 'aria-hidden': 'true', class: name}, s('path', {d: icons[name]}));

function outline(controller, cue, entering = false) {
  if (!controller) return;
  const controls = new Set(cue?.controls);
  for (const [id, part] of controller.parts) {
    const active = controls.has(id) || (id.endsWith('/edge') && controls.has(id.split('/')[0]));
    mark(part.node, 'data-enter', active && entering);
    mark(part.node, 'data-exit', active && !entering && 'taken');
    if (!part.stick) continue;
    const vertical = active && cue.vertical;
    if (vertical && !part.vertical) {
      part.vertical = [0, 1].map(i => {
        const transform = 'rotate(' + (i * 180) + ') translate(0 ' + (-part.ring - 7) + ')';
        const arrow = s('path', {class:'deflect', transform, d:'M-10 4L0 -3L10 4'});
        part.node.append(arrow);
        return arrow;
      });
    }
    part.vertical?.forEach((arrow, i) => mark(arrow, 'display',
      vertical === 'both' || vertical === (i ? 'down' : 'up') ? null : 'none'));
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

// Each leaf keeps the index in the Rust revision. Opening a group never
// selects its first button, including when the real controller owns it.
function alternatives(ways) {
  const groups = new Map(), rows = [];
  ways.forEach((cue, index) => {
    const [first] = cue.controls;
    const family = cue.how.startsWith('Press ') ?
      first.startsWith('dpad/') || first.startsWith('button_diamond/') ? 'Face buttons or D-pad' : 'Other buttons'
      : cue.sticks && cue.how.includes(' + ') ? cue.how.split(' + ')[0] + ' + button' : '';
    const key = JSON.stringify([family, cue.stack, cue.goal, cue.manual]);
    if (!family || !groups.has(key)) {
      const group = {family, items:[]};
      groups.set(key, group);
      rows.push(group);
    }
    groups.get(key).items.push({cue, index});
  });
  return rows.flatMap(({family, items}) => {
    const buttons = items.map(({cue, index}) => {
      const result = h('span');
      destination(result, cue);
      const action = cue.manual ? h('small', {}, 'Manual') : h('i', {class:'exit-play'}, icon('play'), 'Play');
      const node = h('button', {type:'button', 'aria-disabled':cue.manual && 'true'}, h('b', {}, cue.how), result, action);
      return Object.assign(node, {index, cue});
    });
    if (buttons.length === 1) return buttons;
    const result = h('span'), toggle = h('i', {class:'exit-play'}, 'Choose');
    destination(result, items[0].cue);
    const label = cue => cue.how.replace(/^Press /,'').split(' + ').at(-1);
    const names = items.map(({cue}) => label(cue));
    const title = family === 'Other buttons' ? names.slice(0,-1).join(', ')+' or '+names.at(-1) : family;
    const head = h('button', {type:'button', 'aria-expanded':'false'}, h('b', {}, title), result, toggle);
    const keys = h('div', {class:'exit-keys', role:'group', 'aria-label':title, hidden:true});
    const arrows = {'D-pad up':'↑', 'D-pad right':'→', 'D-pad down':'↓', 'D-pad left':'←'};
    const choice = h('div', {class:'exit-choice', hidden:true});
    const reset = () => {
      choice.hidden = true;
      choice.replaceChildren();
      for (const key of keys.children) mark(key, 'aria-pressed', 'false');
    };
    buttons.forEach((button,i) => {
      const key = h('button', {type:'button', 'aria-label':button.cue.how, 'aria-pressed':'false'}, arrows[names[i]] || names[i]);
      key.cue = button.cue;
      key.choose = () => {
        reset();
        mark(key, 'aria-pressed', 'true');
        choice.replaceChildren(button);
        choice.hidden = false;
        keys.parentNode.scrollTop = keys.offsetTop;
      };
      keys.append(key);
    });
    head.expand = () => {
      const open = keys.hidden;
      reset();
      keys.hidden = !open;
      mark(head, 'aria-expanded', String(open));
      put(toggle, open ? 'Close' : 'Choose');
      if (open) head.parentNode.scrollTop = head.offsetTop;
    };
    return [head, keys, choice];
  });
}

export class WaysOut {
  constructor(find, play) {
    this.play = play;
    this.find = find;
    const box = this.box = find('routes'), toggle = this.toggle = find('show-exits');
    this.open = true;
    this.more = h('button', {id: 'more-routes', type: 'button', hidden: true, 'aria-controls': 'routes',
      onclick: () => {
        this.clear();
        const end = box.scrollTop + box.clientHeight >= box.scrollHeight - 1;
        const next = [...box.children].find(b => !b.hidden && b.offsetTop >= box.scrollTop + box.clientHeight - 8);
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
    const hit = e => document.elementFromPoint(e.clientX, e.clientY);
    const row = e => hit(e)?.closest('#routes button');
    const target = e => hit(e)?.closest('.exit-play,button[aria-expanded],.exit-keys button');
    box.onpointerdown = e => {
      this.mouse = e.pointerType === 'mouse';
      if (this.mouse || this.pointer != null) return;
      e.preventDefault();
      this.pointer = e.pointerId;
      this.start = target(e);
      box.setPointerCapture(this.pointer);
      this.preview(row(e));
    };
    box.onpointermove = box.onpointerover = e => {
      if (this.pointer === e.pointerId) {
        if (target(e) !== this.start) this.start = null;
        this.preview(row(e));
      } else if (e.pointerType === 'mouse' && this.pointer == null) this.preview(row(e));
    };
    box.onpointerleave = () => { if (this.pointer == null) this.clear(); };
    box.onpointerup = e => {
      if (e.pointerId !== this.pointer) return;
      const action = this.start && this.start === target(e) && row(e);
      this.clear();
      if (action) this.execute(action);
    };
    box.onpointercancel = box.onlostpointercapture = e => {
      if (e.pointerId === this.pointer) this.clear();
    };
    box.onclick = e => {
      if (e.detail && !this.mouse) return;
      this.execute(e.target.closest('#routes button'));
    };
    box.addEventListener('focusin', e => { if (e.target.matches(':focus-visible')) this.preview(e.target); });
    box.addEventListener('focusout', () => this.clear());
    box.onkeydown = e => { if (e.key === 'Escape') this.clear(); };
    window.addEventListener('blur', () => this.clear());
    document.addEventListener('visibilitychange', () => this.clear());
  }
  execute(button) {
    if (!button || this.pending) return;
    if (button.choose) {
      button.choose();
      this.preview(button);
      return this.measure();
    }
    if (button.cue?.manual) return;
    if (button.expand) {
      this.clear();
      for (const other of this.box.querySelectorAll('button[aria-expanded=true]')) {
        if (other !== button) other.expand();
      }
      button.expand();
      return this.measure();
    }
    this.clear();
    this.pending = true;
    this.play(this.revision, button.index);
  }
  preview(button) {
    if (this.current === button) return;
    if (this.current) this.current.removeAttribute('data-preview');
    this.current = button;
    if (button?.cue) mark(button, 'data-preview', true);
    outline(this.controller, button?.cue);
  }
  clear() {
    this.pointer = this.start = null;
    this.preview(null);
  }
  update({routes, rail, surfaces, busy, epoch, route_revision: revision}, controller) {
    this.pending = false;
    this.revision = revision;
    const active = !busy && routes;
    const key = [epoch, busy, revision].join();
    if (active) {
      put(this.find('rail-title'), active.name);
      const binding = active.goal === 'middle' && centerBinding(surfaces);
      put(this.find('held-note'), binding ? '· ' + binding : rail?.headline ?? '');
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
    this.box.replaceChildren(...alternatives(active?.ways ?? []));
    this.measure();
  }
}

export class Scenes {
  constructor(find, app, read) {
    Object.assign(this, {find, app, read, picker: find('scenes'), stage: find('demo-stage'), speed: find('demo-speed')});
    this.rotation = new Rotation();
    this.lessons = [];
    this.player = find('gestures');
    this.home = this.player.parentElement;
    new ResizeObserver(() => {
      if (this.demo && this.stage.clientWidth && Stage.words(this.drawing) !== this.drawing.words) {
        this.renderController();
        this.draw();
      }
    }).observe(this.stage);
    this.mobile = matchMedia('(max-width:800px)');
    this.mobile.addEventListener('change', () => {
      if (this.demo) this.layout();
    });
    find('watch-swipe').onclick = event => {
      if (!event.ctrlKey && !event.metaKey && !event.shiftKey && !event.altKey) this.requested = 'Swipe for keys';
    };
    this.speed.onchange = () => this.act('scale', Number(this.speed.value));
    const button = (name, label, run, ...icons) => h('button', {type: 'button', id: 'scene-' + name, title: label,
      'aria-label': label, onclick: run}, icons.map(icon));
    this.back = button('back', 'Previous step', () => this.step(this.scene.at - 1), 'back');
    this.on = button('play', 'Play', () => this.scene.playing ? this.act('pause', !this.paused) : this.start(true), 'play', 'pause');
    this.on.append(h('span'));
    this.next = button('next', 'Next step', () => this.step(this.scene.at + 1), 'next');
    this.speed.before(button('restart', 'Restart', () => this.start(), 'restart'), this.back, this.on, this.next);
    document.addEventListener('visibilitychange', () => {
      if (this.demo && document.hidden) this.act('pause', true);
    });
  }
  load(groups, selection, {controller, feels, gyro}, base, dual) {
    Object.assign(this, {selection, controller, base, feels});
    this.notes = {
      Gyro: 'Gyro mode stays on until you toggle it off. ' + (dual
        ? gyro === 'hold' ? 'Touch a stick and hold a bumper or trigger to aim.' : 'Touch either stick to aim.'
        : gyro === 'hold' ? 'Hold a bumper or trigger to aim.' : 'This layout doesn’t require stick touch.'),
      Gamepad: 'Both same-side pairs enter Gamepad from Base. To exit, hold either menu button and click either stick.',
      'Mod 2': 'Tap both together to toggle Gyro. For Mod 2, hold one modifier, then add the other.',
      'Held Gyro': 'This gesture uses touch. You don’t need to press the stick in.',
      'Circle to scroll': 'Either end works for the second touch. The direction you circle determines which way you scroll.'
    };
    groups = this.read(JSON.stringify(groups));
    const order = ['stateful', 'held', 'buttons', 'motion'];
    const last = ['Arrow Keys', 'Mouse Buttons', 'Center Click', 'Swipe for keys', 'Circle to scroll', 'Mouse movement'];
    const titles = {stateful:'Stateful layers', held:'Held layers', buttons:'Button gestures', motion:'Trackpad gestures'};
    this.groups = order.map(kind => groups.find(g => g.kind === kind)).filter(group => group?.scenes.length);
    this.lessons = [];
    if (this.player.parentNode !== this.home) this.home.append(this.player);
    this.picker.replaceChildren(...this.groups.map(({kind, scenes}) => {
      const id = 'gestures-' + kind;
      const toggle = h('button', {type:'button', 'aria-controls':id, onclick:() => {
        this.expanded = this.expanded === kind ? null : kind;
        this.layout();
      }}, titles[kind]);
      scenes.sort((a, b) => last.indexOf(a.name) - last.indexOf(b.name));
      const list = h('div', {id}, scenes.map(scene => this.entry(scene, kind)));
      return h('div', {'data-group':kind}, toggle, list);
    }));
    this.selected = this.lessons.find(c => c.name === this.selected?.name)
      ?? this.lessons.find(c => c.kind === 'buttons' && c.tone === 'fn');
    this.expanded = this.selected.kind;
    this.previous = null;
    this.folded = false;
    if (this.demo) this.show(true);
  }
  entry(scene, kind) {
    const {name, index, choices, shortcut} = scene;
    const tone = scene.tone ?? {'Circle to scroll':'circle', 'Swipe for keys':'arrow', 'Mouse movement':'mouse'}[name];
    const label = name === 'Circle to scroll' ? 'Circular scroll' : name;
    const id = 'variants-' + index;
    const row = {name, label, index, kind, tone, choices, side:0};
    this.lessons.push(row);
    row.button = h('button', {type:'button', 'data-scene':index, 'data-tone':tone, 'aria-controls':id, onclick:() => {
      if (this.selected === row) {
        this.folded = !this.folded;
        this.layout();
      } else this.choose(row, row.side);
    }}, label);
    row.options = h('div', {id, class:'shortcuts'}, choices.length ? choices.map(({label, result}, i) => {
      if (name === 'Fn') label = 'Hold ' + label;
      if (name === 'Held Gyro') label = 'Double-tap ' + label.toLowerCase();
      if (name === 'Circle to scroll') label = 'Hold at ' + label.toLowerCase();
      const parts = label.split(' · ');
      const split = ['Center Click','Arrow Keys','Mouse Buttons','Swipe for keys'].includes(name);
      return h('button', {type:'button', 'data-option':i, onclick:() => this.choose(row, i)},
        split ? parts[0] : label, (result || split) && h('span', {}, result ?? parts[1]));
    }) : h('span', {}, shortcut));
    return [row.button, row.options];
  }
  choose(row, side, step = 0) {
    const changed = this.selected !== row;
    this.previous = null;
    this.selected = row;
    row.side = side;
    this.expanded = row.kind;
    this.folded = false;
    this.layout();
    this.describe();
    this.start();
    if (step) this.step(step);
    if (changed && this.mobile.matches) row.button.scrollIntoView({block:'start'});
  }
  get choice() { return this.selected.choices[this.selected.side]; }
  describe() {
    const {name, tone, label, kind} = this.selected;
    const title = this.find('scene-title'), note = this.find('scene-note');
    put(title, kind === 'buttons' ? label + ' · ' + this.choice.result : label);
    mark(title, 'data-tone', tone);
    note.replaceChildren(this.notes[name] ?? '');
    if (name === 'Gyro') note.append(' ', h('a', {href:'#turning'}, 'At the edge'));
    this.related(note);
    note.hidden = !note.textContent;
  }
  related(note) {
    const from = this.selected, button = from.kind === 'buttons';
    const id = this.choice?.index ?? from.index;
    // The button's Hold row and the corresponding layer share a recipe.
    const to = this.lessons.find(row => (row.kind === 'buttons') !== button &&
      (row.index === id || row.choices.some(option => option.index === id)));
    if (!this.previous && !to) return;
    const text = this.previous ? '← Back to ' + this.previous.row.label
      : button ? 'Use ' + to.label + ' ›' : 'See all ' + to.label + ' presses ›';
    note.append(h('button', {type:'button', onclick:() => {
      if (this.previous) {
        const {row, side, at, y, speed} = this.previous;
        this.speed.value = speed;
        this.demo.scale(Number(speed));
        this.choose(row, side, at);
        scrollTo({top:y, behavior:'instant'});
      } else {
        const saved = {row:from, side:from.side, at:this.scene.at, y:scrollY, speed:this.speed.value};
        const side = Math.max(0, to.choices.findIndex(option => option.index === id));
        this.choose(to, side);
        if (button) this.step(this.scene.beats.findIndex(beat => beat.part === 'use'));
        this.previous = saved;
        this.describe();
      }
      this.selected.button.focus({preventScroll:true});
    }}, text));
  }
  layout() {
    const open = Boolean(this.demo), inline = this.mobile.matches;
    this.picker.hidden = !open;
    for (const group of this.picker.children) {
      const [toggle, list] = group.children, expanded = group.dataset.group === this.expanded;
      mark(toggle, 'aria-expanded', String(expanded));
      list.hidden = !expanded;
    }
    for (const row of this.lessons) {
      const active = row === this.selected, show = active && !this.folded;
      mark(row.button, 'aria-current', active && 'true');
      mark(row.button, 'aria-expanded', String(show));
      row.options.hidden = !show;
      row.choices.forEach((_, i) => mark(row.options.children[i], 'aria-current', row.side === i && 'true'));
    }
    const hide = !open || inline && (this.folded || this.expanded !== this.selected.kind);
    if (hide && this.demo && !this.paused) this.act('pause', true);
    this.player.hidden = hide;
    if (inline && open) {
      if (this.player.previousElementSibling !== this.selected.options) this.selected.options.after(this.player);
    }
    else if (this.player.parentNode !== this.home) this.home.append(this.player);
  }

  show(open) {
    cancelAnimationFrame(this.frame);
    this.demo?.free();
    this.demo = null;
    this.stage.replaceChildren();
    if (!open) {
      this.layout();
      return;
    }
    if (this.requested) {
      this.selected = this.lessons.find(item => item.name === this.requested);
      this.requested = null;
      this.expanded = this.selected.kind;
      this.selected.side = 1;
      this.folded = false;
      this.previous = null;
    }
    this.describe();
    this.scene = null;
    this.demo = this.app.demonstration(this.selection);
    this.demo.scale(Number(this.speed.value));
    this.layout();
    this.renderController();
    this.start();
  }
  renderController() {
    this.revision = -1;
    let drawing = new Controller(this.controller, {form: 'whole', words: 1});
    this.stage.replaceChildren(drawing.body);
    const words = Stage.words(drawing);
    if (words !== 1) drawing = new Controller(this.controller, {form: 'whole', words});
    this.drawing = drawing;
    for (const source of this.feels) mark(drawing.parts.get(source).node, 'data-feels', true);
    // The live controller also has SVG paths with these names.
    const svg = this.drawing.node;
    for (const node of svg.querySelectorAll('[id]')) node.id = 'demo-' + node.id;
    for (const node of svg.querySelectorAll('[href]')) mark(node, 'href', '#demo-' + node.getAttribute('href').slice(1));
    this.stage.replaceChildren(this.drawing.body);
  }
  start(running = false) {
    this.revision = -1;
    this.sequence = 0;
    this.drawing.flights.replaceChildren();
    this.rotation.reset();
    const index = this.choice?.index ?? this.selected.index;
    if (this.selected.kind === 'buttons' && this.selected.side === 2) this.demo.play_hold(index);
    else this.demo.play(index);
    this.act('pause', !running);
  }
  step(index) {
    this.demo.pause(true);
    this.act('go_to', index);
  }
  act(name, ...args) {
    if (name === 'pause' && !args[0]) this.demo.wake();
    if (name === 'go_to') {
      this.rotation.reset();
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
    // Only translate the physical button in instructions. Xbox A and keyboard A are outputs.
    if (this.controller === 'dse') for (const beat of scene.beats) beat.act = beat.act.replace(/\bA\b/g, 'Cross');
    // The first input is already down at time zero. Preview its location on Base until Play.
    const ready = paused && !scene.begun && scene.at === 0;
    if (ready) {
      paintLabels(this.drawing, this.base, this.base, true, scale);
      paintState(this.drawing, {timers:[], surfaces:{}, scale}, 'click');
      paintBeyond(this.drawing, []);
    } else {
      if (labels) paintLabels(this.drawing, labels, this.base, this.revision < 0 || this.mode !== view.mode, scale);
      this.mode = view.mode;
      paintState(this.drawing, view, 'click');
      paintBeyond(this.drawing, view.beyond);
      paintEvents(this.drawing, events);
    }
    this.rotation.update(this.drawing.body, view.gyro);
    this.tell(scene, view.now, view.gyro);
    Object.assign(this, {scene, paused, revision:ready ? -1 : revision, sequence:ready ? 0 : sequence});
    const running = scene.playing && !paused;
    this.back.disabled = scene.at === 0;
    this.next.disabled = scene.at >= scene.beats.length - 1;
    mark(this.on, 'data-goes', running);
    const title = running ? 'Pause' : scene.playing ? 'Play' : 'Replay';
    put(this.on.lastChild, title);
    mark(this.on, 'aria-label', title);
    mark(this.on, 'title', title);
    if (running) this.frame = requestAnimationFrame(() => this.draw());
  }
  tell(scene, now, gyro) {
    const {at, beats, cue, playing} = scene, beat = beats[at], leaving = beat?.part === 'leave';
    const [info, steps, line] = this.find('scene').children;
    if (this.scene?.index !== scene.index || this.scene?.beats.length !== beats.length) {
      steps.replaceChildren(...beats.map(({act}, i) => h('li', {}, h('button', {type: 'button', title: act,
        'aria-label': 'Step ' + (i + 1) + ', ' + act, onclick: () => this.step(i)}, h('b')))));
    }
    [...steps.children].forEach((node, i) => {
      mark(node, 'aria-current', i === at && 'step');
      mark(node, 'data-done', i < at);
      mark(node, 'data-part', beats[i].part);
      if (i === at) node.style.setProperty('--progress', (now - cue.start) / Math.max(1, cue.end - cue.start));
    });
    put(info.firstChild, playing ? 'Step ' + (at + 1) + ' of ' + beats.length : 'Complete');
    const {kind, label} = this.selected;
    const phase = leaving ? 'Exit ' : beat?.part === 'enter' ? 'Enter ' : 'Use ';
    const afterCursor = scene.name === 'Gyro Cursor' && beats.slice(0, at).some(b => b.part === 'leave');
    const action = kind === 'buttons' ? (this.selected.side === 2 && beat?.part === 'enter' ? phase + scene.name : this.choice.label)
      : kind === 'motion' ? label : phase + (afterCursor ? 'Gyro' : scene.name);
    const menu = kind === 'buttons' && scene.name === 'Menu';
    put(info.lastChild, playing ? action : menu ? 'Menu stays on' : 'Back in Base');
    mark(line, 'data-leaving', leaving);
    const entering = beat?.part === 'enter';
    const act = beat?.act ?? 'Gesture complete';
    put(line.firstChild, act);
    destination(line.children[1], entering && this.selected.tone ? {name: scene.name, goal:this.selected.tone} : cue?.target);
    const threshold = gyro.step && beat?.part === 'use' ? ' Minimum movement threshold ' + gyro.threshold + '.' : '';
    put(line.lastChild, beat ? beat.result + threshold : 'Replay or choose another gesture.');
    outline(this.drawing, leaving || entering ? cue : null, entering);
  }
}
