"""How the page looks, checked where it can be measured: nothing covers, crosses, clips or crowds anything else.

It runs on the real page at five sizes, on every controller, in the layers with the longest words. The page uses the
visitor's own font, so it runs in this machine's and again in a much wider one.
"""
from browser_labels import TRUTH, choose

SIZES = ((1920, 1080), (1440, 800), (1280, 760), (820, 1180), (390, 844))
# Fonts as wide as a visitor could have: macOS and Windows have the first, bare Linux the second.
WIDE = "Verdana,'DejaVu Sans'"
STATES = ('Base', 'Base + mod0', 'Base + mod2', 'Base + fn', 'Base + fn start', 'Gamepad', 'Menu Keys', 'Steering')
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
  const wrong = [], words = demoPage.words();
  const owner = (x, y) => {
    const node = document.elementFromPoint(x, y)?.closest('[data-control],[data-stick],[data-pad],[data-map]');
    if (!node) return null;
    const {control, stick, pad, map} = node.dataset;
    return control ? `control:${control}` : stick ? `stick:${stick}` : pad ? `pad:${pad}` : `map:${map}`;
  };
  const svg = document.querySelector('.controller');
  svg.scrollIntoView({block: 'nearest'});
  const stage = document.querySelector('#stage'), inStage = ([x, y, w, h]) => {
    const box = stage.getBoundingClientRect();
    return x >= box.x + 1 && x + w <= box.right - 1;
  };
  const judge = words => {
    for (const {text, box: [x, y, w, h], owner: mine, size, kind} of words) {
      const what = `"${text}" on ${mine ?? 'nothing'}`, outside = kind === 'name' || kind.includes('title');
      if (size < (kind.includes('name') || kind.includes('hint') || kind.includes('title') ? 9.4 : 10)) wrong.push(`${what} is ${size} px`);
      if (y < 1 || y + h > innerHeight - 1) continue;
      const inset = Math.min(3, h / 4), points = [[x + 1, y + inset], [x + w - 1, y + inset], [x + 1, y + h - inset], [x + w - 1, y + h - inset], [x + w / 2, y + h / 2]];
      for (const [px, py] of points) {
        const there = owner(px, py);
        // A stick's ring lies under its cap, and L3 is printed on the cap.
        if (outside ? there && there !== mine : there !== mine) { wrong.push(`${what} is over ${there ?? 'the shell'}`); break; }
      }
    }
    for (let i = 0; i < words.length; i++) for (let j = 0; j < i; j++) {
      const [a, b] = [words[i].box, words[j].box];
      const across = Math.min(a[0] + a[2], b[0] + b[2]) - Math.max(a[0], b[0]), down = Math.min(a[1] + a[3], b[1] + b[3]) - Math.max(a[1], b[1]);
      if (across > 1 && down > 3) wrong.push(`"${words[i].text}" touches "${words[j].text}"`);
    }
  };
  // The drawing can be wider than a phone: look at it from both ends.
  const sides = stage.scrollWidth > stage.clientWidth + 1 ? [0, (stage.scrollWidth - stage.clientWidth) / 2, stage.scrollWidth] : [0], seen = new Set();
  for (const side of sides) {
    stage.scrollLeft = side;
    await demoPage.frames(2);
    const here = demoPage.words().filter(word => inStage(word.box));
    here.forEach(word => seen.add(`${word.owner} ${word.text}`));
    judge(here);
  }
  for (const word of words) if (!seen.has(`${word.owner} ${word.text}`)) wrong.push(`"${word.text}" can't be scrolled to`);
  stage.scrollLeft = 0;

  const light = colour => {
    const [r, g, b] = colour.match(/[\\d.]+/g).slice(0, 3).map(v => (v /= 255) <= .03928 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4);
    return .2126 * r + .7152 * g + .0722 * b;
  };
  const under = node => {
    const owner = node.closest('[data-control],[data-stick],[data-pad],[data-map]');
    const inside = !node.classList.contains('name') || node.classList.contains('inside') || node.closest('.cap');
    const chip = node.closest('.chip'), face = chip ? chip.querySelector('path') : inside && !node.classList.contains('title') ? owner?.querySelector(':scope > .face, :scope > .well') : null;
    const fill = getComputedStyle(face ?? document.querySelector('.shell')).fill, gradient = /url\\("?#([\\w-]+)/.exec(fill);
    return gradient ? getComputedStyle(document.getElementById(gradient[1]).firstElementChild).stopColor : fill;
  };
  for (const node of svg.querySelectorAll('text')) {
    if (!node.textContent || !node.checkVisibility()) continue;
    const [a, b] = [light(getComputedStyle(node).fill), light(under(node))].sort((x, y) => y - x), ratio = (a + .05) / (b + .05);
    if (ratio < 4.5) wrong.push(`"${node.textContent}" has contrast ${ratio.toFixed(1)}`);
  }
  if (document.documentElement.scrollWidth > innerWidth) wrong.push(`the page is ${document.documentElement.scrollWidth} px wide`);
  for (const node of document.querySelectorAll('button, h1, h2, #stack b, th')) {
    if (node.checkVisibility() && node.scrollWidth > node.clientWidth + 1) wrong.push(`"${node.textContent}" is cut off`);
  }
  if (innerWidth >= 1400) {
    const side = document.querySelector('.side.right');
    if (side.scrollHeight > side.clientHeight + 1) wrong.push(`the right side needs ${side.scrollHeight} px and has ${side.clientHeight}`);
    if (document.documentElement.scrollHeight > innerHeight + 1) wrong.push('the page scrolls');
  }
  // The Deck's screen holds the cards, all of each.
  const glass = document.querySelector('.glass')?.getBoundingClientRect();
  if (Boolean(glass) !== svg.classList.contains('neptune')) wrong.push('the outputs are on the wrong side of a screen');
  for (const card of glass ? document.querySelectorAll('.glass .card') : []) {
    if (!card.checkVisibility()) continue;
    const box = card.getBoundingClientRect(), what = card.getAttribute('aria-labelledby');
    if (box.x < glass.x || box.y < glass.y || box.right > glass.right || box.bottom > glass.bottom) wrong.push(`${what} leaves the screen`);
    if (card.scrollHeight > card.clientHeight + 1) wrong.push(`${what} needs ${card.scrollHeight} px and has ${card.clientHeight}`);
  }
  for (const node of glass ? document.querySelectorAll('.glass .key text') : []) {
    const size = parseFloat(getComputedStyle(node).fontSize) * node.getScreenCTM().a;
    if (size < 7.6) wrong.push(`the key ${node.textContent} is ${size.toFixed(1)} px`);
  }
  scrollTo(0, 0);
  await demoPage.frames(1);
  // Whatever the screen, the controller is what you see first.
  if (svg.getBoundingClientRect().y > innerHeight * .55) wrong.push(`the controller starts ${Math.round(svg.getBoundingClientRect().y)} px down`);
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
    const point = new DOMPoint(box.x + box.width / 2, box.y + box.height / 2).matrixTransform(matrix);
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


def anatomy(browser):
    """The controls stand where they do on the real thing, and the halves mirror each other."""
    for controller, real in MEASURED.items():
        choose(browser, controller, 'default')
        drawn = browser.run(PLACES)
        off = {n: round(v, 3) for n, v in fit(real, drawn).items() if v > 0.04}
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
            assert abs(kx - x) < 1 and abs(ky - y) < w * 0.06 and kw < w * 0.62 and kh < w * 0.4, f'{controller}: {source} has its click key off its cap'
    print('PASS: controls stand where they do on the three real controllers, mirrored, with L3 and R3 on their sticks', flush=True)


def wear(browser, font):
    """Give the page a font before it starts, as another machine would. The page's own policy stays on."""
    browser.cdp('Page.enable', {})
    browser.cdp('Page.addScriptToEvaluateOnNewDocument', {'source': """const sheet = new CSSStyleSheet();
      sheet.replaceSync(`body { font-family:%s !important }`); document.adoptedStyleSheets = [sheet];""" % font})
    browser.request('POST', f'/session/{browser.session}/refresh', {})
    browser.wait(lambda: browser.js('return document.body.classList.contains("ready")'), 'the page is back')


def look(browser):
    default = {l['controller']: {s['state']: s['gesture'] for s in l['states']} for l in TRUTH if l['variant'] == 'default'}
    wrong, count = [], 0
    # They float over the drawing for a moment on a phone, and would be what is found under a point.
    browser.cdp('Emulation.setScrollbarsHidden', {'hidden': True})
    measure = """const pen = document.createElement('canvas').getContext('2d');
      pen.font = `600 100px ${getComputedStyle(document.body).fontFamily}`; return pen.measureText('Middle Gamepad').width"""
    own = browser.js(measure)
    for font in ('this font', 'a wide font'):
        if font != 'this font':
            wear(browser, WIDE)
            assert browser.js(measure) >= own, 'the wide font is on'
        for width, height in SIZES:
            browser.size(width, height)
            for controller, states in default.items():
                choose(browser, controller, 'default')
                for state in STATES:
                    browser.run(STATE, states[state])
                    wrong += [f'{font} {width}×{height} {controller} {state}: {line}' for line in browser.run(LOOK)]
                    count += 1
    assert not wrong, f'{len(wrong)} faults:\n  ' + '\n  '.join(dict.fromkeys(wrong))
    print(f'PASS: nothing overlaps, clips, shrinks or fades out in {count} views at {len(SIZES)} sizes, in this font and a wide one', flush=True)
