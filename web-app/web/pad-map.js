// One connected silhouette, interpolated in eighths. The contact and the
// actual press are independent of the animation clock.
import {s, mark, put, width} from './dom.js';
import {wayOf, ways, padPath} from './art.js';

const reduced = matchMedia('(prefers-reduced-motion: reduce)');
const blend = (a, b, t) => a.map((v, i) => v + (b[i] - v) * t);
const attr = (node, props) => Object.entries(props).forEach(([name, value]) => mark(node, name, value));
// Centered cross in pad coordinates. Each tip leaves 18 units to the rim.
const cross=[[0,82],[22,82],[28.19,82],[33.21,76.98],[33.21,70.79],[33.21,58.26],[33.21,45.74],[33.21,33.21]];
const tip = cross[0][1], hub = cross[7][0];
const root2=Math.SQRT1_2, bez=4/3*Math.tan(Math.PI/16);
// The last point of each arm is the shared 45 degree point on the pad corner.
function expandedArm(radius) {
  const end = 100 - radius, diag = end + radius*root2, offset = radius*bez;
  const joint = [diag,diag];
  return [[0,100],[end,100],[end+offset,100],[diag-offset*root2,diag+offset*root2],joint,joint,joint,joint];
}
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

const ease = t => { const u = limit(t); return u*u*(3-2*u); };
const tint = (a,b,t) => 'rgb('+blend(a,b,t).map(Math.round).join(',')+')';
const now = () => document.timeline.currentTime ?? performance.now();
const target = 'M-31 -46 A55.5 55.5 0 0 1 31 -46 Q41 -39 50 -49 L78 -77 Q87 -87 75 -92 Q69 -94 58 -94 H-58 Q-69 -94 -75 -92 Q-87 -87 -78 -77 L-50 -49 Q-41 -39 -31 -46Z';
// The first lift opens one window. Both ends are valid until the layout
// consumes the next contact or expires the timer, regardless of tap origin.
function secondTap(rimPath) {
  const line = s('path', {d:rimPath, pathLength:1});
  const ends = [-1,1].map(sign => s('g', {},
    s('path', {d:target, transform:'scale(1 '+(-sign)+')'}),
    s('text', {y:74*sign}, 'Hold to scroll')));
  return {node:s('g', {class:'tap-ends'}, ends, line), update(timer) {
    mark(line, 'stroke-dasharray', limit(1-timer.progress)+' 1');
  }};
}

export class PadMap {
  constructor(parent, [w,h] = [100,100], corner = 30, hintSize = 12) {
    // Inherit the physical pad's origin and rotation. Only its units change.
    this.corner = 100*corner/w;
    this.face = parent.querySelector('.face') ?? parent.querySelector('rect');
    this.scale = w/100;
    // The controller scales its small print independently of the pad geometry.
    this.hintSize = Math.min(13.5, hintSize);
    this.full = expandedArm(this.corner);
    this.arms = ways.map((_,i) => s('path', {transform:'rotate('+90*i+')'}));
    this.fold = s('path');
    this.hub = s('rect');
    this.words = Array.from({length:5}, label);
    this.shape = s('g', {class:'pad-keys'}, this.arms, this.fold, this.hub, this.words);
    this.rim = s('g', {class:'pad-caption'});
    // The right pad and the Guide use one top-centered perimeter for the base stroke and timer.
    // Keep the left pad's independent openings for its four swipe labels.
    const path = padPath({size:[200,200], corner:this.corner}, true);
    if (parent.dataset.pad !== 'left_trackpad') {
      this.border = s('path', {class:'pad-border', d:path});
      this.perimeter = this.border.getTotalLength();
      this.scrollCaption = s('g', {class:'scroll-caption'},
        s('text', {y:-11}, 'Circular Scroll'), s('text', {y:11}, 'Lift to release'));
    }
    this.gate = secondTap(path);
    this.orbit = s('g', {class:'scroll-path'}, Array.from({length:40}, (_,i) =>
      s('circle', {cx:72*Math.cos(i*Math.PI/20), cy:72*Math.sin(i*Math.PI/20), r:1.9})));
    this.line = s('line', {class:'swipe-path'});
    this.evidence = s('g', {class:'pad-contact'}, s('circle', {r:thumb}));
    this.node = s('g', {class:'pad-map', 'aria-hidden':'true', transform:'scale('+w/100+' '+h/100+')'},
      this.shape, this.border, this.orbit, this.rim, this.gate.node, this.scrollCaption, this.line, this.evidence);
    parent.append(this.node);
    this.pose = this.goal = rest;
  }
  hover(at) {
    this.at = at;
    if (this.state) this.paint(...this.state);
  }
  paint(pad, contact, mode, timer) {
    // A short action may finish drawing after lift, but never across input modes.
    if (this.state && this.state[2] !== mode) this.until = 0;
    this.state = [pad,contact,mode,timer];
    const {touching,swiped,circling,capture} = contact;
    const action = swiped != null || circling;
    // Both remains the input mode. Only the unpressed pad's drawing follows intent.
    const automatic = mode === 'both';
    const overlay = automatic ? contact.overlay : mode;
    const click = contact.click && !(automatic && action);
    if (!this.pad || !(action || capture || timer)) this.pad = pad;
    const {inner,outer,swipe} = this.pad;
    const open = !!(timer && this.pad.circle && mode !== 'click');
    const at = touching ? [contact.x,contact.y] : open || mode === 'both' ? null : this.at;
    const down = !!(click || capture);
    const hidden = !!(action || open || (!down && overlay === 'touch' && at));
    const expanded = !!(!hidden && (down || overlay === 'click' && at));
    const distance = at && Math.hypot(...at);
    const middle = capture ? capture === 'middle' : distance < inner;
    const choice = !at || hidden ? -1 : middle ? 4 : distance > outer ? wayOf(...at) : -1;
    if (open) this.gate.update(timer);
    this.contact(at, contact, touching && !down && swipe.some(Boolean) && (action || overlay === 'touch'));

    // A tap may be shorter than a frame of the expansion. Finish the stroke
    // visually, never holding input or delaying a new contact or second tap.
    const key = [!!touching,choice,click,capture,circling,swiped,open,mode,hidden,expanded].join();
    if (this.last === key && (this.returning || this.labels === this.pad)) return;
    this.last = key;
    clearTimeout(this.returning);
    this.returning = null;
    if (down || action) {
      if (this.owner !== (capture || 'gesture')) this.until = performance.now() + (down ? 250 : 315);
      this.owner = capture || 'gesture';
    } else {
      this.owner = null;
      if (!touching && !open && !reduced.matches && this.until > performance.now()) {
        mark(this.node, 'data-press', false);
        mark(this.node, 'data-settling', true);
        this.returning = setTimeout(() => { this.until = 0; this.returning = null; this.last = null; this.paint(...this.state); }, this.until-performance.now());
        return;
      }
      this.until = 0;
    }
    attr(this.node, {'data-hit':choice, 'data-press':!!click, 'data-scroll':!!circling, 'data-window':open,
      'data-touch':overlay === 'touch' && !down, 'data-capture':capture || null, 'data-left':swipe.some(Boolean),
      'data-clear':hidden && !open, 'data-preview':!down && choice >= 0});
    if (this.labels !== this.pad || this.automatic !== automatic) {
      this.automatic = automatic;
      this.write();
    }
    this.words.forEach((word,i) => mark(word,'data-lit',i === choice));
    this.arms.forEach((arm,i) => mark(arm,'data-lit',i === choice && !!click));
    this.describe(swiped);
    this.move([+expanded, +(down && middle), +(down && !middle), +hidden], down ? 235 : 310);
  }
  write() {
    const {ring,centre} = this.labels = this.pad;
    ring.forEach((binding,i) => {
      const cap = binding?.cap ?? '';
      put(this.words[i],cap);
      const size = cap.length === 1 ? 25 : 14.25;
      // Leave room at both ends, including on platforms with wider fonts.
      const room = i % 2 ? tip-hub-14 : 2*hub-18;
      const wide = width(cap,size,600) > room;
      attr(this.words[i], {'font-size':String(size), textLength:wide ? room : null,
        lengthAdjust:wide ? 'spacingAndGlyphs' : null});
    });
    const short = centre?.cap ?? '', long = centre?.text ?? '';
    const size = ring.some(binding => binding?.cap.length === 1) ? 16 : 15;
    if (this.automatic) {
      const full = centre?.id === 'mouse_button MIDDLE' ? 'Middle Click' : long || short;
      this.centerLabels = [short,full].map(text => ({text, width:width(text,size,700)}));
      this.words[4].replaceChildren();
      attr(this.words[4],{x:0,y:0,'font-size':size,lengthAdjust:'spacingAndGlyphs'});
      return;
    }
    this.suffix = s('tspan');
    const suffix = long.startsWith(short) ? long.slice(short.length) : '';
    this.extra = suffix;
    this.shift = width(suffix,size,600)/2;
    this.shortWidth = width(short,size,600);
    this.words[4].replaceChildren(short,this.suffix);
    attr(this.words[4], {'font-size':size,lengthAdjust:'spacingAndGlyphs'});
  }
  contact(at, contact, pull) {
    mark(this.evidence,'opacity',at ? 1 : 0);
    if (at) mark(this.evidence,'transform','translate('+at.map(n => n*100).join(' ')+')');
    if (contact.circling && this.scrollCaption) {
      // Fade the words as a thumb crosses them. The contact itself always stays visible.
      const dx = Math.max(0, Math.abs(contact.x*100)-48);
      const dy = Math.max(0, Math.abs(contact.y*100)-18);
      mark(this.scrollCaption, 'opacity', ease((Math.hypot(dx,dy)-thumb)/10));
    }
    if (contact.circling) for (const dot of this.orbit.children) {
      const gap = Math.hypot(contact.x*100-dot.cx.baseVal.value,contact.y*100-dot.cy.baseVal.value);
      mark(dot,'opacity',ease((gap-17)/6));
    }
    const [x,y] = contact.origin ?? [0,0];
    const dx = contact.x-x, dy = contact.y-y, length = Math.hypot(dx,dy)*100;
    const show = pull && length > 24;
    mark(this.line,'opacity',show ? 1 : 0);
    if (show) attr(this.line, {x1:x*100,y1:y*100,x2:contact.x*100-2400*dx/length,
      y2:contact.y*100-2400*dy/length,'stroke-dashoffset':10-(length-24)%10});
  }
  describe(swiped) {
    const {swipe,touch} = this.pad;
    const strong = swiped != null;
    const words = swipe.map((v,i) => v?.text || (i === 0 ? touch?.cap : ''));
    if (strong) {
      words.fill('');
      words[swiped] = swipe[swiped]?.text;
      words[(swiped+2)%4] = 'Lift to release';
    }
    const key = words.join('|');
    if (this.caption === key) return;
    this.caption = key;
    const old = this.rim.lastElementChild;
    const group = s('g', {'data-action':strong});
    this.rim.append(group);
    this.rimAlpha = null;
    this.gaps = words.map((word,i) => {
      if (!word) return 0;
      const [x,y] = ways[i], note = word === 'Lift to release';
      const size = note ? 14 : word.length > 16 ? this.hintSize : 17;
      const length = word.length > 16 ? 124 : Math.min(124, width(word,size,600));
      // A swipe keeps its original word at full opacity, even on a quick reversal.
      const previous = old?.querySelector('[data-side="'+i+'"]');
      if (previous?.textContent === word) {
        group.append(previous);
      } else {
        const text = label();
        put(text,word);
        attr(text, {class:'pad-label felt', 'font-size':size, 'data-release':note});
        if (length === 124) attr(text,{textLength:length,lengthAdjust:'spacingAndGlyphs'});
        const side = s('g',{'data-side':i,transform:'translate('+x*100+' '+y*100+') rotate('+[0,90,0,-90][i]+')'},text);
        group.append(side);
        if (old && !reduced.matches) side.animate([{opacity:0},{opacity:0,offset:.35},{opacity:1}],{duration:305,easing:'ease-in-out'});
      }
      return length/2+(this.border ? 9 : 8);
    });
    if (!old) return;
    if (reduced.matches) return old.remove();
    old.animate([{opacity:1},{opacity:0}],{duration:180,easing:'ease-in-out',fill:'forwards'}).onfinish = () => old.remove();
  }
  // The physical outline starts just after its top-left corner. Leave a
  // symmetrical opening on each side, closing it as the cross expands.
  outlineGaps(alpha) {
    if (this.rimAlpha === alpha) return;
    this.rimAlpha = alpha;
    if (this.border) {
      // The timer never inherits a text gap. Only the visible top label needs an opening.
      const gap = this.gaps[0]*Math.min(1,alpha*6);
      mark(this.border, 'stroke-dasharray', gap ? '0 '+gap+' '+(this.perimeter-2*gap)+' '+gap : null);
      return;
    }
    const straight = 100-this.corner, side = 2*straight+this.corner*Math.PI/2;
    const segments = [];
    let last = 0;
    this.gaps.forEach((half,i) => {
      const mid = straight + i*side, gap = Math.min(straight,half)*alpha;
      segments.push(mid-gap-last,2*gap);
      last = mid+gap;
    });
    segments.push(4*side-last+.5,0);
    this.face.style.setProperty('--rim-gaps',segments.map(n => n*this.scale).join(' '));
  }
  move(goal, duration) {
    if (goal.every((n,i) => n === this.goal[i])) {
      mark(this.node, 'data-settling', this.pose.some((n,i) => n !== goal[i]));
      return this.draw();
    }
    const start = now(), from = this.pose;
    this.goal = goal;
    cancelAnimationFrame(this.frame);
    const tick = time => {
      const t = reduced.matches ? 1 : limit((time-start)/duration);
      mark(this.node, 'data-settling', t < 1 || !!this.returning);
      this.pose = t === 1 ? goal : blend(from,goal,(1-Math.cos(Math.PI*t))/2);
      this.draw();
      if (t < 1) this.frame = requestAnimationFrame(tick);
    };
    tick(start);
  }
  draw() {
    const [expand,single,edge,empty] = this.pose, size = 1-empty;
    const u = limit(expand/Math.max(.00001,size)), grow = u*(1.8-.8*u), b = u*(.61+.39*u);
    const rounding = 1-(1-limit(empty/.56))**2;
    const {inner,outer,ring} = this.pad;
    const reach = (inner*100-thumb)*(1-edge) + outer*100*edge;
    const half = hub+(reach-hub+(100-inner*100+thumb)*single)*b;
    const corner = half*(1-(1-b)**2)*(1-single)+this.corner*single*b;
    const folding = !expand && empty > 0;
    attr(this.shape, {transform:'scale('+size+')', opacity:String(limit(size*16))});
    const points = cross.map((p,i) => blend(p,this.full[i],grow));
    if (folding) {
      const outlinePoints = cross.map((p,i) => blend(p,circle[i].map(n => n*tip),rounding));
      attr(this.fold, {d:outline(outlinePoints),stroke:tint([48,57,71],[85,109,126],rounding)});
    }
    mark(this.fold,'display',folding ? null : 'none');
    // Adjacent arms share a diagonal. Only the winning arm gets the pressed fill.
    const right = points.map(([x,y]) => x+' '+(-y)), left = points.map(([x,y]) => -x+' '+(-y));
    const path = 'M0 0L'+left[7]+'C'+[left[6],left[5],left[4]].join(' ')+
      'C'+[left[3],left[2],left[1]].join(' ')+'L'+right[1]+'C'+right.slice(2,5).join(' ')+'C'+right.slice(5,8).join(' ')+'Z';
    this.shape.style.setProperty('--arm',tint([36,44,54],[32,40,50],u));
    this.shape.style.setProperty('--center',tint([36,44,54],[25,33,42],b));
    this.shape.style.setProperty('--seam',tint([48,57,71],[76,91,111],u));
    for (const arm of this.arms) attr(arm,{d:path, opacity:folding ? 0 : 1-single});
    attr(this.hub,{x:String(-half),y:String(-half),width:String(2*half),height:String(2*half),rx:folding ? half*rounding : corner,
      opacity:folding ? 1-ease(empty/.29) : 1});
    const rim = this.node.matches('[data-window],[data-scroll]') ? 0 : 1-ease(expand/.74);
    mark(this.rim,'opacity',String(rim));
    this.outlineGaps(rim);
    const r = (points[0][1]+half)/2, alpha = 1-ease(empty/.24);
    ways.forEach(([x,y],i) => {
      const turn = ring[i]?.cap.length > 1 ? x*90*u : 0;
      attr(this.words[i], {transform:'translate('+x*r+' '+y*r+') rotate('+turn+')',opacity:String(alpha*(1-ease(single*1.9)))});
    });
    const available = 2*half-16;
    if (this.automatic) {
      // Swap whole, centered words at the fade midpoint, also when reversing.
      const label = this.words[4], gap = u - .61;
      const current = this.centerLabels[gap >= 0 ? 1 : 0];
      put(label,current.text);
      mark(label,'textLength',current.width > available ? available : null);
      mark(label,'opacity',String(alpha*(1-ease(edge*1.9))*ease(Math.abs(gap)/.14)));
      return;
    }
    const f = ease((b-.23)/.52);
    put(this.suffix, f ? this.extra : '');
    mark(this.words[4],'textLength',!f && this.shortWidth > available ? available : null);
    mark(this.suffix,'opacity',String(ease((f-.25)/.75)));
    attr(this.words[4],{x:f ? this.shift*(1-f) : 0,opacity:String(alpha*(1-ease(edge*1.9)))});
  }
}
// A paused illustration. It never sends input to the live Playground.
export class PadLesson {
  constructor(find) {
    this.section = find('pad-lesson');
    this.diagram = find('example-pad');
    this.rule = find('example-rule');
    this.step = find('example-step');
    this.play = find('example-play');
    this.layer = find('example-layer');
    this.output = find('example-output');
    this.note = find('pad-explain');
    this.buttons = [...this.section.querySelectorAll('.pick button')];
    this.buttons.forEach((button, i) => button.onclick = () => this.reset(i));
    this.play.onclick = () => {
      if (this.playing) return this.pause();
      if (this.elapsed >= 4300) this.reset();
      this.playing = true;
      put(this.play, 'Pause');
      const start = (document.timeline.currentTime ?? performance.now())-this.elapsed;
      const step = now => {
        this.elapsed = now-start;
        this.draw();
        if (this.elapsed < 4300) this.frame = requestAnimationFrame(step);
        else this.pause();
      };
      this.frame = requestAnimationFrame(step);
    };
    find('example-reset').onclick = () => this.reset();
  }
  load(pad, shape) {
    this.pause();
    this.pad = pad;
    this.section.hidden = !pad?.centre || !pad.ring[1];
    if (this.section.hidden) return;
    const corner = shape.corner * 200 / shape.size[0];
    mark(this.diagram, 'transform', 'rotate('+shape.angle+')');
    this.diagram.replaceChildren(s('rect', {x:-100,y:-100,width:200,height:200,rx:corner,fill:'#1a2029'}));
    this.map = new PadMap(this.diagram, [100,100], corner);
    this.reset(1);
  }
  pause() {
    this.playing = false;
    cancelAnimationFrame(this.frame);
    put(this.play, this.elapsed >= 4300 ? 'Replay' : this.elapsed ? 'Resume' : 'Play press');
  }
  reset(index = this.index) {
    if (this.section.hidden) return;
    this.index = index;
    this.elapsed = 0;
    this.pause();
    this.buttons.forEach((button,i) => mark(button,'aria-pressed',String(i === index)));
    put(this.rule, ['Center stays in control','The center wins the overlap','The edge owns all four directions'][index]);
    put(this.note, [
      'Press near the middle and slide to the edge. Middle Click stays down for the entire press.',
      'The contact ring crosses the boundary. A press here still starts Middle Click. Moving outward cannot turn it into Forward.',
      'Start on Forward. Slide through neutral to Back. The first press keeps the center clear until you lift.',
    ][index]);
    this.draw();
  }
  draw() {
    const {inner, outer, centre, ring} = this.pad;
    const t = this.elapsed, edge = this.index === 2;
    const u = ease((t-1370)/1570), a = reduced.matches ? Math.round(u) : u;
    const overlap = (inner+outer)/2;
    const start = [.05, Math.sqrt(Math.max(0,overlap**2-.31**2)), .89][this.index];
    const x = start + ((edge ? -.89 : .89)-start)*a;
    const y = [.07, -.31, -x*.18][this.index];
    const touching = t < 3790, click = t >= 670 && t < 3280;
    const capture = touching && t >= 670 ? edge ? 'edge' : 'middle' : null;
    this.map.paint(this.pad, {x, y, touching, click, capture}, 'click', null);
    put(this.layer, capture ? edge ? 'Mouse Buttons' : 'Middle Click' : 'None');
    const binding = edge ? Math.hypot(x,y) > outer && ring[x > 0 ? 1 : 3] : centre;
    put(this.output, !click ? 'None' : binding ? binding.text : 'Neutral');
    let note = ['Inside the center circle.', 'The thumb overlaps the center and the edge.', 'Outside the center circle.'][this.index];
    if (!touching) note = 'Lifted. The next press can select either layer.';
    else if (click) note = !binding ? 'The thumb is in the neutral center. No button is down.' :
      edge ? 'Only the current direction is pressed.' : 'The whole pad sends Middle Click.';
    else if (capture) note = 'Pressure is off. The layer stays until the thumb lifts.';
    put(this.step, note);
  }
}
