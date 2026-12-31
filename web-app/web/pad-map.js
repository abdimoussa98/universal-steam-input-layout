// One connected silhouette, interpolated in eighths. The contact and the
// actual press are independent of the animation clock.
import {s, mark, put} from './dom.js';
import {wayOf, ways} from './art.js';

const reduced = matchMedia('(prefers-reduced-motion: reduce)');
const blend = (a, b, t) => a.map((v, i) => v + (b[i] - v) * t);
const attr = (node, props) => Object.entries(props).forEach(([name, value]) => mark(node, name, value));
const cross=[[0,80],[17,80],[22.523,80],[27,75.523],[27,70],[27,55.667],[27,41.333],[27,27]];
const root2=Math.SQRT1_2, bez=4/3*Math.tan(Math.PI/16);
const diag=70.45+29.55*root2,offset=29.55*bez;
const full=[[0,100],[70.45,100],[70.45+offset,100],[diag-offset*root2,diag+offset*root2],[diag,diag],[diag,diag],[diag,diag],[diag,diag]];
// The entire outside boundary is one closed shape. Mirror each eighth around the pad.
function outline(points){
 let d='M0 '+(-points[0][1]);
 for(let i=0;i<4;i++){
  const place=([x,y])=>[[x,-y],[y,x],[-x,y],[-y,-x]][i].join(' ');
  const direct=points.map(place),back=points.map(([x,y])=>place([y,x]));
  d+='L'+direct[1]+'C'+direct.slice(2,5).join(' ')+'C'+direct.slice(5,8).join(' ')+
     'C'+[back[6],back[5],back[4]].join(' ')+'C'+[back[3],back[2],back[1]].join(' ')+'L'+back[0];
 }
 return d+'Z'
}
const angle=Math.PI/8,cs=Math.cos(angle),sn=Math.sin(angle),k=4/3*Math.tan(angle/4);
const circle=[[0,1],[0,1],[k,1],[sn-k*cs,cs+k*sn],[sn,cs],[sn+k*cs,cs-k*sn],[(1-k)*root2,(1+k)*root2],[root2,root2]];


const rest = [0, 0, 0, 0], thumb = 12;
const label = () => s('text', {class:'pad-label', 'text-anchor':'middle', 'dominant-baseline':'central'});
const limit = n => Math.min(1, Math.max(0, n));

export class PadMap {
  constructor(parent, [w, h] = [100, 100]) {
    this.face = s('path');
    this.seams = s('path');
    this.hub = s('rect');
    this.words = Array.from({length:5}, label);
    this.shape = s('g', {class:'pad-keys'}, this.face, this.seams, this.hub, this.words);
    this.rim = s('g', {class:'pad-caption'});
    this.targets = s('g', {class:'tap-ends'}, [0,180].map(turn =>
      s('path', {transform:'rotate('+turn+')', d:'M-83 -89 H83 L45 -45 A64 64 0 0 0 -45 -45 Z'})));
    this.orbit = s('circle', {class:'scroll-path', r:70});
    this.line = s('line', {class:'swipe-path'});
    this.evidence = s('g', {class:'pad-contact'}, s('circle', {r:thumb}), s('circle', {r:4}));
    this.node = s('g', {class:'pad-map', 'aria-hidden':'true', transform:'scale('+w/100+' '+h/100+')'},
      this.shape, this.targets, this.orbit, this.rim, this.line, this.evidence);
    parent.append(this.node);
    this.pose = this.goal = rest;
  }
  // Hover is only a drawing. A real contact always takes priority.
  hover(at) {
    this.at = at;
    if (this.state) this.paint(...this.state);
  }
  paint(pad, contact, mode, pending) {
    this.state = [pad, contact, mode, pending];
    const {touching, click, swiped, circling, capture} = contact;
    const at = touching ? [contact.x, contact.y] : this.at;
    const active = circling || swiped != null || capture || pending;
    if (!active || !this.pad) this.pad = pad;
    const {inner, outer, ring, centre, swipe, touch, circle} = this.pad;
    const action = swiped != null || circling;
    const open = pending && circle;
    const hidden = action || open || (!click && !capture && mode === 'touch' && at);
    const expanded = !hidden && (click || capture || mode === 'click' && at);
    const distance = at && Math.hypot(...at);
    const middle = capture ? capture === 'middle' : distance < inner;
    const choice = !at || hidden ? -1 : middle ? 4 : distance > outer ? wayOf(...at) : -1;
    const whole = !!(capture || click);
    const key = [choice, click, capture, circling, swiped, !!open, mode, !!hidden, !!expanded].join();
    if (this.last !== key || this.labels !== this.pad) {
      this.last = key;
      this.labels = this.pad;
      attr(this.node, {'data-hit':choice, 'data-press':!!click, 'data-scroll':!!circling, 'data-window':!!open,
        'data-touch':mode === 'touch' && !whole, 'data-capture':capture || null});
      [...ring, centre].forEach((binding, i) => {
        const word = this.words[i];
        if (binding?.kind === 'wheel') {
          const [,direction] = binding.text.split(' ');
          word.replaceChildren(s('tspan',{x:0,y:-7},'Scroll '), s('tspan',{x:0,y:7},direction));
        } else put(word, binding?.cap ?? '');
        mark(word, 'data-lit', i === choice);
        mark(word, 'font-size', binding?.cap.length === 1 ? 21 : 14);
      });
      const captions = swipe.map((v, i) => v?.cap || (i === 0 ? touch?.cap : i === 2 && circle ? 'double tap: Scroll' : ''));
      if (action || open) {
        const axis = swiped ?? 0;
        captions.fill('');
        captions[axis] = open ? 'Tap again' : circling ? 'Circular Scroll' : swipe[axis]?.text;
        captions[(axis+2)%4] = open ? 'Tap again' : 'Lift to release';
      }
      this.describe(captions, action || !!open);
      this.move([Number(!!expanded), Number(whole && middle), Number(whole && !middle), Number(!!hidden)]);
    }
    mark(this.evidence, 'opacity', at ? 1 : 0);
    if (at) mark(this.evidence, 'transform', 'translate('+at.map(n => n*100).join(' ')+')');
    const pull = touching && !click && !capture && swipe.some(Boolean);
    const [x, y] = contact.origin ?? [0, 0];
    const dx = contact.x - x, dy = contact.y - y, length = Math.hypot(dx, dy);
    const show = pull && length*100 > thumb+8;
    mark(this.line, 'opacity', show ? 1 : 0);
    if (show) {
      const fraction = 1 - (thumb+7)/(length*100);
      attr(this.line, {x1:x*100, y1:y*100, x2:(x+fraction*dx)*100, y2:(y+fraction*dy)*100});
    }
  }
  describe(words, strong) {
    const key = words.join('|') + strong;
    if (this.caption === key) return;
    this.caption = key;
    const group = s('g', {'data-action':strong});
    words.forEach((word, i) => {
      if (!word) return;
      const text = label(), [x, y] = ways[i];
      mark(text, 'class', 'pad-label felt');
      put(text, word);
      mark(text, 'font-size', word.length > 8 ? 15 : 16);
      if (word.length > 14) attr(text, {textLength:132, lengthAdjust:'spacingAndGlyphs'});
      group.append(s('g', {transform:'translate('+x*100+' '+y*100+') rotate('+[0,90,0,-90][i]+')'}, text));
    });
    const old = this.rim.lastElementChild;
    this.rim.append(group);
    if (old) {
      if (reduced.matches) old.remove();
      else {
        old.animate([{opacity:1},{opacity:0}], {duration:120,fill:'forwards'}).onfinish = () => old.remove();
        group.animate([{opacity:0},{opacity:1}], 150);
      }
    }
  }
  move(goal) {
    if (goal.every((n, i) => n === this.goal[i])) return this.draw();
    const start = document.timeline.currentTime ?? performance.now(), from = this.pose;
    this.goal = goal;
    cancelAnimationFrame(this.frame);
    const tick = now => {
      const t = reduced.matches ? 1 : limit((now-start)/300);
      this.pose = blend(from, goal, (1-Math.cos(Math.PI*t))/2);
      this.draw();
      if (t < 1) this.frame = requestAnimationFrame(tick);
    };
    tick(start);
  }
  draw() {
    const [expand, single, edge, retract] = this.pose;
    const grow = expand*(1.8-.8*expand), size = 1-retract, round = 1-(1-limit(retract/.56))**2;
    const points = cross.map((p,i) => blend(blend(p,full[i],grow),circle[i].map(n => 80*n),round));
    const {inner, outer, ring, centre} = this.pad;
    const half = 27 + expand*(inner*100-thumb-27) + edge*((outer-inner)*100+thumb) + single*(100-inner*100+thumb);
    const corner = Math.min(half, half*(1-(1-expand)**2+round)*(1-single)+29.55*single);
    attr(this.shape, {transform:'scale('+size+')', opacity:limit(size*5)});
    mark(this.face, 'd', outline(points));
    const reach = points[7][0];
    attr(this.seams, {d:'M-'+reach+' -'+reach+'L'+reach+' '+reach+'M-'+reach+' '+reach+'L'+reach+' -'+reach, opacity:1-single});
    attr(this.hub, {x:-half, y:-half, width:2*half, height:2*half, rx:corner});
    mark(this.rim, 'opacity', limit(1-grow*2));
    const r = (points[0][1]+half)/2;
    ways.forEach(([x,y],i) => {
      const turn = ring[i]?.cap.length > 1 ? x*90*expand : 0;
      attr(this.words[i], {transform:'translate('+x*r+' '+y*r+') rotate('+turn+')', opacity:limit(1-2*single-3*retract)});
    });
    const center = this.words[4];
    const fullName = single > .6 && centre?.text;
    put(center, fullName || centre?.cap || '');
    attr(center, {opacity:limit(1-2*edge-3*retract), 'font-size':14+single*4});
  }
}


// A paused illustration. It never sends input to the live Playground.
export class PadLesson {
  constructor(find) {
    this.section = find('pad-lesson');
    this.map = new PadMap(find('example-pad'));
    this.play = find('example-play');
    this.layer = find('example-layer');
    this.output = find('example-output');
    this.note = find('pad-explain');
    this.buttons = [...this.section.querySelectorAll('.pick button')];
    this.buttons.forEach((button, i) => button.onclick = () => this.reset(i));
    this.play.onclick = () => {
      if (this.playing) return this.pause();
      if (this.elapsed >= 4600) this.reset();
      this.playing = true;
      put(this.play, 'Pause');
      const start = (document.timeline.currentTime ?? performance.now())-this.elapsed;
      const step = now => {
        this.elapsed = now-start;
        this.draw();
        if (this.elapsed < 4600) this.frame = requestAnimationFrame(step);
        else this.pause();
      };
      this.frame = requestAnimationFrame(step);
    };
    find('example-reset').onclick = () => this.reset();
  }
  load(pad) {
    this.pad = pad;
    this.section.hidden = !pad?.centre || !pad.ring[1];
    this.reset(0);
  }
  pause() {
    this.playing = false;
    cancelAnimationFrame(this.frame);
    put(this.play, this.elapsed >= 4600 ? 'Replay' : 'Play');
  }
  reset(index = this.index) {
    if (this.section.hidden) return;
    this.index = index;
    this.elapsed = 0;
    this.pause();
    this.buttons.forEach((button,i) => mark(button,'aria-pressed',String(i === index)));
    put(this.note, [
      'Press in the center and slide out. Middle Click stays down until you release.',
      'Both regions overlap here. The center wins the first press, even if you slide to the edge.',
      'Press the edge and slide across. Mouse Buttons stays active through neutral. Lift to choose again.',
    ][index]);
    this.draw();
  }
  draw() {
    const {inner, outer, centre, ring} = this.pad;
    const t = this.elapsed, edge = this.index === 2;
    const start = [0, (inner+outer)/2, .91][this.index];
    const u = limit((t-1450)/1750);
    const x = start + ((edge ? -.91 : .91)-start)*(reduced.matches ? Math.round(u) : (1-Math.cos(Math.PI*u))/2);
    const click = t >= 750 && t < 4100;
    const capture = click ? edge ? 'edge' : 'middle' : null;
    this.map.paint(this.pad, {x, y:0, touching:t < 4100, click, capture}, 'click', false);
    put(this.layer, click ? edge ? 'Mouse Buttons' : 'Middle Click' : 'None');
    const binding = edge ? Math.abs(x) > outer && ring[x > 0 ? 1 : 3] : centre;
    put(this.output, click && binding ? binding.text : 'None');
  }
}
