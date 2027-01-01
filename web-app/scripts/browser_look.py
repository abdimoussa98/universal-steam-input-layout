"""How the page looks, checked where it can be measured: nothing covers, crosses, clips or crowds anything else.

It runs on the real page at the sizes of computers, and as phones and tablets have it, on every controller, in the layers
with the longest words. The page uses the visitor's own font, so it runs in this machine's and again in a much wider one.
"""
from browser_labels import DEFAULTS, choose

SIZES = ((1920, 1080), (1440, 800), (1280, 760), (700, 900))
# With the browser's own bars up: iPhones upright and sideways, each a usual one and a small old one, and an iPad both ways.
UPRIGHT, SIDEWAYS, TABLET = ((390, 664), (320, 460)), ((844, 340), (667, 331)), ((820, 1100), (1180, 740))
# Fonts that visitors have. The first is a little wider than a Mac's own, and Linux has its twin. The second is as wide
# as one could be: macOS and Windows have it, and bare Linux has the other.
PLAIN, WIDE = "Arial,'Liberation Sans'", "Verdana,'DejaVu Sans'"
STATES = ('Base', 'Base + mod0', 'Base + mod2', 'Base + fn', 'Base + fn start', 'Gamepad', 'Menu', 'Steering')
# Half way into Gamepad: R3 has been clicked, and Start is still held.
HALFWAY = [[0, 'switch/button_escape', True], [400, 'right_joystick/click', True], [64, 'right_joystick/click', False]]
# Where the middles of the controls are on the real controllers, measured from photographs (Steam Controller 2 and
# DualSense Edge, in pixels of the photograph) and from Valve's published drawing (Steam Deck). Each is compared after
# the best fit in place and size.
MEASURED = {
    'ibex': {'joystick': (627, 335), 'right_joystick': (873, 335), 'left_trackpad': (588, 507), 'right_trackpad': (912, 507),
              'dpad/dpad_north': (489, 243), 'dpad/dpad_south': (489, 333), 'dpad/dpad_west': (444, 288), 'dpad/dpad_east': (535, 288),
              'button_diamond/button_y': (1010, 241), 'button_diamond/button_x': (962, 286), 'button_diamond/button_b': (1060, 289),
              'button_diamond/button_a': (1012, 333)},
    'neptune': {'joystick': (163.7, 90), 'left_trackpad': (152.6, 203), 'dpad/dpad_north': (67, 47), 'dpad/dpad_south': (67, 101),
                 'dpad/dpad_west': (40, 74), 'dpad/dpad_east': (94, 74),
                'right_joystick': (859.9, 90.5), 'right_trackpad': (871.8, 203), 'button_diamond/button_y': (959.5, 44),
                 'button_diamond/button_x': (929.4, 74), 'button_diamond/button_b': (989, 74), 'button_diamond/button_a': (959.5, 104)},
    'dse': {'joystick': (630, 447), 'right_joystick': (951.5, 447), 'center_trackpad': (791, 252), 'dpad/dpad_north': (478, 257),
             'dpad/dpad_south': (478, 367), 'dpad/dpad_west': (423, 312), 'dpad/dpad_east': (533, 312), 'button_diamond/button_y': (1104, 238),
             'button_diamond/button_x': (1030, 312), 'button_diamond/button_b': (1177, 312), 'button_diamond/button_a': (1104, 386)},
}
DRAWN = [layout['controller'] for layout in DEFAULTS]      # the generic one has no photograph to measure
PAIRS = [('left', 'right'), ('switch/button_menu', 'switch/button_escape'), ('joystick', 'right_joystick')]

STATE = '''
  const [moves] = args;
  demoClock.begin();
  try {
    demoPage.find('#reset').click(); demoPage.speed(1);
    await demoPage.gesture(moves);
    await demoPage.settle(500);
    await demoPage.frames(2);
  } finally { demoClock.end(); }
  // Legends fade in when they change; what is judged is where they end.
  for (const motion of document.getAnimations()) motion.finish();
'''
LOOK = '''
  // The short label hold uses wall time, independently of the simulated clock.
  // Don't compare a pre-release word to a different label two frames later.
  const start = performance.now();
  while (document.querySelector('#stage [data-settling]')) {
    if (performance.now() - start > 2000) throw new Error('Controller labels did not settle');
    await demoPage.frames(1);
  }
  const [wide] = args, wrong = [], words = demoPage.words();
  const svg = document.querySelector('.controller'), stage = document.querySelector('#stage');
  // All of the controller is in one view, so a phone has smaller words, and a slider to enlarge it. No phone has a font
  // as wide as the wide one here: it shows that nothing runs into anything, with words that had to give way.
  const sideways = getComputedStyle(stage).position === 'fixed', phone = sideways || innerWidth < 700, tiny = phone && Math.min(innerWidth, innerHeight) < 335;
  const small = svg.getScreenCTM().a < .8, least = (tiny ? 4.4 : phone ? 5.4 : small ? 8.5 : 9.3) * (wide && small ? .8 : 1);
  // What a finger needs stays over the bottom of the page on a phone.
  const bar = document.querySelector('.reach'), low = () => {
    const over = bar.checkVisibility() && bar.getBoundingClientRect();
    return over && over.x < stage.getBoundingClientRect().right - 1 ? Math.min(innerHeight, over.y) : innerHeight;
  };
  const inStage = ([x, y, w, h]) => {
    const box = stage.getBoundingClientRect();
    return x >= box.x + 1 && x + w <= box.right - 1;
  };
  // What a thumb does on a stick or a pad stands on what a press there uses.
  const place = (owner, felt) => felt ? owner?.replace(/^map:/, 'pad:').replace(/^control:(.+)\\/click$/, 'stick:$1') : owner;
  const judge = words => {
    for (const {text, box: [, y, , h], corners, owner: mine, size, kind} of words) {
      const what = `"${text}" on ${mine ?? 'nothing'}`, outside = kind === 'name';
      if (size < least) wrong.push(`${what} is ${size} px`);
      if (y < 1 || y + h > low() - 1) continue;
      seen.add(`${mine} ${text}`);
      for (const [px, py] of corners) {
        const there = place(demoPage.owner(document.elementFromPoint(px, py)), kind.includes('felt'));
        if (outside ? there && there !== mine : there !== mine) { wrong.push(`${what} is over ${there ?? 'the shell'}`); break; }
      }
    }
    const pad = ({owner}) => /^(?:pad|map):(.+)/.exec(owner)?.[1] ?? NaN;
    const cap = ({owner, kind}) => kind.includes('tap') && /^control:(.+)\\/click$/.exec(owner)?.[1] || kind.includes('felt') && /^stick:(.+)/.exec(owner)?.[1] || NaN;
    for (let i = 0; i < words.length; i++) for (let j = 0; j < i; j++) {
      if (pad(words[i]) === pad(words[j]) || cap(words[i]) === cap(words[j])) continue; // Those are measured below, tilted as they are.
      const [a, b] = [words[i].box, words[j].box];
      const across = Math.min(a[0] + a[2], b[0] + b[2]) - Math.max(a[0], b[0]), down = Math.min(a[1] + a[3], b[1] + b[3]) - Math.max(a[1], b[1]);
      if (across > 1 && down > 3) wrong.push(`"${words[i].text}" touches "${words[j].text}"`);
    }
  };
  // The drawing can be further down the page, and is then all in view at once.
  const seen = new Set();
  svg.scrollIntoView({block: 'nearest', behavior: 'instant'});
  await demoPage.frames(2);
  const {offsetWidth, offsetHeight} = document.querySelector('.body');   // however it is tilted
  if (offsetWidth > stage.clientWidth || offsetHeight > stage.clientHeight) wrong.push('the controller is larger than its place');
  judge(demoPage.words().filter(word => inStage(word.box)));
  for (const word of words) if (!seen.has(`${word.owner} ${word.text}`)) wrong.push(`"${word.text}" is out of view`);

  /** The key that a word on a pad or a cap stands on. */
  const keyOf = node => node.closest('.chip')?.querySelector('path') ?? node.closest('.control')?.querySelector(':scope > .face')
    ?? (node.matches('.felt') ? node.closest('.stick')?.querySelector('.click > .face') : null);
  const shown = node => node.checkVisibility({opacityProperty: true, visibilityProperty: true});
  const light = colour => {
    const parts = colour.match(/[\\d.]+/g).slice(0, 3), [r, g, b] = parts.map(v => (v /= colour.startsWith('color(') ? 1 : 255) <= .03928 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4);
    return .2126 * r + .7152 * g + .0722 * b;
  };
  const under = node => {
    const face = node.closest('.tag')?.firstElementChild ?? keyOf(node) ?? node.closest('.surface')?.querySelector('.ground') ?? demoPage.face(node);
    const fill = getComputedStyle(face).fill, gradient = /url\\("?#([\\w-]+)/.exec(fill);
    return gradient ? getComputedStyle(document.getElementById(gradient[1]).firstElementChild).stopColor : fill;
  };
  for (const node of svg.querySelectorAll('text')) {
    // Words that rise from a control fade as they go.
    if (!node.textContent || !shown(node) || node.closest('.flights')) continue;
    const [a, b] = [light(getComputedStyle(node).fill), light(under(node))].sort((x, y) => y - x), ratio = (a + .05) / (b + .05);
    if (ratio < 4.5) wrong.push(`"${node.textContent}" has contrast ${ratio.toFixed(1)}`);
  }
  if (document.documentElement.scrollWidth > innerWidth) wrong.push(`the page is ${document.documentElement.scrollWidth} px wide`);
  for (const node of document.querySelectorAll('button, h2, #stack b, th, #chips b')) {
    if (node.checkVisibility() && node.scrollWidth > node.clientWidth + 1 && !(wide && tiny)) wrong.push(`"${node.textContent}" is cut off`);
  }
  // Layer names and group headings must fit without overlapping.
  const pair = [...document.querySelectorAll('.center-choices b')].filter(el => el.checkVisibility());
  if (pair.length === 2 && pair[1].getBoundingClientRect().left - pair[0].getBoundingClientRect().right < 4)
    wrong.push('Center Click needs space between the two bindings');
  const layers = document.querySelector('#chips'), inBar = [...layers.querySelectorAll('b, span, em')].filter(node => node.checkVisibility()).map(node => {
    const words = document.createRange(); words.selectNodeContents(node);
    return [node.textContent, (node.matches('span') ? node : words).getBoundingClientRect()];
  });
  if (!(wide && tiny)) for (const [i, [name, a]] of inBar.entries()) {
    if (a.right > layers.getBoundingClientRect().right) wrong.push(`"${name}" sticks out of the bar`);
    for (const [other, b] of inBar.slice(0, i)) if (Math.min(a.right, b.right) - Math.max(a.x, b.x) > 1 && Math.min(a.bottom, b.bottom) - Math.max(a.y, b.y) > 1) wrong.push(`"${name}" stands on "${other}"`);
  }
  if (matchMedia('(pointer: coarse)').matches) for (const node of document.querySelectorAll('button, select, input')) {
    const {width, height} = node.getBoundingClientRect();
    if (node.checkVisibility() && Math.min(width, height) < 36) wrong.push(`"${node.id || node.textContent}" is ${Math.round(width)} by ${Math.round(height)}, too small for a finger`);
  }
  if (innerWidth >= 1400) {
    const side = document.querySelector('.side.right');
    if (side.scrollHeight > side.clientHeight + 1) wrong.push(`the right side needs ${side.scrollHeight} px and has ${side.clientHeight}`);
    // A long exit list may extend below the fold. The drawing and the
    // controller controls must still fit, and the last exit must be reachable.
    const panel = document.querySelector('#live-exits');
    const bottom = panel.hidden ? 0 : panel.getBoundingClientRect().bottom + scrollY;
    const height = document.documentElement.scrollHeight;
    if (height > Math.max(innerHeight,bottom+8)+1 || bottom > height+1 ||
        document.querySelector('.under').getBoundingClientRect().bottom > innerHeight+1)
      wrong.push('controller controls or exits out of reach');
  }
  // Words keep off the edge of their key, and in a stick's ring off both its edges.
  const outlines = new Map(), outline = path => {
    const d = path.getAttribute('d') ?? path.getAttribute('r');
    if (!outlines.has(d)) outlines.set(d, Array.from({length: Math.ceil(path.getTotalLength() / 2)}, (_, i) => path.getPointAtLength(i * 2)));
    return outlines.get(d);
  };
  // A control's own name stands in a tag, clear of every edge that is drawn, of every word and of the other tags.
  const screen = svg.getScreenCTM().inverse(), placed = node => {
    const {a, b, c, d, e, f} = screen.multiply(node.getScreenCTM());
    return ({x, y}) => [a * x + c * y + e, b * x + d * y + f];
  };
  const tags = [...svg.querySelectorAll('.tag')].filter(shown).map(node => {
    const box = node.firstElementChild.getBBox(), put = placed(node), [x, y] = put(box);
    return {node, what: demoPage.owner(node), x, y, right: x + box.width, bottom: y + box.height, round: Number(node.firstElementChild.getAttribute('rx'))};
  });
  const edges = [...svg.querySelectorAll('.rim, .well, .surface > .face, .shell')].map(path => ({path, points: outline(path).map(placed(path))}));
  const away = ({x, y, right, bottom, round}, [px, py]) => Math.hypot(Math.max(x + round - px, 0, px - right + round), Math.max(y + round - py, 0, py - bottom + round)) - round;
  for (const tag of tags) {
    for (const {path, points} of edges) {
      const gap = Math.min(...points.map(point => away(tag, point)));
      if (gap < (wide ? 1 : 2.4)) wrong.push(`the name of ${tag.what} is ${gap.toFixed(1)} from the edge of ${demoPage.owner(path) ?? 'the body'}`);
    }
    const others = tags.filter(({node}) => node !== tag.node).map(({node}) => node);
    for (const other of [...svg.querySelectorAll('.legend'), ...others]) {
      if (!other.textContent && !other.matches('.tag') || other.closest('.flights') || !shown(other)) continue;
      const box = other.getBBox(), put = placed(other), trim = other.matches('.tag') ? 0 : box.height * .22;
      const corners = [[0, trim], [box.width, trim], [0, box.height - trim], [box.width, box.height - trim]].map(([dx, dy]) => put({x: box.x + dx, y: box.y + dy}));
      const [xs, ys] = [0, 1].map(i => corners.map(corner => corner[i])), least = wide ? .5 : 1.5;
      if (Math.min(...xs) < tag.right + least && Math.max(...xs) > tag.x - least && Math.min(...ys) < tag.bottom + least && Math.max(...ys) > tag.y - least)
        wrong.push(`the name of ${tag.what} touches "${other.textContent || 'a sign'}"`);
    }
  }
  for (const node of svg.querySelectorAll('.tap, .hold, .way, .felt')) {
    if (!node.textContent || /^[.,;'`]$/.test(node.textContent) || !shown(node)) continue;
    const box = node.getBBox(), size = parseFloat(node.getAttribute('font-size')), middle = box.y + box.height / 2;
    const [left, right, top, bottom] = [box.x, box.x + box.width, middle - size * .36, middle + size * .36];
    const from = (x, y) => Math.hypot(Math.max(left - x, 0, x - right), Math.max(top - y, 0, y - bottom));
    const key = keyOf(node), stick = !key && node.closest('.stick');
    let gap = Infinity;
    if (key) gap = Math.min(...outline(key).map(({x, y}) => from(x, y)));
    else if (stick) {
      const [ring, cap] = ['.well', '.click > .face'].map(part => stick.querySelector(part).getBBox().width / 2);
      gap = Math.min(ring - Math.hypot(Math.max(-left, right), Math.max(-top, bottom)), from(0, 0) - cap);
      // A word that goes round with the ring is measured letter by letter, at its foot and at its top.
      if (node.matches('.bow')) {
        const feet = Array.from({length: node.getNumberOfChars()}, (_, i) => [node.getStartPositionOfChar(i), node.getEndPositionOfChar(i)]).flat().map(({x, y}) => Math.hypot(x, y));
        gap = Math.min(ring - Math.max(...feet) - size * .74, Math.min(...feet) - cap);
      }
    }
    if (gap < size * (wide ? .15 : small ? .18 : .25)) wrong.push(`"${node.textContent}" is ${gap.toFixed(1)} from the edge of its key, and ${size} high`);
  }
  // On a pad and on a stick's cap: words, each clear of the others and inside its edge. What touching a pad does stands on its edge.
  for (const pad of svg.querySelectorAll('[data-pad],.cap')) {
    const edge = pad.querySelector('.face').getBBox();
    const things = [...pad.querySelectorAll('.way, .tap, .felt, .pad-label')].filter(node => node.getBoundingClientRect().width && node.checkVisibility({opacityProperty: true}));
    const boxes = things.map(node => {
      const {x, y, width, height} = node.getBBox(), trim = node.matches('text') ? height * .22 : 0, turn = pad.getScreenCTM().inverse().multiply(node.getScreenCTM());
      const [one, other] = [[x, y + trim], [x + width, y + height - trim]].map(at => new DOMPoint(...at).matrixTransform(turn));
      return {what: node.textContent || node.parentNode.textContent, rim: node.matches('.surface .felt'), x: Math.min(one.x, other.x), y: Math.min(one.y, other.y), right: Math.max(one.x, other.x), bottom: Math.max(one.y, other.y)};
    });
    boxes.forEach((a, i) => {
      if (a.rim) {
        const [x, y] = [(a.x + a.right) / 2, (a.y + a.bottom) / 2], [w, h] = [edge.width / 2, edge.height / 2];
        if (Math.max(Math.abs(x) / w, Math.abs(y) / h) < .93) wrong.push(`${a.what} is not on the edge of its pad`);
      } else if (a.x < edge.x + 3 || a.y < edge.y + 3 || a.right > edge.x + edge.width - 3 || a.bottom > edge.y + edge.height - 3) wrong.push(`${a.what} leaves its pad`);
      for (const b of boxes.slice(0, i)) if (Math.min(a.right, b.right) - Math.max(a.x, b.x) > .5 && Math.min(a.bottom, b.bottom) - Math.max(a.y, b.y) > .5) wrong.push(`on a pad, ${a.what} touches ${b.what}`);
    });
  }
  scrollTo(0, 0);
  await demoPage.frames(1);
  // Whatever the screen, the controller is what you see first.
  if (!(wide && innerWidth < 350) && svg.getBoundingClientRect().y > innerHeight * (innerHeight < 500 ? .9 : phone ? .61 : .55)) wrong.push(`the controller starts ${Math.round(svg.getBoundingClientRect().y)} px down`);
  const cards = [...document.querySelectorAll('.card, #stage, .moment, .rail, header, nav')].filter(node => node.checkVisibility());
  cards.forEach((node, i) => cards.slice(0, i).forEach(other => {
    if (node.contains(other) || other.contains(node)) return;
    const [a, b] = [node.getBoundingClientRect(), other.getBoundingClientRect()];
    if (Math.min(a.right, b.right) - Math.max(a.x, b.x) > 1 && Math.min(a.bottom, b.bottom) - Math.max(a.y, b.y) > 1) {
      const name = one => one.id || one.getAttribute('aria-labelledby') || one.className;
      wrong.push(`${name(node)} covers ${name(other)}`);
    }
  }));
  return wrong;
'''
PLACES = '''
  const svg = document.querySelector('.controller'), out = {};
  for (const node of svg.querySelectorAll('[data-control],[data-stick],[data-pad]')) {
    const {control, stick, pad} = node.dataset, shape = node.querySelector(':scope > .face, :scope > .well'), box = shape.getBBox();
    const matrix = svg.getScreenCTM().inverse().multiply(shape.getScreenCTM());
    // The arms of a D-pad can run in to its middle. Where each is pressed is where its word stands.
    const word = node.matches('.arm') && node.querySelector('.tap'), at = name => Number(word.getAttribute(name));
    const point = (word ? new DOMPoint(at('x'), at('y')) : new DOMPoint(box.x + box.width / 2, box.y + box.height / 2)).matrixTransform(matrix);
    out[control ?? stick ?? pad] = [point.x, point.y, box.width, box.height];
  }
  return out;
'''


def fit(real, drawn):
    """How far each control is from where it should be, after the best move and one scale."""
    names = sorted(real)
    middle = [[sum(p[n][i] for n in names) / len(names) for i in (0, 1)] for p in (real, drawn)]
    a = [(real[n][0] - middle[0][0], real[n][1] - middle[0][1]) for n in names]
    b = [(drawn[n][0] - middle[1][0], drawn[n][1] - middle[1][1]) for n in names]
    scale = sum(p[0] * q[0] + p[1] * q[1] for p, q in zip(a, b)) / sum(p[0] ** 2 + p[1] ** 2 for p in a)
    spread = scale * (max(p[0] for p in a) - min(p[0] for p in a))
    return {n: ((p[0] * scale - q[0]) ** 2 + (p[1] * scale - q[1]) ** 2) ** 0.5 / spread for n, p, q in zip(names, a, b)}


def halves(controller, real):
    """What was measured, in one piece, or as the Deck is drawn: its two sides, taken off the screen."""
    if controller != 'neptune':
        return [real]
    left = {n: at for n, at in real.items() if at[0] < 500}
    return [left, {n: at for n, at in real.items() if n not in left}]


def outputs(browser):
    """The keys of the keyboard and the mouse are as bright as their colour, and their letters have no outline, which blurs them."""
    wrong = browser.js("""return [...document.querySelectorAll('.keyboard .key, .mouse .key')].filter(key => {
        const text = getComputedStyle(key.querySelector('text'));
        return getComputedStyle(key).opacity !== '1' || text.opacity !== '1' || text.stroke !== 'none';
      }).map(key => key.dataset.key)""")
    assert not wrong, ('dim or blurred', len(wrong), wrong[:5])
    print('PASS: the keyboard and the mouse are bright and sharp', flush=True)


def anatomy(browser):
    """The controls stand where they do on the real thing, and the halves mirror each other."""
    for controller, real in MEASURED.items():
        choose(browser, controller, 'default')
        drawn = browser.run(PLACES)
        off = {n: round(v, 3) for part in halves(controller, real) for n, v in fit(part, drawn).items() if v > 0.04}
        assert not off, f'{controller}: off by this share of its width: {off}'
        middle = (drawn['joystick'][0] + drawn['right_joystick'][0]) / 2
        for left in drawn:
            right = next((left.replace(a, b, 1) for a, b in PAIRS if left.startswith(a) or left == a or (a in left and 'button_back' in left)), None)
            right = {'joystick/click': 'right_joystick/click', 'switch/left_bumper': 'switch/right_bumper'}.get(left, right)
            if right not in drawn or right == left:
                continue
            (x, y, w, h), (rx, ry, rw, rh) = drawn[left], drawn[right]
            assert abs(x + rx - 2 * middle) < 1 and abs(y - ry) < 1 and abs(w - rw) < 1 and abs(h - rh) < 1, (controller, left, right, drawn[left], drawn[right])
        for source in ('joystick', 'right_joystick'):
            (x, y, w, _), (kx, ky, kw, kh) = drawn[source], drawn[f'{source}/click']
            assert abs(kx - x) < 1 and abs(ky - y) < 1 and abs(kw - kh) < 1 and kw < w * 0.68, f'{controller}: {source} has its click off its cap'
    print('PASS: controls stand where they do on the three real controllers, mirrored, with L3 and R3 on their sticks', flush=True)


def shapes(browser):
    """The Edge's face keys have their four shapes, each in the middle of its tag, and all as large to the eye."""
    choose(browser, 'dse', 'default')
    seen = browser.js("""return Object.fromEntries(['a', 'b', 'x', 'y'].map(key => {
      const tag = demoPage.find(`control:button_diamond/button_${key}`).querySelector('.tag'), [frame, shape] = ['rect', '.glyph'].map(part => tag.querySelector(part).getBBox());
      const {width: w, height: h} = shape, line = tag.querySelector('.glyph');
      return [key, {size: Math.sqrt(w * h) / frame.height, square: w / h, off: Math.hypot(shape.x + w / 2 - frame.x - frame.width / 2, shape.y + h / 2 - frame.y - frame.height / 2) / frame.height,
        length: line.getTotalLength() / Math.sqrt(w * h), title: line.closest('[data-control]').getAttribute('aria-label').split(':')[0], weight: getComputedStyle(line).strokeWidth}]; }))""")
    assert {key: shape['title'] for key, shape in seen.items()} == {'a': 'Cross', 'b': 'Circle', 'x': 'Square', 'y': 'Triangle'}, seen
    for shape in seen.values():
        assert .46 < shape['size'] < .58 and .9 < shape['square'] < 1.2 and shape['off'] < .04, seen
    assert len({shape['weight'] for shape in seen.values()}) == 1 and len({round(shape['length'], 1) for shape in seen.values()}) == 4, ('four shapes, drawn with one pen', seen)
    said = lambda: browser.js("""return [...['menu', 'escape'].map(key => demoPage.find(`control:switch/button_${key}`)).map(node => [node.getAttribute('aria-label').split(':')[0], node.querySelector('.tag .glyph').getAttribute('d')]),
      [document.body.innerText, ...Array.from(document.querySelectorAll('#chips button'), node => node.title)].join(' ').match(/\\b(Select|Start|Create|Options)\\b/g)]""")
    [[left, burst], [right, _], words] = said()
    assert (left, right) == ('Create', 'Options') and set(words) == {'Create', 'Options'}, ('the Edge has its own menu buttons', left, right, words)
    choose(browser, 'ibex', 'default')
    [[left, windows], [right, _], words] = said()
    assert (left, right) == ('Select', 'Start') and set(words) == {'Select', 'Start'} and windows != burst, (left, right, words)
    print("PASS: the Edge's four shapes are as large and as heavy as each other, each in the middle of its tag, and its menu buttons are its own", flush=True)


def shoulders(browser):
    """Each trigger and bumper stands clear of the other and of the shell, and the line that times it goes all the way round."""
    for controller in DRAWN:
        choose(browser, controller, 'default')
        gaps = browser.js("""const {find} = demoPage, shell = document.querySelector('.shell'), out = {};
          for (const side of ['left', 'right']) {
            const [trigger, bumper] = [`${side}_trigger/edge`, `switch/${side}_bumper`].map(id => find(`control:${id}`).querySelector('.face'));
            const points = path => Array.from({length: 240}, (_, i) => path.getPointAtLength(path.getTotalLength() * i / 240));
            const gap = (a, b) => {
              const first = points(a), second = points(b);
              return first.some(p => b.isPointInFill(p)) ? 0 : Math.min(...first.flatMap(p => second.map(q => Math.hypot(p.x - q.x, p.y - q.y))));
            };
            out[side] = [gap(trigger, bumper), gap(bumper, shell)];
            for (const face of [trigger, bumper]) if (face.parentNode.querySelector('.timer').getAttribute('d') !== face.getAttribute('d')) out.timer = face.parentNode.dataset.control;
          }
          return out;""")
        assert 'timer' not in gaps and all(5 < gap < 11 for side in gaps.values() for gap in side), (controller, gaps)
    choose(browser, 'ibex', 'default')
    print('PASS: triggers and bumpers stand clear of each other and of the shell, by as much on every controller', flush=True)


def wear(browser, font):
    """Give the page a font before it starts, as another machine would. The page's own policy stays on."""
    browser.cdp('Page.enable', {})
    browser.cdp('Page.addScriptToEvaluateOnNewDocument', {'source': """{ const sheet = new CSSStyleSheet();
      sheet.replaceSync(`body { font-family:%s !important }`); document.adoptedStyleSheets = [sheet]; }""" % font})
    browser.reload()


def look(browser, sizes=SIZES, touch=False):
    """In every layer, what the drawing says to click and what it says to touch."""
    default = {l['controller']: {s['state']: s['gesture'] for s in l['states']} for l in DEFAULTS}
    wrong, count = [], 0
    # They float over the drawing for a moment on a phone, and would be what is found under a point.
    browser.cdp('Emulation.setScrollbarsHidden', {'hidden': True})
    # How wide the page's font is, next to another. On Linux it is often one of these two.
    measure = """const pen = document.createElement('canvas').getContext('2d');
      const [own, wide] = [getComputedStyle(document.body).fontFamily, arguments[0]].map(font => { pen.font = `600 100px ${font}`; return pen.measureText('Middle Gamepad').width; });
      return own / wide"""
    like = lambda font: abs(browser.js(measure, font) - 1) < .03
    fonts = [('this font', None), *([] if like(PLAIN) else [('Arial', PLAIN)]), ('a wide font', WIDE)]
    for font, family in fonts:
        if family:
            wear(browser, family)
        wide = like(WIDE)
        assert not family or like(family), f'{font} is on'
        for width, height in sizes:
            browser.size(width, height, touch)
            for controller, states in default.items():
                choose(browser, controller, 'default')
                places = set()
                for state, moves in [(state, states[state]) for state in STATES] + [('Half way', HALFWAY)]:
                    browser.run(STATE, moves)
                    for pointer in ('click', 'touch'):
                        browser.run('await demoPage.mode(args[0]); for (const motion of document.getAnimations()) motion.finish()', pointer)
                        wrong += [f'{font} {width}×{height} {controller} {state}, to {pointer}: {line}' for line in browser.run(LOOK, wide)]
                    browser.run("await demoPage.mode('click')")
                    places.add(browser.js('scrollTo(0, 0); return document.querySelector("#stage").getBoundingClientRect().y'))
                    count += 1
                if (width >= 1400 or touch) and len(places) > 1:
                    wrong.append(f'{font} {width}×{height} {controller}: the drawing moves between {sorted(places)} px down')
    assert not wrong, f'{len(wrong)} faults:\n  ' + '\n  '.join(dict.fromkeys(wrong))
    print(f'PASS: nothing overlaps, clips, shrinks or fades out in {count} views at {len(sizes)} {"touch screen" if touch else "window"} sizes, to click and to touch, in {", ".join(font for font, _ in fonts)}', flush=True)


WHOLE = """
  const {find, frames} = demoPage, stage = find('#stage');
  scrollTo(0, 0);
  await frames(3);
  const opens = Math.round(find('.controller').getBoundingClientRect().bottom - innerHeight);
  find('.controller').scrollIntoView({block: 'nearest', behavior: 'instant'});
  await frames(2);
  const svg = find('.controller'), {x, y, right, bottom, width} = svg.getBoundingClientRect(), wrong = [];
  if (x < -1 || right > innerWidth + 1 || y < -1 || bottom > innerHeight + 1) wrong.push(`it goes from ${[x, y]} to ${[right, bottom]}`);
  if (stage.scrollWidth > stage.clientWidth || stage.scrollHeight > stage.clientHeight) wrong.push('it has to be scrolled');
  for (const node of svg.querySelectorAll('.control > .face, .stick > .well, .surface > .face')) {
    const box = node.getBoundingClientRect();
    if (box.x < 0 || box.right > innerWidth || box.y < -1 || box.bottom > innerHeight + 1) wrong.push(`${demoPage.owner(node)} is off the screen`);
  }
  if (document.documentElement.scrollWidth > innerWidth) wrong.push('the page is too wide');
  return {wrong, opens, wide: Math.round(width), size: parseFloat(find('.tap').getAttribute('font-size'))};
"""


def fits(browser):
    """All of the controller is in view in a window of any size, also after the window changes, and its words grow as it shrinks."""
    windows = [(1920, 1080), (1440, 900), (1440, 620), (1280, 720), (1181, 600), (1100, 900), (1024, 600), (760, 900), (620, 760), (480, 900), (390, 664), (320, 460)]
    count = 0
    for touch, sizes in ((False, windows + windows[::-1]), (True, (*UPRIGHT, *SIDEWAYS, *TABLET, *UPRIGHT))):
        for controller in DRAWN:
            choose(browser, controller, 'default')
            known = {}
            for size in sizes:
                browser.size(*size, touch)
                seen = browser.run(WHOLE)
                assert not seen['wrong'], (controller, size, seen['wrong'])
                # On a phone the choices over it take the first part of the page. Everywhere else it is there as the page opens.
                assert min(size) < 620 and size[0] <= 760 or size in SIDEWAYS or seen['opens'] <= 0, (controller, size, f"{seen['opens']} px of it are below the window")
                # It has no memory of the window before.
                assert known.setdefault(size, seen) == seen, (controller, size, known[size], seen)
                count += 1
            if not touch:
                assert known[390, 664]['wide'] > 370 and known[1920, 1080]['size'] < known[390, 664]['size'], (controller, known)
    browser.size(1440, 900)
    print(f'PASS: all of each controller is in view at once, in {count} windows from {windows[0]} to {windows[-1]}, one after the other', flush=True)


def steady(browser):
    """At any width of the window, the drawing stays where it is from one layer to the next."""
    states = next(l['states'] for l in DEFAULTS if l['controller'] == 'ibex')
    gestures, places = {s['state']: s['gesture'] for s in states}, {}
    choose(browser, 'ibex', 'default')
    for state in ('Base', 'Base + mod2', 'Base + fn', 'Gamepad', 'Steering', 'Menu'):
        browser.run(STATE, gestures[state])
        for width in range(320, 1500, 20):
            browser.size(width, 800)
            position = browser.js('''scrollTo(0, 0);
              const {y,height} = document.querySelector('#stage').getBoundingClientRect();
              return [Math.round(y), Math.round(height)]''')
            places.setdefault(width, set()).add(tuple(position))
    moves = {width: sorted(tops) for width, tops in places.items() if len(tops) > 1}
    assert not moves, f'the drawing moves with the layer in windows this wide: {moves}'
    print(f'PASS: the drawing stays where it is in every layer, at {len(places)} widths', flush=True)
