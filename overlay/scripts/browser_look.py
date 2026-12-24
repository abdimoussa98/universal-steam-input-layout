"""How the page looks, checked where it can be measured: nothing covers, crosses, clips or crowds anything else.

It runs on the real page at the sizes of computers, and as phones and tablets have it, on every controller, in the layers
with the longest words. The page uses the visitor's own font, so it runs in this machine's and again in a much wider one.
"""
from browser_labels import TRUTH, choose

SIZES = ((1920, 1080), (1440, 800), (1280, 760), (700, 900))
# With the browser's own bars up: iPhones upright and sideways, each a usual one and a small old one, and an iPad both ways.
UPRIGHT, SIDEWAYS, TABLET = ((390, 664), (320, 460)), ((844, 340), (667, 331)), ((820, 1100), (1180, 740))
# Fonts that visitors have. The first is a little wider than a Mac's own, and Linux has its twin. The second is as wide
# as one could be: macOS and Windows have it, and bare Linux has the other.
PLAIN, WIDE = "Arial,'Liberation Sans'", "Verdana,'DejaVu Sans'"
STATES = ('Base', 'Base + mod0', 'Base + mod2', 'Base + fn', 'Base + fn start', 'Gamepad', 'Menu Keys', 'Steering')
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
  const [wide] = args, wrong = [], words = demoPage.words();
  const svg = document.querySelector('.controller'), stage = document.querySelector('#stage');
  // Held sideways, a phone has the whole controller in one view, so its words are smaller there. No phone has a font as
  // wide as the wide one here: it shows that nothing runs into anything, with words that had to give way.
  const sideways = getComputedStyle(stage).getPropertyValue('--form') === 'sideways';
  const least = (sideways ? innerWidth < 700 ? [7, 7.4] : [8.4, 8] : [9.4, 10]).map(size => wide && sideways ? size * .8 : size);
  // What a finger needs stays over the bottom of the page on a phone.
  const bar = document.querySelector('.reach'), low = () => {
    const over = bar.checkVisibility() && bar.getBoundingClientRect();
    return over && over.x < stage.getBoundingClientRect().right - 1 ? Math.min(innerHeight, over.y) : innerHeight;
  };
  const inStage = ([x, y, w, h]) => {
    const box = stage.getBoundingClientRect();
    return x >= box.x + 1 && x + w <= box.right - 1;
  };
  const judge = words => {
    for (const {text, box: [, y, , h], corners, owner: mine, size, kind} of words) {
      const what = `"${text}" on ${mine ?? 'nothing'}`, outside = kind === 'name';
      if (size < least[kind.includes('name') ? 0 : 1]) wrong.push(`${what} is ${size} px`);
      if (y < 1 || y + h > low() - 1) continue;
      seen.add(`${mine} ${text}`);
      for (const [px, py] of corners) {
        const there = demoPage.owner(document.elementFromPoint(px, py));
        if (outside ? there && there !== mine : there !== mine) { wrong.push(`${what} is over ${there ?? 'the shell'}`); break; }
      }
    }
    const pad = ({owner}) => /^(?:pad|map):(.+)/.exec(owner)?.[1] ?? NaN;
    for (let i = 0; i < words.length; i++) for (let j = 0; j < i; j++) {
      if (pad(words[i]) === pad(words[j])) continue; // Those are measured below, tilted as they are.
      const [a, b] = [words[i].box, words[j].box];
      const across = Math.min(a[0] + a[2], b[0] + b[2]) - Math.max(a[0], b[0]), down = Math.min(a[1] + a[3], b[1] + b[3]) - Math.max(a[1], b[1]);
      if (across > 1 && down > 3) wrong.push(`"${words[i].text}" touches "${words[j].text}"`);
    }
  };
  // The drawing can be wider than a phone, and taller: look at it from every end.
  const sides = stage.scrollWidth > stage.clientWidth + 1 ? [0, (stage.scrollWidth - stage.clientWidth) / 2, stage.scrollWidth] : [0], seen = new Set();
  for (const block of svg.getBoundingClientRect().height > low() ? ['start', 'end'] : ['nearest']) for (const side of sides) {
    svg.scrollIntoView({block, behavior: 'instant'});
    stage.scrollLeft = side;
    await demoPage.frames(2);
    judge(demoPage.words().filter(word => inStage(word.box)));
  }
  for (const word of words) if (!seen.has(`${word.owner} ${word.text}`)) wrong.push(`"${word.text}" can't be scrolled to`);
  stage.scrollLeft = 0;

  const light = colour => {
    const [r, g, b] = colour.match(/[\\d.]+/g).slice(0, 3).map(v => (v /= 255) <= .03928 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4);
    return .2126 * r + .7152 * g + .0722 * b;
  };
  const under = node => {
    const inside = !node.classList.contains('name') || node.classList.contains('inside') || node.closest('.cap');
    const face = node.closest('.chip')?.querySelector('path') ?? (inside ? demoPage.face(node) : null);
    const fill = getComputedStyle(face ?? document.querySelector('.shell')).fill, gradient = /url\\("?#([\\w-]+)/.exec(fill);
    return gradient ? getComputedStyle(document.getElementById(gradient[1]).firstElementChild).stopColor : fill;
  };
  for (const node of svg.querySelectorAll('text')) {
    // Words that rise from a control fade as they go.
    if (!node.textContent || !node.checkVisibility() || node.closest('.flights')) continue;
    const [a, b] = [light(getComputedStyle(node).fill), light(under(node))].sort((x, y) => y - x), ratio = (a + .05) / (b + .05);
    if (ratio < 4.5) wrong.push(`"${node.textContent}" has contrast ${ratio.toFixed(1)}`);
  }
  if (document.documentElement.scrollWidth > innerWidth) wrong.push(`the page is ${document.documentElement.scrollWidth} px wide`);
  for (const node of document.querySelectorAll('button, h2, #stack b, th')) {
    if (node.checkVisibility() && node.scrollWidth > node.clientWidth + 1) wrong.push(`"${node.textContent}" is cut off`);
  }
  if (matchMedia('(pointer: coarse)').matches) for (const node of document.querySelectorAll('button, select, input')) {
    const {width, height} = node.getBoundingClientRect();
    if (node.checkVisibility() && Math.min(width, height) < 36) wrong.push(`"${node.id || node.textContent}" is ${Math.round(width)} by ${Math.round(height)}, too small for a finger`);
  }
  if (innerWidth >= 1400) {
    const side = document.querySelector('.side.right');
    if (side.scrollHeight > side.clientHeight + 1) wrong.push(`the right side needs ${side.scrollHeight} px and has ${side.clientHeight}`);
    if (document.documentElement.scrollHeight > innerHeight + 1) wrong.push('the page scrolls');
  }
  for (const sign of svg.querySelectorAll('.glyph')) {
    const word = sign.parentNode.querySelector('.tap'), [a, b] = [sign.getBoundingClientRect(), word.getBoundingClientRect()];
    if (word.textContent && a.x < b.right && b.x < a.right && a.y < b.bottom && b.y < a.bottom) wrong.push(`"${word.textContent}" touches its sign`);
  }
  // Words keep off the edge of their key, and in a stick's ring off both its edges.
  const outlines = new Map(), outline = path => {
    const d = path.getAttribute('d');
    if (!outlines.has(d)) outlines.set(d, Array.from({length: Math.ceil(path.getTotalLength() / 2)}, (_, i) => path.getPointAtLength(i * 2)));
    return outlines.get(d);
  };
  if (!sideways) for (const node of svg.querySelectorAll('.tap, .hold, .way')) {
    if (!node.textContent || /^[.,;'`]$/.test(node.textContent) || !node.checkVisibility()) continue;
    const box = node.getBBox(), size = parseFloat(node.getAttribute('font-size')), middle = box.y + box.height / 2;
    const [left, right, top, bottom] = [box.x, box.x + box.width, middle - size * .36, middle + size * .36];
    const from = (x, y) => Math.hypot(Math.max(left - x, 0, x - right), Math.max(top - y, 0, y - bottom));
    const key = node.closest('.chip')?.querySelector('path') ?? node.closest('.control')?.querySelector(':scope > .face'), stick = !key && node.closest('.stick');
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
    if (gap < size * (wide ? .18 : .25)) wrong.push(`"${node.textContent}" is ${gap.toFixed(1)} from the edge of its key, and ${size} high`);
  }
  // On a pad: words, keys and arrows, each clear of the others and inside its edge.
  for (const pad of svg.querySelectorAll('[data-pad]')) {
    const edge = pad.querySelector('.face').getBBox(), things = [...pad.querySelectorAll(':scope > :is(.way, .name, .chevron), .chip > path')].filter(node => node.getBoundingClientRect().width);
    const boxes = things.map(node => {
      const {x, y, width, height} = node.getBBox(), trim = node.matches('text') ? height * .22 : 0, turn = new DOMMatrix(getComputedStyle(node).transform);
      const [one, other] = [[x, y + trim], [x + width, y + height - trim]].map(at => new DOMPoint(...at).matrixTransform(turn));
      return {what: node.textContent || node.parentNode.textContent || 'an arrow', x: Math.min(one.x, other.x), y: Math.min(one.y, other.y), right: Math.max(one.x, other.x), bottom: Math.max(one.y, other.y)};
    });
    boxes.forEach((a, i) => {
      if (a.x < edge.x + 3 || a.y < edge.y + 3 || a.right > edge.x + edge.width - 3 || a.bottom > edge.y + edge.height - 3) wrong.push(`${a.what} leaves its pad`);
      for (const b of boxes.slice(0, i)) if (Math.min(a.right, b.right) - Math.max(a.x, b.x) > .5 && Math.min(a.bottom, b.bottom) - Math.max(a.y, b.y) > .5) wrong.push(`on a pad, ${a.what} touches ${b.what}`);
    });
  }
  scrollTo(0, 0);
  await demoPage.frames(1);
  // Whatever the screen, the controller is what you see first.
  if (!(wide && innerWidth < 350) && svg.getBoundingClientRect().y > innerHeight * (innerHeight < 500 ? .8 : .55)) wrong.push(`the controller starts ${Math.round(svg.getBoundingClientRect().y)} px down`);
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
            assert abs(kx - x) < 1 and abs(ky - y) < 1 and abs(kw - kh) < 1 and kw < w * 0.62, f'{controller}: {source} has its click off its cap'
    print('PASS: controls stand where they do on the three real controllers, mirrored, with L3 and R3 on their sticks', flush=True)


def wear(browser, font):
    """Give the page a font before it starts, as another machine would. The page's own policy stays on."""
    browser.cdp('Page.enable', {})
    browser.cdp('Page.addScriptToEvaluateOnNewDocument', {'source': """{ const sheet = new CSSStyleSheet();
      sheet.replaceSync(`body { font-family:%s !important }`); document.adoptedStyleSheets = [sheet]; }""" % font})
    browser.reload()


def look(browser, sizes=SIZES, touch=False):
    default = {l['controller']: {s['state']: s['gesture'] for s in l['states']} for l in TRUTH if l['variant'] == 'default'}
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
                    wrong += [f'{font} {width}×{height} {controller} {state}: {line}' for line in browser.run(LOOK, wide)]
                    places.add(browser.js('scrollTo(0, 0); return document.querySelector("#stage").getBoundingClientRect().y'))
                    count += 1
                if (width >= 1400 or touch) and len(places) > 1:
                    wrong.append(f'{font} {width}×{height} {controller}: the drawing moves between {sorted(places)} px down')
    assert not wrong, f'{len(wrong)} faults:\n  ' + '\n  '.join(dict.fromkeys(wrong))
    print(f'PASS: nothing overlaps, clips, shrinks or fades out in {count} views at {len(sizes)} {"touch screen" if touch else "window"} sizes, in {", ".join(font for font, _ in fonts)}', flush=True)


def steady(browser):
    """At any width of the window, the drawing stays where it is from one layer to the next."""
    states = next(l['states'] for l in TRUTH if l['controller'] == 'ibex' and l['variant'] == 'default')
    gestures, places = {s['state']: s['gesture'] for s in states}, {}
    choose(browser, 'ibex', 'default')
    for state in ('Base', 'Base + mod2', 'Base + fn', 'Gamepad', 'Steering', 'Menu Keys'):
        browser.run(STATE, gestures[state])
        for width in range(320, 1500, 20):
            browser.size(width, 800)
            top = browser.js('scrollTo(0, 0); return Math.round(document.querySelector("#stage").getBoundingClientRect().y)')
            places.setdefault(width, set()).add(top)
    moves = {width: sorted(tops) for width, tops in places.items() if len(tops) > 1}
    assert not moves, f'the drawing moves with the layer in windows this wide: {moves}'
    print(f'PASS: the drawing stays where it is in every layer, at {len(places)} widths', flush=True)
