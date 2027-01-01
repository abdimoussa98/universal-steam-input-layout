// The Guide shares the exit probes and artwork, and runs its own playback session.
import {h, mark, press, put} from './dom.js';
import {Speed} from './controls.js';
import {catalog} from './guide.js';
import {destination, exitGroups, exitKey, icon, outline, printed} from './cues.js';
import {Rotation} from './aim.js';
import {Stage} from './stage.js';
import {Controller} from './controller.js';
import {paintLabels, paintState, paintBeyond, paintEvents} from './paint.js';

export class Scenes {
  constructor(find, app, read) {
    Object.assign(this, {find, app, read, stage: find('demo-stage')});
    this.rotation = new Rotation();
    this.exits = new ExitPreview(find, () => this.act('pause',true));
    this.lessons = [];
    this.player = find('gestures');
    this.speed = new Speed(find,'demo-speed',scale => this.act('scale',scale));
    new ResizeObserver(() => {
      if (this.demo && this.stage.clientWidth && Stage.words(this.drawing) !== this.drawing.words) {
        this.renderController();
        this.draw();
      }
    }).observe(this.stage);
    const button = (name, label, run, ...icons) => h('button', {type: 'button', id: 'scene-' + name, title: label,
      'aria-label': label, onclick: run}, icons.map(icon));
    this.back = button('back', 'Previous step', () => this.step(this.scene.at - 1), 'back');
    this.on = button('play', 'Play', () => this.scene.playing ? this.act('pause', !this.paused) : this.start(true), 'play', 'pause');
    this.on.append(h('span'));
    this.next = button('next', 'Next step', () => this.step(this.scene.at + 1), 'next');
    this.player.querySelector('.walk').append(button('restart', 'Restart', () => this.start(), 'restart'), this.back, this.on, this.next);
    document.addEventListener('visibilitychange', () => {
      if (this.demo && document.hidden) this.act('pause', true);
    });
  }
  load(groups, selection, {controller, feels, gyro, aim_button:aim}, base) {
    const dual = feels.includes('right_joystick');
    Object.assign(this, {selection, controller, base, feels});
    this.notes = {
      Gyro: 'Gyro mode stays on until you toggle it off. ' + (dual
        ? gyro === 'hold' ? 'Touch a stick and hold a mapped aim button such as ' + aim + ' to aim.' : 'Touch either stick to aim.'
        : gyro === 'hold' ? 'Hold an aim button such as ' + aim + ' to aim.' : 'No stick touch is required. Live motion needs a controller with gyro support.'),
      Gamepad: 'Both same-side pairs enter Gamepad from Base. To exit, hold either menu button and click either stick.',
      'Mod 2': 'Tap both together to toggle Gyro. For Mod 2, hold one modifier, then add the other.',
      'Held Gyro': 'This gesture uses touch. You don’t need to press the stick in.',
      'Circle to scroll': 'Either end works for the second touch. The direction you circle determines which way you scroll.'
    };
    const previous = this.path;
    this.lessons = catalog(this.read(JSON.stringify(groups)));
    this.select(previous);
  }
  get path() { return this.selected?.options[this.selected.side].path; }
  get choice() { return this.selected.choices[this.selected.side]; }
  select(path) {
    const row = this.lessons.find(r => r.options.some(o => o.path === path)) ?? this.lessons[0];
    this.selected = row;
    row.side = Math.max(0,row.options.findIndex(o => o.path === path));
  }
  describe() {
    const {name,tone,label,kind,options,side} = this.selected;
    const title = this.find('scene-title'), note = this.find('scene-note');
    const option = options[side];
    put(title,kind === 'buttons' ? label + ' · ' + option.detail : label);
    put(this.find('scene-shortcut'),[option.text,kind !== 'buttons' && option.detail].filter(Boolean).join(' · '));
    mark(title,'data-tone',tone);
    note.replaceChildren(this.notes[name] ?? '');
    if (name === 'Gyro') note.append(' ',h('a',{href:'#turning'},'At the edge'));
    const button = kind === 'buttons', index = this.choice?.index ?? this.selected.index;
    const row = this.lessons.find(r => (r.kind === 'buttons') !== button &&
      (r.index === index || r.choices.some(o => o.index === index)));
    if (this.origin) {
      note.append(h('button',{type:'button',onclick:() => history.back()},'← Back to ' + this.origin));
    } else if (row) {
      const dest = row.options.find(o => o.index === index) ?? row.options[0];
      note.append(h('button',{type:'button',onclick:() => this.visit(dest.path,true)},
        button ? 'Use ' + row.label : 'See all ' + row.label + ' presses'));
    }
    note.hidden = !note.textContent;
  }
  bookmark() {
    return {at:this.now, scale:this.speed.scale, playing:!this.paused && this.scene.playing,
      before:this.before, origin:this.origin, y:scrollY, selection:this.selection};
  }
  clearMotion() {
    this.rotation.reset();
    if (!this.drawing) return;
    this.drawing.flights.replaceChildren();
    for (const part of this.drawing.parts.values()) part.map?.clear();
  }
  show(open, bookmark, origin) {
    cancelAnimationFrame(this.frame);
    this.clearMotion();
    this.exits.reset();
    this.demo?.free();
    this.demo = null;
    this.stage.replaceChildren();
    if (!open) return;
    this.origin = origin ?? bookmark?.origin;
    this.describe();
    this.scene = null;
    this.demo = this.app.demonstration(this.selection);
    if (bookmark) this.speed.set(bookmark.scale);
    this.demo.scale(this.speed.scale);
    this.renderController();
    this.start();
    if (bookmark?.at) {
      this.act('seek',bookmark.at);
      if (!bookmark.before) this.act('pause',false);
      if (!bookmark.playing) this.act('pause',true);
    } else if (bookmark?.playing) this.act('pause',false);
    else if (origin && this.selected.kind !== 'buttons') {
      const use = this.scene.beats.findIndex(beat => beat.part === 'use');
      if (use > 0) this.step(use);
    }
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
    this.clearMotion();
    this.before = !running;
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
    if (name === 'seek' || name === 'go_to' || name === 'pause' && !args[0]) this.exits.reset();
    if (name === 'pause' && !args[0]) { this.before = false; this.demo.wake(); }
    if (name === 'go_to' || name === 'seek') {
      this.before = true;
      this.clearMotion();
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
    const a = printed(this.drawing.art,'button_diamond/button_a');
    for (const beat of scene.beats) beat.act = beat.act.replace(/\bA\b/g, a);
    // The first input is already down at time zero. Preview its location on Base until Play.
    const ready = paused && !scene.begun && scene.at === 0;
    if (ready) {
      paintLabels(this.drawing, this.base, this.base, true, scale);
      paintState(this.drawing, {timers:[], surfaces:{}, scale}, 'both');
      paintBeyond(this.drawing, []);
    } else {
      if (labels) paintLabels(this.drawing, labels, this.base, this.revision < 0 || this.mode !== view.mode, scale);
      this.mode = view.mode;
      paintState(this.drawing, view, 'both');
      paintBeyond(this.drawing, view.beyond);
      paintEvents(this.drawing, events);
    }
    this.rotation.update(this.drawing.body, view.gyro);
    this.now = view.now;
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
    this.exits.update(at,leaving && cue,this.drawing.art);
    const choice = this.exits.choice;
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
      : kind === 'motion' ? label : phase + (cue?.routes?.name ?? (afterCursor ? 'Gyro' : scene.name));
    const menu = kind === 'buttons' && scene.name === 'Menu';
    put(info.lastChild, playing ? action : menu ? 'Menu stays on' : 'Back in Base');
    mark(line, 'data-leaving', leaving);
    const entering = beat?.part === 'enter';
    const [act, result] = choice ? this.exits.describe() : [beat?.act ?? 'Gesture complete',beat?.result];
    put(line.firstChild, act);
    destination(line.children[1], entering && this.selected.tone ? {name: scene.name, goal:this.selected.tone} : choice ?? cue?.target);
    const threshold = gyro.step && beat?.part === 'use' ? ' Minimum movement threshold ' + gyro.threshold + '.' : '';
    const hint = cue?.routes?.ways.some(w => w.kind === 'press') && !choice ? ' Or press one button to send its binding.' : '';
    put(line.lastChild, beat ? result + threshold + hint : 'Replay or choose another gesture.');
    outline(this.drawing, leaving || entering ? choice ?? cue : null, entering, cue?.routes?.ways);
  }
}

// A choice inspects the frozen step without moving either set of hands.
// Resume, seek and restart restore the scripted cue.
class ExitPreview {
  constructor(find, inspect) {
    this.box = find('scene-exits');
    this.inspect = inspect;
    this.rows = h('div',{class:'exit-options'});
    this.keys = h('div',{class:'exit-keys'});
    this.box.append(h('div',{class:'step-info'},h('b',{},'Ways out'),h('span',{},'Choose an exit to preview')),
      this.rows, this.keys);
  }
  reset() {
    this.box.hidden = true;
    this.at = this.choice = null;
  }
  update(at, cue, art) {
    const ways = cue?.routes?.ways;
    if (!ways || ways.length < 2) return this.reset();
    if (this.at === at) return;
    this.at = at;
    this.box.hidden = false;
    const groups = exitGroups(ways,art,true);
    if (ways.some(w => w.kind === 'hold')) {
      const order = ['sticks','press','hold','release'];
      groups.sort((a,b) => order.indexOf(a.cue.kind) - order.indexOf(b.cue.kind));
    }
    this.keys.hidden = true;
    this.rows.replaceChildren(...groups.map(group => {
      const {cue:way, title, items} = group;
      const label = {sticks:'Both sticks', vertical:'Left stick up or down',
        hold:'Hold ' + printed(art,way.controls[0])}[way.kind] ?? title;
      const target = h('span');
      destination(target, way.during ?? way);
      const button = h('button',{type:'button','data-kind':way.kind},label,' ',target);
      const matches = item => item.controls.length === cue.controls.length &&
        item.controls.every(id => cue.controls.includes(id) || cue.controls.includes(id.split('/')[0]));
      press(button,items.some(({cue}) => matches(cue)));
      button.onclick = () => {
        for (const row of this.rows.children) press(row,row === button);
        this.keys.hidden = items.length < 2;
        this.keys.replaceChildren(...items.map(item => {
          const key = exitKey(item);
          key.onclick = () => {
            for (const k of this.keys.children) press(k,k === key);
            this.choose(item.cue);
          };
          return key;
        }));
        this.choose(way);
      };
      return button;
    }));
  }
  choose(cue) {
    this.choice = cue;
    this.inspect();
  }
  describe() {
    const {kind, name, during, how, output} = this.choice;
    if (during) return [how, during.name + ' takes over. Release to return to ' + name + '. A quick tap can toggle Gyro.'];
    if (kind === 'press') return [output ? how : 'Press one highlighted button',
      (output ? 'This also sends ' + output + '.' : 'The button still sends its mapped action.') + ' ' + name + ' stays on.'];
    if (kind === 'click') return [how, 'Hold the menu button, click the stick and release the stick first. Return to ' + name + '.'];
    if (kind === 'sticks') return ['Push both sticks out together','Return to ' + name + '.'];
    return [how, 'Return to ' + name + '.'];
  }
}
