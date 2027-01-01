// One catalog, two presentations. A disclosure never changes the current lesson.
import {currentPage, h, mark, put} from './dom.js';
import {disclosure, revealSelection} from './controls.js';

const groups = {stateful:'Stateful layers', held:'Held layers', buttons:'Button gestures', motion:'Trackpad gestures'};
const tone = {scroll:'circle', swipe:'arrow', pointer:'mouse'};
const slots = {
  buttons:['tap','repeat','hold'], scroll:['top','bottom'],
  swipe:['up','right','down','left'], arrow:['up','right','down','left'], mouse:['up','right','down','left']
};
const button = (attrs, ...children) => h('button',{type:'button',...attrs},children);
const span = text => h('span',{},text);
const article = {
  wasd:['Left stick','WASD modifier'], turning:['Right stick','Turning ramps'],
  trackpads:['Left trackpad',''], 'right-pad':['Right trackpad',''], touchpad:['Touchpad',''],
  sensitivity:['Sensitivity','']
};
const topicOf = id => ({wasd:'sticks',turning:'sticks','right-pad':'trackpads',touchpad:'trackpads'})[id] ?? id;

export function catalog(data) {
  const last = ['arrow','mouse','middle','swipe','scroll','pointer'];
  return Object.keys(groups).flatMap(kind => {
    const scenes = data.find(g => g.kind === kind)?.scenes ?? [];
    return scenes.sort((a,b) => last.indexOf(a.id)-last.indexOf(b.id)).map(scene => {
      const {id,name,choices} = scene;
      const keys = slots[kind] ?? slots[id] ?? ['left','right'];
      const options = choices.length ? choices.map((choice,i) => {
        let [text,detail] = choice.label.split(' · ');
        if (id === 'scroll') text = 'Hold at ' + text.toLowerCase();
        return {...choice, text, detail:choice.result ?? detail, key:keys[i]};
      }) : [{text:scene.shortcut,key:''}];
      for (const option of options) {
        option.path = ['gestures',kind,id,option.key].filter(Boolean).join('/');
      }
      return {...scene,kind,options,side:0,label:id === 'scroll' ? 'Circular scroll' : name,tone:scene.tone ?? tone[id]};
    });
  });
}

export class Guide {
  constructor(find, scenes, navigate) {
    Object.assign(this,{find, scenes, navigate});
    this.row = find('lesson-row');
    this.menu = find('lesson-list');
    this.showList = disclosure(this.row, this.menu, 'lessons');
    this.mobile = matchMedia('(max-width:800px), (max-height:520px) and (max-width:1180px) and (orientation:landscape)');
    this.orientation = matchMedia('(orientation:landscape)');
    this.row.onclick = () => this.disclose(!this.open);
    this.resize = () => {
      if (!this.mobile.matches) this.restore();
      this.disclose(false);
    };
    this.mobile.addEventListener('change',this.resize);
    this.orientation.addEventListener('change',this.resize);
    this.key = e => {
      if (this.open && e.key === 'Escape') {
        this.disclose(false);
        this.row.focus();
      }
    };
    this.dismiss = e => {
      if (!this.open || this.row.parentNode.contains(e.target)) return;
      this.disclose(false);
      if (e.target.closest('#gestures, #trackpads, #wasd, #turning, #sensitivity')) {
        e.preventDefault();
        e.stopPropagation();
      }
    };
    document.addEventListener('keydown',this.key);
    document.addEventListener('click',this.dismiss,true);
  }
  destroy() {
    this.mobile.removeEventListener('change',this.resize);
    this.orientation.removeEventListener('change',this.resize);
    document.removeEventListener('keydown',this.key);
    document.removeEventListener('click',this.dismiss,true);
  }
  restore() {
    this.topic = topicOf(this.page);
    this.group = this.path?.split('/')[1];
  }
  disclose(open) {
    this.open = open;
    if (open) this.restore();
    this.update();
  }
  branch(kind, id, name, panel, run) {
    const toggle = button({onclick:run}, span(name));
    this.branches.push({kind, id, show:disclosure(toggle, panel)});
    return h('div', {['data-'+kind]:id}, toggle, panel);
  }
  section(id, name, children) {
    const panel = h('div',{id:'lessons-'+id},children);
    return this.branch('topic', id, name, panel, () => {
      this.topic = this.topic === id ? '' : id;
      if (this.topic === topicOf(this.page)) this.restore();
      else this.group = '';
      this.update();
    });
  }
  leaf(path, title, hint, attrs = {}) {
    const node = button({...attrs,'data-path':path,onclick:() => this.visit(path)},span(title),hint && h('small',{},hint));
    this.links.set(path,node);
    return node;
  }
  entry(row) {
    const {index,options,label,tone} = row;
    const attrs = {'data-scene':index,'data-tone':tone};
    if (options.length === 1) {
      row.button = this.leaf(options[0].path,label,options[0].text,attrs);
      return row.button;
    }
    const heading = h('div',{...attrs,class:'gesture-name'},label);
    const buttons = options.map(({text,detail,path},i) => this.leaf(path,text,detail,{'data-option':i}));
    row.button = heading;
    row.optionsNode = h('div',{class:'shortcuts',role:'group','aria-label':label},buttons);
    return h('div',{class:'gesture-choices'},heading,row.optionsNode);
  }
  load(lessons, {pads,buttons}) {
    this.links = new Map();
    this.branches = [];
    const lists = [];
    for (const [kind,name] of Object.entries(groups)) {
      const rows = lessons.filter(r => r.kind === kind);
      if (!rows.length) continue;
      const id = 'gestures-' + kind;
      const panel = h('div',{id},rows.map(r => this.entry(r)));
      lists.push(this.branch('group',kind,name,panel,() => {
        this.group = this.group === kind ? '' : kind;
        this.update();
      }));
    }
    const pages = ids => ids.map(id => this.leaf(id,...article[id]));
    const sections = [this.section('gestures','Gestures',h('div',{id:'scenes'},lists))];
    this.pad = pads.left_trackpad?.centre && pads.right_trackpad?.centre ? 'trackpads'
      : pads.center_trackpad ? 'touchpad' : null;
    if (this.pad === 'touchpad') {
      const swipe = lessons.find(r => r.id === 'swipe');
      this.find('touchpad-swipes').replaceChildren(...swipe.options.map(({path,key},i) =>
        h('a',{id:i === 0 ? 'watch-swipe' : null,href:'#'+path},
          'Swipe ' + key + ' · ' + pads.center_trackpad.swipe[i].text)));
      const directions = pads.center_trackpad.ring.map(key => key.text).join(' ');
      const mute = buttons['switch/button_capture']?.tap;
      put(this.find('touchpad-click'),'Press the touchpad for ' + directions + '.' +
        (mute ? ' Press Mute for ' + mute.text + '.' : ''));
    }
    if (this.pad) sections.push(this.section('trackpads','Trackpads',pages(this.pad === 'touchpad' ? ['touchpad'] : ['trackpads','right-pad'])));
    sections.push(this.section('sticks','Sticks',pages(['wasd','turning'])),...pages(['sensitivity']));
    this.menu.replaceChildren(...sections);
  }
  resolve(path) {
    if (!path) return '';
    const old = {guide:'gestures',modes:'gestures',controls:'gestures',steam:'gestures',sticks:'wasd'};
    if (Object.hasOwn(old,path)) path = old[path];
    if (path === 'trackpads' && this.pad === 'touchpad') path = 'touchpad';
    if (this.links.has(path)) return path;
    if (path === 'gestures') return this.scenes.path;
    if (!(Object.hasOwn(article,path) || path.startsWith('gestures/'))) return '';
    const kind = path.split('/')[1];
    return (this.scenes.lessons.find(row => row.kind === kind) ?? this.scenes.lessons[0]).options[0].path;
  }
  visit(path, related = false) {
    const mobile = this.mobile.matches;
    const active = this.path === path;
    this.disclose(false);
    if (!active) this.navigate(path,related);
    if (mobile) {
      this.row.focus({preventScroll:true});
      if (this.row.getBoundingClientRect().top < 0) this.row.scrollIntoView({block:'start'});
    } else this.links.get(path)?.focus({preventScroll:active});
  }
  select(path) {
    this.path = path;
    const [page] = path.split('/');
    this.page = page;
    this.restore();
    const row = this.scenes.selected;
    const option = row.options[row.side];
    const [label,shortcut] = article[page] ?? [row.label,[option.text,option.detail].filter(Boolean).join(' · ')];
    mark(this.row,'data-tone',page === 'gestures' && row.tone);
    put(this.row.querySelector('strong'),label);
    put(this.row.querySelector('small'),shortcut);
    this.disclose(false);
    return page === 'gestures' ? 'Gestures' : label;
  }
  update() {
    this.showList(!this.mobile.matches || this.open);
    for (const {kind,id,show} of this.branches) show(this[kind] === id);
    for (const [path,node] of this.links) currentPage(node, path === this.path);
    if (this.topic === topicOf(this.page)) {
      revealSelection(this.mobile.matches ? this.menu : this.menu.parentElement, this.links.get(this.path));
    }
  }
}
