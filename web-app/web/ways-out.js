// Playground exit previews and playback. Only Rust decides which routes are available.
import {h, mark, put} from './dom.js';
import {disclosure} from './controls.js';
import {destination, icon, outline} from './cues.js';
import {centerBinding} from './strip.js';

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
    const result = h('span');
    destination(result, items[0].cue);
    const label = cue => cue.how.replace(/^Press /,'').split(' + ').at(-1);
    const names = items.map(({cue}) => label(cue));
    const title = family === 'Other buttons' ? names.slice(0,-1).join(', ')+' or '+names.at(-1) : family;
    const head = h('button', {type:'button'}, h('b', {}, title), result);
    const keys = h('div', {id:'exit-keys-'+items[0].index, class:'exit-keys', role:'group', 'aria-label':title});
    const show = disclosure(head, keys);
    show(false);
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
      show(open);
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
    this.show = disclosure(toggle, box);
    this.show(this.open);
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
      this.show(this.open);
      this.measure();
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
    this.show(!!active && this.open);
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
