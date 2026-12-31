"""The gyro on the page: whose layer has it on, in which colour, and what the motion card draws of a tilt."""
from browser_labels import choose
from browser_page import CLOCKED, engine, fresh, mode, soon

LINES = {'free': 'Tilt', 'steps': 'Same tilt again'}
# As the page shows them: each layer's dot, and what fills the cap of a stick whose touch has the gyro on.
COLOURS = '''
  const paint = document.createElement('canvas').getContext('2d', {willReadFrequently: true}), look = {}, body = document.body;
  const read = colour => { paint.clearRect(0, 0, 1, 1); paint.fillStyle = colour; paint.fillRect(0, 0, 1, 1); return [...paint.getImageData(0, 0, 1, 1).data].slice(0, 3); };
  const lab = colour => {
    const [r, g, b] = read(colour).map(v => (v /= 255) <= .04045 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4);
    const [l, m, s] = [[.4122, .5363, .0514], [.2119, .6807, .1074], [.0883, .2817, .63]].map(([x, y, z]) => Math.cbrt(x * r + y * g + z * b));
    return [.2105 * l + .7936 * m - .0041 * s, 1.978 * l - 2.4286 * m + .4506 * s, .0259 * l + .7828 * m - .8087 * s];
  };
  for (const tone of arguments[0]) {
    const dot = document.createElement('i'), held = document.createElement('i');
    dot.className = held.className = 'dot'; dot.dataset.tone = tone; held.dataset.held = ''; held.dataset.brings = tone;
    body.append(dot, held);
    look[tone] = [dot, held].map(node => lab(getComputedStyle(node).backgroundColor));
    dot.remove(); held.remove();
  }
  return look;
'''


def colours(browser):
    """No two layers share a colour, neither on their dots nor on the button that holds them, and none looks like another."""
    choose(browser, 'ibex', 'default')
    bar = browser.js('return [...document.querySelectorAll("#chips button[data-goal]")].map(node => node.dataset.goal)')
    tones = bar
    seen = browser.js(COLOURS, tones)
    assert all(dot == held for dot, held in seen.values()), ('a button that holds a layer has its colour', seen)
    far = {(one, other): 100 * sum((a - b) ** 2 for a, b in zip(seen[one][0], seen[other][0])) ** .5
           for i, one in enumerate(tones) for other in tones[:i]}
    near = min(far, key=far.get)
    assert len(tones) == 16 and far[near] > 7, ('two layers look alike', near, far[near])
    new = min(value for pair, value in far.items() if {'temp', 'thumb', 'circle'} & set(pair))
    assert new > 11, ('these are well apart from all', new)
    print(f'PASS: {len(tones)} layers have {len(tones)} colours, the nearest two {far[near]:.1f} apart: {" and ".join(near)}', flush=True)


CARD = '''
  const {find} = demoPage, tone = node => { const style = getComputedStyle(node); return style.getPropertyValue('--tone').trim(); };
  const cap = side => find(`control:${side}/click`), badge = find('#gyro-state');
  return {badge: badge.textContent, on: badge.hasAttribute('data-on'), words: find('#gyro-text').textContent, tone: badge.dataset.tone ?? null,
    aims: ['joystick', 'right_joystick'].map(side => cap(side).dataset.aims ?? null), up: [...document.querySelectorAll('#chips [aria-pressed=true]')].map(node => node.dataset.goal),
    under: [...document.querySelectorAll('#chips [data-under]')].map(node => node.dataset.goal), same: tone(badge) === tone(find('.card[aria-labelledby=motion-title]'))};
'''


def stacking(browser):
    """Both thumbs can have the gyro on, one after the other, and it is on until the last one lifts. A modifier on top of that
    makes it steps, and the page says so on its bar, on the caps and on the card."""
    left, right = 'stick:joystick', 'stick:right_joystick'
    for controller in ('ibex', 'neptune'):
        choose(browser, controller, 'default')
        mode(browser, 'touch')

        def card(badge, **rest):
            browser.wait(lambda: browser.js(CARD)['badge'] == badge, f'{badge}, not {browser.js(CARD)["badge"]}')
            browser.run('await demoPage.frames(2)')
            seen = browser.js(CARD)
            assert {key: seen[key] for key in rest} == rest and seen['same'], (controller, badge, rest, seen)

        def twice(stick):
            soon(browser, *[lambda: browser.click(stick)] * 2)
        for first, second, one, other in ((left, right, 'left', 'right'), (right, left, 'right', 'left')):
            fresh(browser)
            card('Gyro · off', on=False, tone=None, words='Double tap a stick to aim', aims=[None, None])
            twice(first)
            card(f'Held Gyro · {one}', on=True, tone='thumb', aims=['thumb', None] if one == 'left' else [None, 'thumb'])
            twice(second)
            card('Held Gyro · left + right', on=True, tone='thumb', aims=['thumb', 'thumb'], up=[] if controller == 'x' else browser.js(CARD)['up'])
            browser.click(first)
            card(f'Held Gyro · {other}', on=True, aims=['thumb', None] if other == 'left' else [None, 'thumb'])
            browser.click(second)
            card('Gyro · off', on=False, aims=[None, None])
        fresh(browser)
        browser.click('layer:mod0')
        card('Held Gyro Cursor · off', on=False, tone='temp', words='To aim: double tap a stick, hold L1')
        fresh(browser)
        browser.click('layer:temp')
        card('Held Gyro Cursor · right', on=True, tone='temp', words='Movement advances in steps', up=['base', 'mod0', 'thumb', 'temp'], under=['mod0', 'thumb'], aims=[None, 'temp'])
    choose(browser, 'dse', 'default')
    mode(browser, 'click')
    assert browser.js('return demoPage.find("layer:temp").disabled')
    browser.click('layer:gyro')
    browser.wait(lambda: browser.js('return !demoPage.find("layer:temp").disabled'), 'Gyro enables the Edge cursor')
    browser.click('layer:temp')
    browser.wait(lambda: browser.js(CARD)['badge'] == 'Held Gyro Cursor · on', 'the Edge has no thumb to name')
    choose(browser, 'ibex', 'default')
    fresh(browser)
    print('PASS: both thumbs have the gyro on in either order, and what has it on is named and coloured the same everywhere', flush=True)


# Move a pixel at a time and compare the visible pose to actual threshold crossings.
EDGE = CLOCKED % '''
  const {find, point, at, settle, engine} = demoPage, [x, y] = at('.controller', 0, .24), seen = [];
  point('pointerdown', [x, y]);
  for (let i = 0; i < args[0]; i++) {
    point('pointermove', [x + i, y]);
    await settle(8);
    const {gyro, output} = engine();
    seen.push({tilt:find('#stage .body').style.transform, ticks:gyro.motion.ticks, at:output.pointer,
      threshold:find('#gyro-threshold').textContent});
  }
  point('pointerup', [x + args[0], y]);
  return seen;
'''


def edge(browser):
    """A stepped pose may advance only when the mouse steps."""
    choose(browser, 'ibex', 'default')
    fresh(browser)
    browser.click('layer:temp')
    browser.wait(lambda: browser.text('#gyro-state') == 'Held Gyro Cursor · right', 'the gyro goes in steps')
    seen = browser.run(EDGE, 120)
    steps = changes = 0
    for was, now in zip(seen, seen[1:]):
        taken = now['ticks'] - was['ticks']
        assert now['threshold'] == '5'
        assert (now['at'] != was['at']) == (taken > 0), (was, now)
        if was['tilt'] != now['tilt']:
            assert taken > 0, (was, now)
            changes += 1
        steps += taken
    assert 8 < changes <= steps and changes < len(seen) / 2, (changes, steps)
    fresh(browser)
    print(f'PASS: controller advances on threshold crossings, {changes} poses in {steps} steps', flush=True)


STEPS = '''
  const [index] = args, {find, frames, engine} = demoPage, seen = {};
  const share = node => parseFloat(node.style.transform.split('scaleX(')[1] ?? 0);
  demoClock.begin();
  try {
    find('#reset').click(); demoPage.speed(1); await frames(2);
    keybindApp.play(index); await frames(2);
    for (let i = 0; i < 700; i++) {
      demoClock.advance(12); await frames(1);
      const {scene} = JSON.parse(keybindApp.frame(performance.now(), 0, 0));
      if (!scene?.playing) break;
      const line = scene.beats[scene.at].act, {pointer} = engine().output, one = seen[line] ??= {
        places: [], poses: [], turns: 0, leans: 0, slides: 0, words: []};
      if (String(one.places.at(-1)) !== String(pointer)) one.places.push(pointer);
      const pose = find('#stage .body').style.transform;
      if (pose !== one.poses.at(-1)) one.poses.push(pose);
      Object.assign(one, {threshold:find('#gyro-threshold').textContent, badge:find('#gyro-state').textContent});
      one.words.push(find('#gyro-text').textContent);
      one.turns += [...document.querySelectorAll('.rate > i')].some(bar => share(bar));
      one.leans += find('.body').style.transform !== '';
      one.slides += find('.mouse').hasAttribute('data-moving');
    }
    return seen;
  } finally { demoClock.end(); }
'''


def stepping(browser):
    """With identical turns, the second drawing steps and the readings keep updating."""
    choose(browser, 'ibex', 'default')
    index = browser.js("return Number(document.querySelector('#scenes [data-scene][data-tone=temp]').dataset.scene)")
    seen = browser.run(STEPS, index)
    free, gated = seen[LINES['free']], seen[LINES['steps']]
    assert free['badge'] == 'Held Gyro · right' and free['threshold'] == 'Off' and len(free['places']) > 40, ('it goes along', len(free['places']), free['badge'])
    assert gated['badge'] == 'Held Gyro Cursor · right' and gated['threshold'] == '5', (gated['badge'], gated['threshold'] == '5')
    steps = len(gated['places']) - 1
    assert 20 <= steps <= len(free['places']) * .8, (steps, len(free['places']))
    poses = [len(one['poses']) for one in (free, gated)]
    assert 8 < poses[1] < poses[0] * .6 and poses[0] > 40, poses
    assert not browser.js("return !!document.querySelector('#gyro-step,#gyro-trail')")
    assert not any('Drag' in words for one in seen.values() for words in one['words']), 'nobody has to drag anything while it plays'
    wide = max(x for x, _ in free['places']) - min(x for x, _ in free['places'])
    assert wide > 40, ('the tilt is plain to see', wide)
    assert all(one[what] > 40 for one in (free, gated) for what in ('turns', 'leans')) and free['slides'] and gated['slides'], ('the drawing, the card and the mouse move', free, gated)
    print(f'PASS: under Held Gyro Cursor the pointer takes {steps} steps where the same tilt had moved it {len(free["places"])} times', flush=True)
