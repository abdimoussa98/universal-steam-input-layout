// A route is a preview until Play. Keep Rust indices in closures, never
// in button.cue (a native boolean in WebKit).
import {h, mark, press, put} from './dom.js';
import {disclosure} from './controls.js';
import {destination, exitGroups, icon, outline} from './cues.js';
import {centerBinding} from './strip.js';

const key = text => h('kbd',{},text);
const shoulder = {L1:'Left bumper',R1:'Right bumper',L2:'Left trigger',R2:'Right trigger'};
function target(cue) {
  const node = h('strong');
  destination(node, cue.during ?? cue);
  return node;
}
function summary({cue,items,keys,prefix,pair}) {
  if (keys) return [prefix && key(prefix),prefix && ' + ',...keys.flatMap((k,i) => [i ? ' or ' : '',key(k)])];
  if (pair) return ['Hold ',key(pair[0]),', click ',key(pair[1])];
  const label = items[0].key;
  const note = shoulder[label] && h('small',{},' ' + shoulder[label]);
  if (cue.during) return ['Hold ',key(label),note,
    h('small',{class:'return'},'Release ' + label + ' to return to ' + cue.name + '.')];
  if (cue.kind === 'release') return ['Release ',key(label),note];
  return [cue.how];
}

export class ExitPanel {
  constructor(host, {preview,play,stop}) {
    Object.assign(this,{host,preview,play,stop});
    this.live = host.id === 'live-exits';
    this.open = true;
    const toggle = h('button',{type:'button',id:this.live ? 'show-exits' : 'show-scene-exits'});
    this.box = h('div',{class:'exit-options',id:this.live ? 'routes' : 'scene-routes'});
    host.append(h('header',{},'Ways out',toggle),this.box);
    this.show = disclosure(toggle,this.box);
    toggle.onclick = () => {
      this.clear();
      this.show(this.open = !this.open);
    };
    host.onkeydown = e => {
      if (e.key !== 'Escape') return;
      e.preventDefault();
      if (this.group) this.back();
      else this.clear();
    };
  }
  reset() {
    this.stop?.();
    this.host.hidden = true;
    this.token = this.group = this.item = this.choice = null;
    this.show(false);
    this.box.replaceChildren();
  }
  mount(token, routes, art) {
    if (this.token === token) return;
    this.reset();
    this.token = token;
    if (!routes || !routes.ways.length) return;
    this.host.hidden = false;
    this.show(this.open);
    this.groups = exitGroups(routes.ways,art);
    this.list();
  }
  clear() {
    if (this.group) this.back(false);
    else this.highlight(null);
  }
  highlight(cue) {
    if (this.choice === cue) return;
    this.choice = cue;
    this.preview(cue);
  }
  inspect(button, cue) {
    const restore = () => this.highlight(this.item?.cue ?? this.group?.cue ?? null);
    const preview = () => { if (!button.disabled) this.highlight(cue); };
    button.onpointerenter = e => { if (e.pointerType === 'mouse') preview(); };
    button.onpointerdown = preview;
    button.onpointercancel = button.onpointerleave = button.onblur = restore;
    button.onfocus = () => { if (button.matches(':focus-visible')) this.highlight(cue); };
    return button;
  }
  list() {
    this.box.replaceChildren(...this.groups.map(group => {
      const row = h('button',{type:'button',class:'exit-row','data-kind':group.cue.kind,
        onclick:() => this.select(group)},h('span',{},summary(group)),target(group.cue));
      return this.inspect(row,group.cue);
    }));
  }
  select(group) {
    if (this.live) this.box.style.setProperty('--prior', this.box.offsetHeight + 'px');
    this.group = group;
    this.item = group.items.length === 1 ? group.items[0] : null;
    const back = h('button',{type:'button',onclick:() => this.back()},'All exits');
    this.description = h('div',{class:'exit-description','aria-live':'polite'});
    this.start = h('button',{type:'button',class:'exit-play',onclick:() => {
      this.start.disabled = true;
      this.play(this.item);
    }});
    this.box.replaceChildren(h('div',{class:'exit-tools'},back,this.description,this.start));
    this.keys = [];
    if (!this.item) {
      this.keys = group.items.map(item => this.inspect(h('button',{type:'button','aria-label':item.cue.how,
        onclick:() => this.choose(item)},item.key),item.cue));
      this.box.append(h('div',{class:'exit-keys',role:'group','aria-label':group.cue.how},this.keys));
    }
    this.choose(this.item);
    back.focus({preventScroll:true});
    if (this.box.getBoundingClientRect().bottom > innerHeight) this.box.scrollIntoView({block:'nearest'});
  }
  choose(item) {
    this.stop?.();
    this.item = item;
    this.describe();
    this.choice = item?.cue ?? this.group.cue;
    // Selection can follow hover on the same cue. Pause the lesson then too.
    this.preview(this.choice);
  }
  describe(status) {
    const cue = this.item?.cue, manual = this.live && cue?.manual;
    const title = !cue ? 'Choose a ' + (this.group.pair ? 'pair' : 'button') :
      cue.during ? 'Hold ' + this.item.key : cue.how;
    this.description.replaceChildren(h('div',{},title,' ',target(cue ?? this.group.cue)),
      cue?.during ? h('small',{},'Release to return to ' + cue.name + '.') :
      cue?.output ? h('small',{},'Also sends ' + cue.output) : '');
    this.start.disabled = !cue || manual || !!status;
    this.start.replaceChildren(...(status || manual ? [status || 'Manual'] : [icon('play'),this.live ? 'Play' : 'Play exit']));
    this.keys.forEach((button,i) => {
      press(button,this.group.items[i] === this.item);
      button.disabled = !!status;
    });
  }
  back(focus = true) {
    const index = this.groups.indexOf(this.group);
    this.stop?.();
    this.group = this.item = null;
    this.list();
    if (focus) this.box.children[index].focus({preventScroll:true});
    this.highlight(null);
  }
}

export class WaysOut {
  constructor(find, play) {
    this.find = find;
    this.panel = new ExitPanel(find('live-exits'),{
      preview:cue => outline(this.controller,cue),
      play:item => play(this.revision,item.index)
    });
    window.addEventListener('blur', () => this.clear());
    document.addEventListener('visibilitychange', () => this.clear());
  }
  clear() { this.panel.clear(); }
  reset() {
    this.panel.reset();
    this.panel.open = true;
    outline(this.controller,null);
  }
  update({routes,rail,surfaces,busy,epoch,route_revision:revision}, controller) {
    this.revision = revision;
    const active = !busy && routes;
    const binding = active?.goal === 'middle' && centerBinding(surfaces);
    put(this.find('rail-title'), active ? active.name : rail?.headline ?? 'Nothing is held');
    put(this.find('held-note'), active ? binding ? '· ' + binding : rail?.headline ?? '' : '');
    const token = [epoch,busy,revision].join();
    if (token === this.panel.token && controller === this.controller) return;
    outline(this.controller,null);
    this.controller = controller;
    mark(this.find('rail'),'data-routes',!!active);
    this.panel.mount(token,active,controller.art);
  }
}
