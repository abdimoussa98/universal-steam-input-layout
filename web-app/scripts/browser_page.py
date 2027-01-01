"""What a person can do on the page, done with a real mouse, fingers and keys, against the layout's own state."""
import re

from browser_labels import DEFAULTS, TRUTH, WAYS, choose, gyro_of, name, shown, swipe_name

L1, SELECT, START, A, Y = 'control:switch/left_bumper', 'control:switch/button_menu', 'control:switch/button_escape', 'control:button_diamond/button_a', 'control:button_diamond/button_y'
# Everything that waits for the layout does so on a clock this suite moves, so a slow machine can't turn a tap to a hold.
CLOCKED = 'demoClock.begin(); try { %s } finally { demoClock.end(); }'


def engine(browser, *path):
    value = browser.snapshot()
    for step in path:
        value = value[step]
    return value


def fresh(browser):
    """Nothing held, at full speed."""
    touch = browser.js("return demoPage.find('#stage').dataset.pointer==='touch'")
    (browser.tap if browser.touch else browser.click)('#reset')
    browser.js('demoPage.speed(1)')
    if touch:
        mode(browser, 'touch')
    browser.wait(lambda: engine(browser, 'held') == [] and engine(browser, 'output', 'events') == [], 'a fresh start')
    browser.run('await demoPage.frames(1)')  # The drawing shows it too.


def layout_header(browser):
    """The picker stays on screen without moving the layers, even beside the landscape controller."""
    for width, height in ((320, 460), (390, 844), (667, 331), (820, 1100), (1440, 900)):
        browser.size(width, height, touch=width < 1000)
        press = browser.tap if browser.touch else browser.click
        browser.js('scrollTo(0, 0)')
        top = browser.js('return document.querySelector("#chips").getBoundingClientRect().top')
        press('#layout-choice')
        browser.wait(lambda: browser.js('return document.querySelector("#layout-choice[aria-expanded=true] + #layouts:popover-open") !== null'), 'picker opens')
        issues = browser.js("""const problems = [], box = selector => document.querySelector(selector).getBoundingClientRect();
          const menu = box('#layouts'), choice = box('#layout-choice');
          if (menu.left < 0 || menu.right > innerWidth || menu.top < 0 || menu.bottom > innerHeight) problems.push('offscreen');
          if (CSS.supports('width:anchor-size(width)') && innerHeight > 520 &&
              (Math.abs(menu.left - choice.left) > 1 || Math.abs(menu.width - choice.width) > 1 || menu.top < choice.bottom))
            problems.push('detached from selector');
          if (Math.abs(box('#chips').top - arguments[0]) > 1) problems.push('layers moved');
          for (const el of document.querySelectorAll('.toolbar, .pages, .actions, .field, .top button'))
            if (el.scrollWidth > el.clientWidth + 1) problems.push(el.id || el.className);
          return problems""", top)
        assert not issues, (width, height, issues)
        browser.js('document.querySelector("#layouts").hidePopover()')
    print('PASS: the layout picker fits from phone to desktop without moving the layers', flush=True)


def layouts(browser):
    """Every layout by the page's switches, each with its own controller, version and binds."""
    layout_header(browser)
    for layout in TRUTH:
        controller, variant = layout['controller'], layout['variant']
        browser.click('#layout-choice')
        browser.click(f'[data-controller="{controller}"]')
        if any(gyro_of(entry) == 'hold' for entry in TRUTH):
            browser.click(f'[data-gyro="{gyro_of(layout)}"]')
        browser.click(f'[data-variant="{variant}"]')
        browser.run('await demoPage.frames(3)')
        state = browser.snapshot()
        assert state['layout'].startswith(f'{controller} ') and f'· {gyro_of(layout)} gyro ·' in state['layout'] and state['layout'].endswith(f'· {variant}'), state['layout']
        fields = browser.js("return [...document.querySelectorAll('#layout-choice strong')].map(el => el.textContent)")
        assert fields == [browser.js("return document.querySelector('#controllers [aria-pressed=true]').firstChild.textContent"),
                          gyro_of(layout).capitalize(), variant.capitalize()], fields
        assert browser.text('#controllers [aria-pressed=true] span') == state['tag'], state['tag']
        assert browser.js('return document.querySelector(".controller").classList.contains(arguments[0])', controller)
        browser.click('#layout-choice')
        browser.click(A)
        browser.wait(lambda: engine(browser, 'output', 'text') == 'f', f'A types on {controller} {variant}')
        assert engine(browser, 'error') is None
    choose(browser, 'ibex', 'default')
    print(f'PASS: the switches reach all {len(TRUTH)} layouts, and each one plays', flush=True)


RAIL = CLOCKED % '''
  const [scale] = args, seen = [], node = demoPage.find('control:switch/left_bumper'), rail = demoPage.find('#rail');
  demoPage.find('#reset').click(); demoPage.speed(scale);
  const look = () => seen.push({phase: rail.dataset.phase, ways: [...rail.querySelectorAll('.ways li')].map(li => [...li.children].map(n => n.textContent)),
    share: parseFloat(rail.querySelector('i').style.transform.split('(')[1]), left: rail.querySelector('p').textContent,
    ring: node.querySelector('.timer').getAttribute('stroke-dasharray'), wheel: demoPage.engine().output.wheel});
  for (const [wait, type] of [[0, 'pointerdown'], [150], [0, 'pointerup'], [50], [0, 'pointerdown'], [160], [0, 'pointerup'], [500]]) {
    await demoPage.settle(wait * scale);
    if (type) { demoPage.point(type, demoPage.at('control:switch/left_bumper')); await demoPage.frames(2); }
    look();
  }
  return seen;
'''


COUNTDOWN = CLOCKED % '''
  const [controls] = args, seen = {}, dot = document.createElement('canvas').getContext('2d', {willReadFrequently: true});
  const rgb = colour => { dot.fillStyle = colour; dot.fillRect(0, 0, 1, 1); return [...dot.getImageData(0, 0, 1, 1).data].slice(0, 3); };
  const linear = colour => rgb(colour).map(v => (v /= 255) <= .04045 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4);
  const light = colour => { const [r, g, b] = linear(colour); return .2126 * r + .7152 * g + .0722 * b; };
  // Where on the colour wheel, in degrees. OKLab, where shades of one colour look like one colour.
  const hue = colour => {
    const [r, g, b] = linear(colour);
    const [l, m, s] = [[.4122, .5363, .0514], [.2119, .6807, .1074], [.0883, .2817, .63]].map(([x, y, z]) => Math.cbrt(x * r + y * g + z * b));
    return Math.atan2(.0259 * l + .7828 * m - .8087 * s, 1.978 * l - 2.4286 * m + .4506 * s) * 180 / Math.PI;
  };
  const contrast = (one, other) => { const [a, b] = [light(one), light(other)].sort((x, y) => y - x); return (a + .05) / (b + .05); };
  // The colours fade in. A slow machine is still at it when a clock says it is over, so they are ended.
  const faded = async () => {
    await demoPage.frames(2);
    for (const fade of document.getAnimations()) if (/color|fill|stroke$/.test(fade.transitionProperty ?? '')) fade.finish();
  };
  for (const control of controls) {
    demoPage.find('#reset').click(); demoPage.speed(1); await demoPage.frames(2);
    const node = demoPage.find(control), [face, rim, timer] = ['face', 'rim', 'timer'].map(name => node.querySelector(`:scope > .${name}`));
    demoPage.point('pointerdown', demoPage.at(control)); await demoPage.settle(90); await faded();
    const [key, under, line] = [face, rim, timer].map(one => getComputedStyle(one)).map(({fill, stroke, visibility, strokeWidth}) => ({fill, stroke, visibility, width: parseFloat(strokeWidth)}));
    const bar = getComputedStyle(demoPage.find('#rail .track i')).backgroundColor;
    const card = [...document.querySelectorAll('#stack .track i')].map(one => getComputedStyle(one).backgroundColor);
    // How much of the line is behind something else, from the end it leaves by.
    timer.style.pointerEvents = 'stroke'; timer.setAttribute('stroke-dasharray', '1 1');
    const place = timer.getScreenCTM(), length = timer.getTotalLength();
    const hidden = [...Array(50).keys()].filter(i => {
      const {x, y} = timer.getPointAtLength(length * (1 - (i + .5) / 50)).matrixTransform(place), on = document.elementsFromPoint(x, y);
      return !on.includes(timer) || on.slice(0, on.indexOf(timer)).some(one => one.matches('.shell,.panel,.face') && !node.contains(one));
    });
    timer.style.pointerEvents = '';
    await demoPage.settle(300); await faded();
    seen[control] = {shown: [under, line].every(one => one.visibility === 'visible'), wider: under.width - line.width, hidden: hidden.length,
      line: contrast(line.stroke, under.stroke), key: contrast(line.stroke, key.fill), apart: Math.abs((hue(line.stroke) - hue(key.fill) + 540) % 360 - 180),
      together: bar === line.stroke && card.includes(bar), colour: line.stroke, after: getComputedStyle(face).fill};
    demoPage.point('pointerup', demoPage.at(control)); await demoPage.settle(600);
  }
  return seen;
'''


def countdown(browser):
    """While a held button is timed it has its layer's colour at half strength and the full colour round it, all of it in
    sight. The bar and the card have that colour too, and the button lights up in it when the time is up."""
    for variant, controls in (('default', (L1, 'control:switch/right_bumper', SELECT)), ('alternative', ('control:left_trigger/edge', 'control:right_trigger/edge'))):
        choose(browser, 'ibex', variant)
        found = browser.run(COUNTDOWN, controls)
        for control, seen in found.items():
            assert seen['shown'] and seen['wider'] >= 4 and seen['line'] > 7 and seen['key'] > 2 and seen['together'], (control, seen)
            assert seen['apart'] < 20 and seen['after'] == seen['colour'], ('one colour, in two strengths', control, seen)
            assert seen['hidden'] <= 2, ('the line runs where it can be seen', control, seen)
        assert len({seen['colour'] for seen in found.values()}) == len(controls), ('a colour for each layer', found)
    choose(browser, 'ibex', 'default')
    fresh(browser)
    print("PASS: a held button has its layer's colour, at half strength with the full colour running round it while it is timed", flush=True)


def pace(browser):
    """At each speed the line round a button moves from the first frame, by the same part in each, and ends on time."""
    for scale in (1, 2, 4, 8, 16, 32, 64):
        left, end, over = browser.run(CLOCKED % '''
          const [control, scale] = args, timer = demoPage.find(control).querySelector('.timer'), left = [];
          const now = () => getComputedStyle(timer).visibility === 'visible' ? parseFloat(timer.getAttribute('stroke-dasharray')) : 0;
          demoPage.find('#reset').click(); demoPage.speed(scale); await demoPage.frames(2);
          demoPage.point('pointerdown', demoPage.at(control)); await demoPage.frames(2);
          left.push(now());
          for (let i = 0; i < 6; i++) { await demoPage.settle(16); left.push(now()); }
          await demoPage.settle(300 * scale - 6 * 16 - 1.5 * scale); const end = now();
          await demoPage.settle(3 * scale); const over = now();
          demoPage.point('pointerup', demoPage.at(control)); await demoPage.settle(600 * scale);
          return [left, end, over]''', L1, scale)
        step = 16 / (300 * scale)
        assert left[0] > .99 and all(abs(a - b - step) < .0001 for a, b in zip(left, left[1:])), (scale, step, left)
        assert 0 < end < .01 and over == 0, (scale, end, over)
    fresh(browser)
    print('PASS: the line round a held button moves in the first frame, evenly, and ends on time at all seven speeds', flush=True)


def sizing(browser):
    """The controller is drawn as large as the visitor likes, still plays, and is as large at the next visit."""
    def drawn():
        return browser.js('const box = demoPage.find(".controller").getBoundingClientRect(); return [box.width, box.height]')
    def bars():
        # Scroll bars take room of their own, except on a Mac: the drawing then has that much less.
        return browser.js('const stage = demoPage.find("#stage"); return [stage.offsetWidth - stage.clientWidth, stage.offsetHeight - stage.clientHeight]')
    def pick(percent):
        browser.js('const slider = demoPage.find("#size"); slider.value = arguments[0]; slider.dispatchEvent(new Event("input", {bubbles: true}))', percent)
        browser.run('await demoPage.frames(3)')
        assert browser.text('#size-now') == f'{percent}%', browser.text('#size-now')
        return drawn()
    for controller in shown(browser):
        choose(browser, controller, 'default')
        full = pick(100)
        for percent in (40, 70, 160):
            fresh(browser)
            size = pick(percent)
            assert all(abs(now / (then - bar) - percent / 100) < .02 for now, then, bar in zip(size, full, bars())), (controller, percent, size, full, bars())
            for control, typed in ((A, 'f'), ('control:dpad/dpad_north', 'f1')):
                browser.click(control)
                browser.wait(lambda: engine(browser, 'output', 'text') == typed, f'{controller} at {percent}%: {control} plays')
            assert browser.js('return document.documentElement.scrollWidth <= innerWidth'), f'{controller} at {percent}%: the page keeps its width'
    small = pick(60)
    browser.reload()
    assert browser.text('#size-now') == '100%' and drawn() != small, ('fresh size on reload', drawn(), small)
    pick(100)
    print('PASS: the controller is drawn from 40% to 160% of what fits, plays at any size, and resets on reload', flush=True)


def one_ring(browser):
    """A tap on a button that waits for two things has one line, which empties once: white until the key is typed, then in the
    layer's colour for as long as a second press counts. The bar under the layer runs with it."""
    count = 0
    for variant, controls in (('default', (START, SELECT, L1, 'control:switch/right_bumper')), ('alternative', ('control:left_trigger/edge', 'control:right_trigger/edge'))):
        choose(browser, 'ibex', variant)
        for control in controls:
            for scale in (1, 8, 64):
                seen, typed = browser.run(CLOCKED % """
                  const [control, scale] = args, node = demoPage.find(control), seen = [], line = kind => node.querySelector(`:scope > .${kind}`);
                  const long = kind => getComputedStyle(line(kind)).visibility === 'visible' ? parseFloat(line(kind).getAttribute('stroke-dasharray')) : 0;
                  const sent = () => demoPage.engine().output.events.filter(e => ['down', 'tap'].includes(e.kind)).length;
                  demoPage.find('#reset').click(); demoPage.speed(scale); await demoPage.frames(2);
                  demoPage.point('pointerdown', demoPage.at(control)); await demoPage.settle(48 * scale);
                  demoPage.point('pointerup', demoPage.at(control)); await demoPage.frames(1);
                  const before = sent(); let typed;
                  for (let at = 0; at < 170; at += 5) {
                    const bar = document.querySelector('#stack .track'), [fill, until, mark] = bar?.children ?? [], share = one => parseFloat(one.style.transform.split('(')[1]); // It can be 3e-05.
                    if (typed === undefined && sent() > before) typed = seen.length;
                    seen.push({left: long('timer'), white: long('until'), split: long('split') > 0, colours: ['timer', 'until'].map(kind => getComputedStyle(line(kind)).stroke),
                      bars: document.querySelectorAll('#stack .track').length, bar: bar && [share(fill), share(until), parseFloat(mark.style.left) / 100]});
                    await demoPage.settle(5 * scale);
                  }
                  await demoPage.settle(600 * scale);
                  return [seen, typed];""", control, scale)
                place, lefts = (variant, control, scale), [one['left'] for one in seen]
                going = [one for one in seen if one['left']]
                assert len(going) > 25 and lefts[0] > .95 and all(a > b for a, b in zip(lefts, lefts[1:]) if a) and not lefts[-1], (*place, 'empties once', lefts)
                white = [bool(one['white']) for one in seen]
                assert typed and white == [i < typed for i in range(len(seen))] and all(one['split'] == bool(one['white']) for one in seen), (*place, 'white until the key is typed', typed, white)
                assert going[0]['colours'][1] == 'rgb(255, 255, 255)' != going[0]['colours'][0], (*place, going[0])
                for one in going:
                    full, until, mark = one['bar']
                    assert one['bars'] == 1 and abs(full + one['left'] - 1) < .002 and abs(until - min(full, mark)) < .002 and abs(max(0, mark - full) - one['white']) < .002, (*place, one)
                count += 1
    choose(browser, 'ibex', 'default')
    fresh(browser)
    print(f'PASS: a tap has one line that empties once, white until its key is typed, {count} times on six buttons at three speeds, and the bar runs with it', flush=True)


def timing(browser):
    """The bar over the controller through a tap and a hold, at two speeds, and that its promises come true."""
    for scale in (1, 8):
        seen = browser.run(RAIL, scale)
        phases = [s['phase'] for s in seen]
        assert phases == ['InitialHold', 'InitialHold', 'ReleaseWindow', 'ReleaseWindow', 'SecondHold', 'Covered', phases[6], 'idle'], phases
        assert abs(seen[1]['share'] - .5) < .02, seen[1]
        assert seen[1]['left'] == '150 ms left', ('in the layout\'s own time at any speed', seen[1])
        assert abs(float(seen[1]['ring'].split()[0]) - .5) < .02, ('the ring round L1', seen[1]['ring'])
        ways = dict(seen[3]['ways'])
        assert set(ways) == {'Tap again', 'Press and hold', 'Wait'} and ways['Press and hold'].startswith('Scroll down'), ways
        assert seen[7]['wheel'] > seen[3]['wheel'], 'it said a hold scrolls down'
    fresh(browser)
    print('PASS: the bar shows a hold, the window after it and the second press at full speed and at an eighth, and does what it said', flush=True)


def speed(browser):
    """The slider starts at an eighth, in its middle, and its right end is full speed. Time runs as it says."""
    browser.reload()
    def shown():
        return browser.js('const slider = demoPage.find("#speed"); return [slider.value / slider.max, demoPage.find("#speed-now").textContent]')
    def passes():
        return browser.run(CLOCKED % """
          const place = demoPage.at('control:button_diamond/button_a');
          demoPage.point('pointerdown', place); await demoPage.frames(2);
          const before = demoPage.engine().now;
          demoClock.advance(1600);
          demoPage.point('pointerup', place); await demoPage.frames(2);
          return demoPage.engine().now - before;""")
    assert shown() == [.5, '1/8×'] and passes() == 200, (shown(), passes())
    browser.click('#speed', x=.97)
    browser.keys('\ue00c')
    assert shown() == [1, '1×'] and passes() == 1600, (shown(), passes())
    browser.js('demoPage.find("#speed").focus()')
    for pressed, left in (('\ue012', '1/2×'), ('\ue012', '1/4×'), ('\ue011', '1/64×')):  # Left, Left, Home
        browser.keys(pressed)
        browser.wait(lambda: shown()[1] == left, f'the slider goes to {left} by the keyboard')
    browser.keys('\ue00c')
    assert passes() == 25, passes()
    browser.click('#speed', x=0)
    browser.keys('\ue00c')
    assert shown() == [.5, '1/8×'], shown()
    fresh(browser)
    print('PASS: the speed slider starts at 1/8 in its middle, ends at full speed, and time runs as it says', flush=True)


def clock(browser):
    """Exercise the engine's playback API directly now that Playground has no transport."""
    browser.run(CLOCKED % '''
      const page = demoPage, check = (truth, what) => { if (!truth) throw new Error(what); };
      const frame = () => JSON.parse(keybindApp.frame(performance.now(), 0, 0));
      page.find('#reset').click(); page.speed(1); await page.frames(2);
      page.point('pointerdown', page.at('control:switch/left_bumper'), 2); await page.frames(2);
      keybindApp.pause(true); await page.frames(2);
      const [due] = page.engine().timers.map(t => t.due), before = page.engine().now;
      await page.settle(5000);
      check(page.engine().now === before, 'time went on during a pause');
      page.point('pointerdown', page.at('control:switch/left_bumper'), 2); await page.frames(2);
      check(page.engine().held.includes('switch/left_bumper'), 'a pause must hold everything still');
      page.point('pointerdown', page.at('control:switch/left_bumper'), 2); await page.frames(2);
      keybindApp.step(); await page.frames(2);
      check(page.engine().now === due, `a step went to ${page.engine().now}, not ${due}`);
      check(frame().paused, 'still paused after a step');
      page.point('pointerdown', page.at('control:switch/left_bumper'), 2);
      keybindApp.pause(false); await page.settle(20);
      check(!page.engine().held.length, 'letting go during a pause counts once time runs');
      page.restart(); await page.frames(2);
      check(!frame().recorded, 'nothing to replay yet');
      await page.press('control:button_diamond/button_a'); await page.settle(400);
      check(page.engine().output.text === 'f', 'A types');
      keybindApp.replay();
      check(frame().now < 100, 'a replay starts at the beginning');
      await page.settle(1000);
      frame();
      check(page.engine().output.text === 'f', 'the replay types it again');
    ''')
    fresh(browser)
    print('PASS: pause holds time and hands, step goes to the next timer, replay repeats what was done', flush=True)


def slow(browser):
    """A page that draws five frames a second must still time every touch by when it happened."""
    for scale, delay in ((1, 0), (8, 0), (1, 200)):
        state = browser.run('''
          const [scale, delay] = args, page = demoPage;
          page.find('#reset').click(); page.speed(scale); await page.mode('touch');
          demoClock.begin(delay);
          try {
            const go = async (wait, type, x, y) => { demoClock.advance(wait * scale); page.point(type, page.at('pad:right_trackpad', x, y)); await page.frames(2); };
            await go(30, 'pointerdown', 0, -.8); await go(60, 'pointerup', 0, -.8); await go(50, 'pointerdown', 0, -.8);
            for (let i = 1; i < 10; i++) await go(30, 'pointermove', .8 * Math.sin(i * Math.PI / 6), -.8 * Math.cos(i * Math.PI / 6));
            await go(30, 'pointerup', -.8, 0); await page.settle(500 * scale);
            return page.engine();
          } finally { demoClock.end(); await page.mode('click'); }''', scale, delay)
        assert state['output']['wheel'] > 0 and state['stack'] == ['Base'], state
        edges = [e['at'] for e in state['output']['events'] if e['detail'] == 'right_trackpad/touch' and e['kind'] in ('press', 'release')]
        assert abs(edges[1] - edges[0] - 60) <= 1 and abs(edges[2] - edges[1] - 50) <= 1, edges
    fresh(browser)
    print('PASS: circling a pad after a tap scrolls at full speed and at an eighth, and touches keep their times at five frames a second', flush=True)


def finger(browser, kind, target, ident):
    browser.run('''const [kind, target, id] = args;
      demoPage.point(kind, demoPage.at(target), 0, {pointerId: id, pointerType: 'touch', isPrimary: id === 2});
      await demoPage.frames(2);''', kind, target, ident)


def key(browser, code, down, text=''):
    browser.cdp('Input.dispatchKeyEvent', {'type': 'keyDown' if down else 'keyUp', 'code': code, 'key': text or code, 'text': text if down else ''})


def held(browser):
    return [c for c in engine(browser, 'held') if not c.startswith('switch/') or 'trackpad' not in c]


def hands(browser):
    """A mouse, two fingers and the keyboard, and hands that go away."""
    fresh(browser)
    browser.click(L1, button=2)
    browser.wait(lambda: held(browser) == ['switch/left_bumper'], 'a right-click keeps L1 held')
    browser.click(A)
    browser.wait(lambda: engine(browser, 'output', 'text') == 'g', 'a click under a held modifier')
    browser.click(L1, button=2)
    browser.wait(lambda: held(browser) == [], 'the next right-click lets it go')
    fresh(browser)
    finger(browser, 'pointerdown', L1, 2)
    browser.wait(lambda: browser.js('return demoPage.find("#rail").dataset.phase') == 'Held', 'one finger holds L1')
    finger(browser, 'pointerdown', A, 3)
    assert set(held(browser)) == {'switch/left_bumper', 'button_diamond/button_a'}, held(browser)
    finger(browser, 'pointerup', A, 3)
    browser.wait(lambda: held(browser) == ['switch/left_bumper'], 'the second finger lifts alone')
    finger(browser, 'pointerup', L1, 2)
    browser.wait(lambda: held(browser) == [] and engine(browser, 'output', 'text') == 'g', 'both fingers lifted')
    fresh(browser)
    browser.js('demoPage.find(arguments[0]).focus()', A)
    for _ in range(3):
        key(browser, 'Space', True, ' ')  # A key that repeats is one long press.
    browser.wait(lambda: held(browser) == ['button_diamond/button_a'], 'Space holds the control in focus')
    key(browser, 'Space', False, ' ')
    browser.wait(lambda: held(browser) == [] and engine(browser, 'output', 'text') == 'f', 'one press, however long the key repeats')
    browser.js('demoPage.find("stick:joystick").focus()')
    key(browser, 'ArrowRight', True)
    browser.wait(lambda: engine(browser, 'output', 'down') == ['D'], 'an arrow key leans the stick in focus')
    browser.js('dispatchEvent(new Event("blur"))')
    browser.wait(lambda: held(browser) == [], 'leaving the page lets everything go')
    key(browser, 'ArrowRight', False)
    fresh(browser)
    browser.click('stick:joystick', button=2, x=.8)
    browser.wait(lambda: engine(browser, 'output', 'down') == ['D'], 'a right-click leaves the stick leaning')
    browser.click('stick:joystick', button=2, x=.8)
    browser.wait(lambda: engine(browser, 'output', 'down') == [], 'and the next lets it spring back')
    print('PASS: mouse, two fingers and keys hold, chord, lean and let go, and nothing stays held when the page is left', flush=True)


def pads(browser):
    """To touch, a pad answers to swipes, by finger, by two fingers on a laptop and by the arrow keys, and shows them. A tap
    on it types nothing. An edge press stays directional as it moves across a dual pad."""
    browser.size(1440, 900)
    count = 0
    for layout in DEFAULTS:
        base = next(s for s in layout['states'] if s['state'] == 'Base')['pads']
        if not base:
            continue
        choose(browser, layout['controller'], 'default')
        source, does = next((source, does) for source, does in base.items() if 'swipe up' in does)
        pad = f'pad:{source}'
        mode(browser, 'touch')
        for index, (way, toward) in enumerate(WAYS.items()):
            want = does[f'swipe {way}']
            fresh(browser)
            shown = browser.run(CLOCKED % """
              const [pad, way] = args, node = demoPage.find(pad);
              const line = () => { const at = name => Number(node.querySelector('line.trail').getAttribute(name)); return [at('x2') - at('x1'), at('y2') - at('y1')]; };
              const drawn = () => { const [x, y] = line(); return node.hasAttribute('data-pulling') && x * way[0] + y * way[1] > 20 && Math.abs(x * way[1]) + Math.abs(y * way[0]) < 1; };
              // It ripples where the thumb is, and never in the middle.
              const ripples = () => [...document.querySelectorAll('.controller .ripple')].filter(ring => ring.getAnimations().length).map(ring => Math.sign(Math.round((ring.getAttribute('cx') * way[0] + ring.getAttribute('cy') * way[1]) / 8)));
              return await demoPage.swipe(pad, way, () => ({trail: drawn(), ripples: ripples(), lead: node.dataset.lead, lit: [...node.querySelectorAll('.lit[data-swiped]')].map(edge => Number(edge.dataset.swiped)),
                words: [...node.querySelectorAll('.way[data-on]')].map(word => word.textContent)}));""", pad, toward)
            assert shown == {'trail': True, 'ripples': [1], 'lead': 'touch', 'lit': [index], 'words': [swipe_name(want)]}, f'{pad} swiped {way} shows {shown}'
            browser.wait(lambda: tapped(browser) == [want], f'{pad} swiped {way} sends {want}')
            fresh(browser)
            browser.click(pad, x=toward[0] * .9, y=toward[1] * .9 or -.12)
            browser.wait(lambda: not engine(browser, 'surfaces', source, 'touching'), 'the finger is off')
            browser.run('await demoPage.frames(3)')
            assert tapped(browser) == [], f'a tap on {pad} typed {tapped(browser)}'
            before = browser.js('return [scrollX, scrollY]')
            # Two fingers go on for a while: that is one swipe, and another only where a slow machine let them rest on the way.
            swipes = wheel(browser, pad, toward, times=3)
            browser.wait(lambda: tapped(browser) == [want] * swipes, f'two fingers over {pad} going {way} send {want} {swipes} times, not {tapped(browser)}')
            assert browser.js('return [scrollX, scrollY]') == before, 'the page stays where it is'
            fresh(browser)
            browser.js('demoPage.find(arguments[0]).focus()', pad)
            browser.keys('\ue013\ue014\ue015\ue012'[index])
            browser.wait(lambda: tapped(browser) == [want], f'an arrow key swipes {pad} {way}')
            count += 1
        # A swipe can start on a key without pressing it, however long it stays there.
        for stay in (0, 400):
            fresh(browser)
            slide(browser, f'map:{source}', (0, 1), stay)
            browser.wait(lambda: tapped(browser) == [does['swipe down']], f'a swipe that starts on a key of {pad} is only a swipe')
        mode(browser, 'click')
        pressed = {does[f'press {way}'] for way in WAYS} | {does.get('press centre')}
        for index, (way, toward) in enumerate(WAYS.items()):
            fresh(browser)
            clicked = browser.run(CLOCKED % """
              const [pad, way] = args, from = way.map(n => -.9 * n), sent = [];
              // From one side to the other, at once and after a while.
              for (const stay of [0, 400]) {
                demoPage.point('pointerdown', demoPage.at(pad, ...from)); await demoPage.settle(20 + stay);
                for (const far of [-.5, 0, .5, .9]) { demoPage.point('pointermove', demoPage.at(pad, ...way.map(n => n * far)), 0, {target: demoPage.find(pad)}); await demoPage.settle(20); }
                sent.push({down: demoPage.engine().output.down, at: demoPage.engine().surfaces[pad.slice(4)].position, lead: demoPage.find(pad).dataset.lead, lit: [...demoPage.find(pad).querySelectorAll('.chip[data-on]')].map(key => Number(key.dataset.way))});
                demoPage.point('pointerup', demoPage.at(pad, 0, 0), 0, {target: demoPage.find(pad)}); await demoPage.settle(900);
              }
              return sent;""", pad, toward)
            other = does[f"press {list(WAYS)[(index + 2) % 4]}"]
            for shown in clicked:
                if source != 'center_trackpad':
                    assert shown['down'] == [does[f'press {way}']] and shown['lit'] == [index], (pad, way, shown)
                    assert sum(n * axis for n, axis in zip(shown['at'], toward)) > .8
                    continue
                assert shown['down'] == [other] and (shown['lead'], shown['lit']) == ('click', [(index + 2) % 4]) and sum(n * way for n, way in zip(shown['at'], toward)) < -.8, (pad, way, shown)
            assert set(tapped(browser)) <= pressed, f'a click dragged {way} over {pad} swiped: {tapped(browser)}'
            fresh(browser)
            wheel(browser, pad, toward, times=2)
            browser.run('await demoPage.frames(3)')
            assert tapped(browser) == [], f'to click, two fingers over {pad} send {tapped(browser)}'
            fresh(browser)
            browser.js('scrollTo(0, 0); demoPage.find(arguments[0]).focus()', pad)
            arrow = f'Arrow{way.title()}'
            key(browser, arrow, True)
            browser.wait(lambda: tapped(browser)[:1] == [does[f'press {way}']], f'to click, an arrow key presses {pad} {way}')
            key(browser, arrow, False)
    choose(browser, 'ibex', 'default')
    fresh(browser)
    print(f'PASS: to touch, {count} swipes send their word once by finger, trackpad and arrow key and light their way, and a tap types nothing. To click, none of them swipes', flush=True)


# Which words of each stick and pad are the brighter ones, by the light that comes off them: what touching does or what clicking does.
BRIGHTER = """
  for (const motion of document.getAnimations()) motion.finish();
  const dot = document.createElement('canvas').getContext('2d', {willReadFrequently: true});
  const light = node => { const {fill, opacity} = getComputedStyle(node); dot.fillStyle = fill; dot.fillRect(0, 0, 1, 1); const [r, g, b] = dot.getImageData(0, 0, 1, 1).data; return opacity * (.3 * r + .6 * g + .1 * b); };
  return Object.fromEntries([...document.querySelectorAll('.stick,.surface')].map(node => {
    const words = [...node.querySelectorAll('.felt:not(.pad-label),.way,.tap')].filter(word => word.textContent && word.checkVisibility() && !word.matches('.surface .felt[data-on]'));
    const [touch, click] = [true, false].map(felt => words.filter(word => word.matches('.felt') === felt).map(light));
    return [node.dataset.stick ?? node.dataset.pad, !touch.length ? 'click' : !click.length ? 'touch' : Math.min(...touch) > Math.max(...click) + 25 ? 'touch' : Math.min(...click) > Math.max(...touch) + 25 ? 'click' : 'both'];
  }));"""


def brighter(browser, want, why):
    browser.wait(lambda: browser.js(BRIGHTER) == want, f'{why}: {browser.js(BRIGHTER)}, not {want}')


def faded(browser):
    """How strong the words of the set nobody uses now are: far back on a stick, where both share a place. On a pad each has
    its own, so it is only a bit fainter."""
    seen = browser.js("""for (const motion of document.getAnimations()) motion.finish();
      return [...document.querySelectorAll('.stick[data-lead],.surface[data-lead]')].flatMap(node => {
        const back = node.matches('.stick') === (node.dataset.lead === 'touch') ? '.way,.tap' : '.felt', words = [...node.querySelectorAll(node.matches('.stick') ? back : node.dataset.lead === 'touch' ? '.press .way' : '.says .way')];
        return words.filter(word => word.textContent && word.checkVisibility()).map(word => [node.matches('.stick'), Number(getComputedStyle(word).opacity)]); });""")
    assert len(seen) > 6 and all(.2 < one < .34 if stick else .5 < one < .8 for stick, one in seen), seen


def brightness(browser):
    """What touching and what clicking does is there at once, and the brighter is what a thumb does, or what it reaches first:
    the touch of a pad and the clicks of a stick. A click anywhere on a pad presses the key that is there."""
    choose(browser, 'ibex', 'default')
    mode(browser, 'click')
    fresh(browser)
    rest = {'joystick': 'click', 'right_joystick': 'click', 'left_trackpad': 'touch', 'right_trackpad': 'touch'}
    left = 'pad:left_trackpad'
    brighter(browser, rest, 'with nothing on it')
    faded(browser)
    x, y = browser.at(left, .7, 0)
    browser.cdp('Input.dispatchMouseEvent', {'type': 'mouseMoved', 'x': x, 'y': y})
    brighter(browser, {**rest, 'left_trackpad': 'click'}, 'a mouse that clicks is over a pad')
    browser.click('#reset')
    brighter(browser, rest, 'and off it again')
    browser.run('demoPage.point("pointerdown", demoPage.at(...args)); await demoPage.frames(2)', left, -.7, 0)
    assert browser.js('return demoPage.find(arguments[0]).dataset.lead', left) == 'click', 'a press brings the keys forward'
    after = browser.run('demoPage.point("pointerup", demoPage.at(...args)); await demoPage.frames(2); return demoPage.find(args[0]).dataset.lead', left, -.7, 0)
    assert after == 'click', 'and they stay so for a moment'
    brighter(browser, rest, 'and then step back')
    browser.run('demoPage.point("pointerdown", demoPage.at(...args)); await demoPage.frames(2)', 'stick:joystick', .8, 0)
    browser.wait(lambda: browser.js(BRIGHTER)['joystick'] == 'click', 'a stick that leans, once what a touch did there is gone')
    browser.run('demoPage.point("pointerup", demoPage.at(...args)); await demoPage.frames(2)', 'stick:joystick', .8, 0)
    mode(browser, 'touch')
    brighter(browser, dict.fromkeys(rest, 'touch'), 'to touch')
    faded(browser)
    for goal, does in (('mod0', 'click'), ('gamepad', 'click')):  # There a stick does nothing to touch, and in Gamepad no pad does.
        fresh(browser)
        browser.click(f'layer:{goal}')
        browser.wait(lambda: browser.js(BRIGHTER)['joystick'] == does, f'what there is on {goal}: {browser.js(BRIGHTER)}')
    fresh(browser)
    mode(browser, 'click')
    scene = browser.js('''return Number([...document.querySelectorAll("#scenes [data-scene]")]
        .find(node => node.textContent === "Swipe for keys").dataset.scene)''')
    browser.js('keybindApp.play(arguments[0])', scene)
    browser.wait(lambda: browser.js('return Boolean(document.querySelector(".lit[data-swiped]"))'), 'a swipe that plays lights its key')
    assert browser.js(BRIGHTER) == rest, 'and is a touch'
    for layout in DEFAULTS:
        choose(browser, layout['controller'], 'default')
        base = next(s for s in layout['states'] if s['state'] == 'Base')['pads']
        for source, does in base.items():
            for way, (x, y) in {**WAYS, 'centre': (0, 0)}.items():
                for far in (.55, .93) if x or y else (0,):
                    fresh(browser)
                    browser.click(f'pad:{source}', x=x * far, y=y * far)
                    region = 'centre' if source != 'center_trackpad' and far < .76 else way
                    want = does.get(f'press {region}')
                    browser.wait(lambda: tapped(browser)[:1] == ([want] if want else []), f'{source} clicked {far} {way} sends {want}, not {tapped(browser)}')
    choose(browser, 'ibex', 'default')
    fresh(browser)
    print('PASS: sticks and trackpads say what touching and what clicking does at once, the one in use brighter, and press where they are clicked', flush=True)


def plain(browser):
    """In Base a pad has the colours of the rest of the controller. To touch, its keys don't answer to the mouse over them."""
    for controller in ('ibex', 'neptune', 'dse'):
        choose(browser, controller, 'default')
        fresh(browser)
        source = 'center_trackpad' if controller == 'dse' else 'left_trackpad'
        colours = browser.js("""const pad = demoPage.find(arguments[0]), of = (what, how) => getComputedStyle(pad.querySelector(what))[how].match(/[\\d.]+/g).slice(0, 3).map(Number);
          return [of('.felt', 'fill'), of('.way:not(.felt)', 'fill')]""", f'pad:{source}')
        assert colours[0] == colours[1], (controller, 'what touching does has a colour of its own', colours)
        for how in ('touch', 'click'):
            mode(browser, how)
            fills = []
            for at in ((2, 2), browser.at(f'pad:{source}', .7, 0)):
                browser.cdp('Input.dispatchMouseEvent', {'type': 'mouseMoved', 'x': at[0], 'y': at[1]})
                browser.run('await new Promise(done => setTimeout(done, 160))')
                fills.append(browser.js('const key = demoPage.find(arguments[0]).querySelector("[data-way=\\"1\\"] .key"), style = getComputedStyle(key); return [style.fill, style.opacity]', f'pad:{source}'))
            assert (fills[0] == fills[1]) == (how == 'touch'), (controller, how, 'the mouse over a key', fills)
    choose(browser, 'ibex', 'default')
    print('PASS: pads have the colours of the rest of the controller, and their keys answer to a mouse only to click', flush=True)


def double_tap(browser):
    """A short first tap anywhere offers both scroll directions. Only the second landing selects the wheel."""
    count = 0
    mode(browser, 'touch')
    for controller in ('ibex', 'neptune'):
        choose(browser, controller, 'default')
        # The highlight must disappear with the timer, including before the next paint.
        history = browser.run(CLOCKED % """
            const {find, at, point, settle, speed} = demoPage, id = 'pad:right_trackpad', pad = find(id);
            const step = async (type, ms) => {
              if (type) point(type, at(id,0,.85), 0, {target:pad});
              await settle(ms);
              const map = pad.querySelector('.pad-map');
              return [map.hasAttribute('data-window'),getComputedStyle(map.querySelector('.tap-ends')).visibility,
                map.hasAttribute('data-scroll')];
            };
            demoPage.restart(); await settle(60);
            const remaining = () => parseFloat(pad.querySelector('.tap-ends > path').getAttribute('stroke-dasharray'));
            const start = await step('pointerdown', 40), open = await step('pointerup', 20);
            const arc = [remaining()];
            for (const delay of [45, 50]) {
              await step(null, delay);
              arc.push(remaining());
            }
            const expired = await step(null, 55), late = await step('pointerdown', 180);
            return [start,open,expired,late,await step('pointerup', 40),arc];
        """)
        idle = [False, 'hidden', False]
        first, middle, last = history.pop()
        assert 1 >= first > middle > last > 0, (controller, first, middle, last)
        assert history == [idle, [True, 'visible', False], idle, idle, idle], (controller, history)
        for scale, pointer in ((1, 'mouse'), (8, 'touch'), (64, 'mouse')):
            for first, second in (
                ((0, -.84), (0, .84)), ((0, .84), (0, -.84)), ((0, 0), (0, -.72)),
                ((.82, 0), (0, .72)), ((0, -.72), (0, -.72)), ((0, .95), (0, .95)),
                ((0, -.8), (0, 0)), ((0, .8), (.84, 0)), ((0, 0), (-.84, 0)),
            ):
                scrolls = second[1] != 0
                seen = browser.run(CLOCKED % """
                  const [scale, pointerType, first, second] = args, name = 'pad:right_trackpad', pad = demoPage.find(name);
                  const shown = () => {
                    document.getAnimations().forEach(motion => motion.finish());
                    const map = pad.querySelector('.pad-map');
                    return {open: map.hasAttribute('data-window'), lead:pad.dataset.lead,
                      timed:parseFloat(map.querySelector('.tap-ends > path').getAttribute('stroke-dasharray')) > 0,
                      ends:[...map.querySelectorAll('.tap-ends g text')]
                        .filter(t=>t.getBoundingClientRect().width > 0 && getComputedStyle(t.parentNode).display !== 'none')
                        .map(t=>Number(t.getAttribute('y'))),
                      targets:map.querySelector('.tap-ends').checkVisibility({opacityProperty:true,visibilityProperty:true}),
                      track:map.hasAttribute('data-scroll'),
                      labels:[...map.querySelectorAll('.tap-ends text')].map(n=>n.textContent),
                      clear:!map.querySelector('.pad-caption').checkVisibility({opacityProperty:true}) &&
                        map.querySelector('.pad-contact').getAttribute('opacity') === '0',
                      closed:getComputedStyle(map.querySelector('.pad-border')).strokeDasharray === 'none',
                      aligned:map.querySelector('.pad-border').getAttribute('d') === map.querySelector('.tap-ends > path').getAttribute('d'),
                      orbit:map.querySelectorAll('.scroll-path circle').length,
                      layer:demoPage.engine().stack.at(-1),
                      says:[...map.querySelectorAll('.scroll-caption text')].filter(t=>t.checkVisibility({visibilityProperty:true}))
                        .map(t=>[t.textContent,Number(t.getAttribute('y'))]),
                      wheel:demoPage.engine().output.wheel,stack:demoPage.engine().stack.length};
                  };
                  const go = async (type, x, y, wait) => { demoPage.point(type, demoPage.at(name, x, y), 0, {pointerType, ...(type === 'pointerdown' ? {} : {target: pad})}); await demoPage.settle(wait * scale); };
                  demoPage.restart(scale); await demoPage.settle(50 * scale);
                  await go('pointerdown', ...first, 60); await go('pointerup', ...first, 60);
                  const between = shown();
                  await go('pointerdown', ...second, 20);
                  const after = shown(), start = Math.atan2(second[1], second[0]);
                  // Crossing a target after missing both must not start scrolling.
                  for (let i = 1; i < 12; i++) await go('pointermove', .85 * Math.cos(start + i * Math.PI / 8), .85 * Math.sin(start + i * Math.PI / 8), 16);
                  const turned = shown();
                  await go('pointerup', 0, 0, 600);
                  return [between, after, turned, shown()];""", scale, pointer, first, second)
                between, after, turned, end = seen
                assert between['open'] and between['timed'] and between['targets'] and not between['track'], between
                assert between['ends'] == [-74, 74] and between['layer'] == 'RTP: Double Tap', (first, between)
                assert between['labels'] == ['Hold to scroll'] * 2 and between['lead'] == 'touch', between
                assert between['clear'] and between['closed'] and between['aligned'] and not between['says'], between
                assert not after['targets'] and not after['open'], after
                assert after['layer'] == ('RTP: Circular Scroll' if scrolls else 'RTP: Entry Point'), seen
                assert turned['says'] == ([['Circular Scroll', -11], ['Lift to release', 11]] if scrolls else []), seen
                assert not scrolls or turned['closed'], seen
                assert turned['track'] == scrolls and turned['orbit'] == 40, seen
                assert not end['targets'] and not end['open'], end
                assert after['track'] == scrolls, (controller, scale, second, after)
                assert (turned['wheel'] > 5) == scrolls and end['stack'] == 1 and not end['track'], (controller, scale, second, turned, end)
                count += 1
    choose(browser, 'ibex', 'default')
    mode(browser, 'click')
    fresh(browser)
    print(f'PASS: both scroll zones after a first tap, second-touch selection and release in {count} mouse and finger sequences at three speeds', flush=True)


def rings(browser):
    """What parts a stick's four keys is as wide all the way, and stays when the mouse is over the stick."""
    choose(browser, 'ibex', 'default')
    for controller in shown(browser):
        choose(browser, controller, 'default')
        for away in (True, False):
            x, y = (2, 2) if away else browser.js("return demoPage.at('stick:joystick', .6, -.6)")
            browser.cdp('Input.dispatchMouseEvent', {'type': 'mouseMoved', 'x': x, 'y': y})
            browser.run('await new Promise(done => setTimeout(done, 200))')
            seen = browser.js("""const stick = demoPage.find('stick:joystick'), light = node => Math.max(...getComputedStyle(node).fill.match(/[\\d.]+/g).slice(0, 3).map(Number));
              const quarters = [...stick.querySelectorAll('.quarter')], corners = quarters.map(node => node.getAttribute('d').match(/-?[\\d.]+/g).map(Number)).map(n => [[n[0], n[1]], [n[7], n[8]], [n[9], n[10]], [n[16], n[17]]]);
              const apart = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1]);
              return {gaps: corners.flatMap(([, farEnd, nearEnd], i) => { const [farStart,,, nearStart] = corners[(i + 1) % 4]; return [apart(farEnd, farStart), apart(nearEnd, nearStart)]; }),
                over: stick.matches(':hover'), lights: quarters.map(node => light(node) - light(stick.querySelector('.well')))}""")
            assert seen['over'] != away and min(seen['lights']) >= 14, (controller, away, seen)
            assert max(seen['gaps']) - min(seen['gaps']) < .3 and min(seen['gaps']) > 2.5, (controller, seen)
    choose(browser, 'ibex', 'default')
    print("PASS: the lines between a stick's four keys are even, and stay when the mouse is over them", flush=True)


def slide(browser, target, way, stay):
    """A real mouse put down on a key of a pad and left there for a while before it goes on."""
    x, y = browser.at(target, *way)
    browser.actions([{'type': 'pointerMove', 'x': round(x), 'y': round(y), 'duration': 0}, {'type': 'pointerDown', 'button': 0}, {'type': 'pause', 'duration': stay},
                     {'type': 'pointerMove', 'x': round(x + way[0] * 50), 'y': round(y + way[1] * 50), 'duration': 60}, {'type': 'pointerUp', 'button': 0}])


def tapped(browser):
    return [e['detail'] for e in engine(browser, 'output', 'events') if e['kind'] in ('down', 'tap')]


REST = 160  # `pause` in hands.js: two fingers that lie still for longer, in milliseconds, begin another swipe.


def wheel(browser, target, way, times=1):
    """Two fingers moving that way, a few times on end. Returns how many swipes that was, by the browser's own clock.
    A Mac's page follows the fingers, so it is told to scroll the other way."""
    (x, y), mac = browser.js("""window.wheeled = [];
      window.wheeling ??= addEventListener('wheel', event => wheeled.push(event.timeStamp), {capture: true, passive: true}) ?? true;
      return [demoPage.at(arguments[0], .15, .3), navigator.platform.startsWith("Mac")]""", target)
    dx, dy = [n * (-60 if mac else 60) for n in way]
    for _ in range(times):
        browser.cdp('Input.dispatchMouseEvent', {'type': 'mouseWheel', 'x': x, 'y': y, 'deltaX': dx, 'deltaY': dy})
    browser.wait(lambda: browser.js('return wheeled.length') == times, 'the page is told of every movement')
    at = browser.js('return wheeled')
    return 1 + sum(after - before > REST for before, after in zip(at, at[1:]))


# Looks at the words that rise from the controls, at every frame. One from a bumper, a trigger or a pad covers nothing written.
RISING = """window.rising = {seen: 0, most: 0, wrong: new Set()};
  const look = () => {
    const svg = document.querySelector('.controller'), up = [...svg.querySelectorAll('.flights .sent')], said = up.map(node => demoPage.owner(node.sentBy.node) + node.says);
    rising.seen += up.length;
    if (new Set(said).size < said.length) rising.wrong.add(`twice at once: ${said}`);
    for (const node of up) {
      rising.most = Math.max(rising.most, node.times);
      if (!/bumper|trigger/.test(node.sentBy.node.dataset.control) && !node.sentBy.node.dataset.pad) continue;
      const a = node.getBoundingClientRect();
      for (const text of svg.querySelectorAll('text')) {
        const b = text.getBoundingClientRect();
        if (!text.closest('.flights') && text.textContent && b.width && a.x < b.right && b.x < a.right && a.y < b.bottom && b.y < a.bottom) rising.wrong.add(`${node.says} covers ${text.textContent}`);
      }
    }
    requestAnimationFrame(look);
  };
  look();"""


def layers(browser):
    """Every layer's button, and every gesture the page can show."""
    fresh(browser)
    bar = browser.js('return Object.fromEntries([...document.querySelectorAll("#chips > *")].map(kind => [kind.dataset.kind, [...kind.querySelectorAll("button[data-goal]")].map(node => node.dataset.goal)]))')
    assert bar == {'stateful': ['base', 'gyro', 'cursor', 'steering', 'gamepad', 'menu'],
                   'held': ['mod0', 'mod1', 'mod2', 'fn', 'thumb', 'temp', 'circle', 'arrow', 'mouse', 'middle']}, bar
    assert browser.js("return [...document.querySelectorAll('#chips em')].filter(el => el.checkVisibility()).map(el => el.textContent)") == ['Stateful Layers', 'Held Layers']
    for goal, label in {'menu': 'Menu', 'cursor': 'Gyro Cursor', 'thumb': 'Held Gyro', 'temp': 'Held Gyro Cursor'}.items():
        assert browser.text(f'layer:{goal}') == label
    for side, binding in [('left', 'Caps Lock'), ('right', 'Middle Click')]:
        slot = f'[data-center={side}]'
        assert browser.text(slot) == binding
        assert browser.js("return getComputedStyle(demoPage.find(arguments[0]),'::after').content", slot) == 'none'
        browser.click(slot)
        browser.wait(lambda: browser.text('#chips .center-binding') == binding, f'{binding} is active')
        browser.wait(lambda: side + ' pad' in browser.text('#routes'), 'the exit names the selected pad')
        browser.run('await demoPage.frames(30)')
        state = browser.js("""const pad = document.querySelector('#stage [data-pad="' + arguments[0] + '_trackpad"]');
          const text = pad.querySelector('.pad-keys text:last-of-type'), box = text.getBBox();
          return [text.textContent, box.x + box.width/2, box.y + box.height/2, pad.querySelector('.pad-map').dataset.capture]""", side)
        assert state[0] == binding and max(map(abs, state[1:3])) < 2 and state[3] == 'middle', state
        browser.click('layer:middle')
        browser.wait(lambda: browser.js("return !demoPage.find('.center-choices').inert"), 'release restores both choices')
    goals = sum(bar.values(), [])
    for goal in goals:
        fresh(browser)
        if goal == 'middle':
            browser.click('[data-center=right]')
        elif goal != 'base':
            browser.wait(lambda: browser.js('return !demoPage.find("layer:" + arguments[0]).disabled', goal), f'{goal} can be reached')
            browser.click(f'layer:{goal}')
        browser.wait(lambda: browser.js('return demoPage.find("layer:" + arguments[0]).getAttribute("aria-pressed")', goal) == 'true', f'{goal} is on')
        browser.run('await demoPage.frames(2); for (const motion of document.getAnimations()) motion.finish()')
        # A layer that is up is filled with the colour of its dot at any other time, and no other has a fill.
        odd = browser.js("""const tone = goal => { const dot = document.createElement('i'); dot.className = 'dot'; dot.dataset.tone = goal; document.body.append(dot); const colour = getComputedStyle(dot).backgroundColor; dot.remove(); return colour; };
          return [...document.querySelectorAll('#chips button:not(:hover)')].filter(node => {
            const {backgroundColor: fill, boxShadow} = getComputedStyle(node), colour = tone(node.dataset.goal);
            if (node.hasAttribute('data-under')) return getComputedStyle(node).color !== getComputedStyle(document.body).color || fill !== 'rgba(0, 0, 0, 0)' || !boxShadow.includes(colour) || !boxShadow.includes('0px 0px 0px 1.5px');
            return node.getAttribute('aria-pressed') === 'true' ? fill !== colour : fill !== 'rgba(0, 0, 0, 0)';
          }).map(node => node.dataset.goal)""")
        assert not odd, (goal, odd)
        # The gyro over a modifier is the top one of the two, and what is under it is outlined.
        under = browser.js("return [...document.querySelectorAll('#chips [data-under]')].map(node => [node.dataset.goal, getComputedStyle(node).boxShadow !== 'none'])")
        assert (['mod0', True] in under) == (goal in ('mod0', 'temp')) if goal in ('temp', 'base', 'mod1', 'fn') else True, (goal, under)
        assert engine(browser, 'error') is None
    fresh(browser)
    browser.js(RISING)
    # Drive the live renderer with the same input traces independently of Guide playback.
    for index, title in browser.js('''return [...document.querySelectorAll("#scenes [data-scene]")]
          .map(node => [Number(node.dataset.scene),node.textContent])'''):
        browser.js('keybindApp.play(arguments[0])', index)
        browser.wait(lambda: browser.js('return !JSON.parse(keybindApp.frame(performance.now(),0,0)).replaying'), f'{title} ends')
        state = browser.snapshot()
        assert state['error'] is None and state['stack'] == ['Base'], (title, state['stack'])
    seen, most, wrong = browser.js('return [rising.seen, rising.most, [...rising.wrong]]')
    assert seen and most > 5 and not wrong, f'{seen} words rose, repeated up to {most} times: {wrong}'
    print(f'PASS: {len(goals)} layers are reached by their own gestures, and every gesture on show plays out', flush=True)


def soon(browser, *acts):
    """Do these 30 ms after each other. Two taps are a double tap by the time between them, which must not be how long this
    machine takes for them."""
    browser.js('demoClock.begin()')
    try:
        for act in acts:
            act()
            browser.run('await demoPage.settle(30)')
    finally:
        browser.js('demoClock.end()')


def drag(browser, target, dx, dy, y=0, again=False):
    """Drag from the middle of something, or from the second touch of a double tap on it, and return how the drawing leans and
    what the card says while it is held."""
    x, y = browser.at(target, 0, y)
    acts = [lambda kind=kind: browser.mouse(kind, x, y) for kind in ('Pressed', 'Released', 'Pressed')]
    soon(browser, *acts) if again else acts[0]()
    for step in range(1, 7):
        browser.run('await demoPage.frames(1)')
        browser.mouse('Moved', x + dx * step / 6, y + dy * step / 6)
    browser.run('await demoPage.frames(2)')
    lean, axes = browser.js('return [document.querySelector(".body").style.transform, [...document.querySelectorAll("#motion li")].map(row => [...row.querySelectorAll("em, b, span")].map(node => node.textContent))]')
    browser.wait(lambda: browser.js('return [...document.querySelectorAll("#motion li > span")].every(node => node.textContent === "0°/s")'), 'a hand that holds still turns nothing')
    browser.mouse('Released', x + dx, y + dy)
    browser.wait(lambda: browser.js('return document.querySelector(".body").style.transform') == '', 'the drawing settles')
    browser.run('for (const motion of document.getAnimations()) motion.finish()')
    return lean, {axis: float(far.rstrip('°').replace('−', '-')) for axis, far, _ in axes}


def mode(browser, pointer):
    browser.click(f'[data-pointer={pointer}]')
    browser.wait(lambda: browser.js('return demoPage.find("#stage").dataset.pointer') == pointer, f'the pointer is to {pointer}')


TOUCHING = CLOCKED % '''
  const [target, x, y] = args, {find, at, point, settle, engine} = demoPage, node = find(target);
  demoPage.restart(); await settle(20);
  point('pointerdown', at(target, x, y)); await settle(400);
  const {held, surfaces, output} = engine();
  point('pointerup', at(target, x, y)); await settle(400);
  const after = engine();
  return {held: held.filter(control => !control.startsWith('switch/')), surfaces: Object.entries(surfaces).filter(([, {touching}]) => touching).map(([source, {position, click}]) => [source, position, click]),
    typed: output.text, left: after.held};
'''


def touching(browser):
    """To touch, a press anywhere on a stick or a pad rests a thumb there, and neither presses nor leans it. A
    button that a thumb presses does nothing, one under a finger still presses, and the sticks of an Edge do nothing. On a
    generic one nothing feels a touch, so there is only Click."""
    for controller, sticks, pads in (('ibex', ('joystick', 'right_joystick'), ('left_trackpad', 'right_trackpad')), ('neptune', ('joystick', 'right_joystick'), ('left_trackpad', 'right_trackpad')), ('dse', (), ('center_trackpad',))):
        if controller not in shown(browser):
            continue
        choose(browser, controller, 'default')
        mode(browser, 'touch')
        feels = browser.js('return [...document.querySelectorAll("[data-feels]")].map(node => node.dataset.stick ?? node.dataset.pad)')
        assert feels == [*sticks, *pads], (controller, feels)
        for source in ('joystick', 'right_joystick'):
            for x in (0, .8):
                seen = browser.run(TOUCHING, f'stick:{source}', x, 0)
                rests = {'held': [f'{source}/touch'], 'surfaces': [[source, [0, 0], False]]} if sticks else {'held': [], 'surfaces': []}
                assert seen == {**rests, 'typed': '', 'left': []}, (controller, source, x, seen)
        for source in pads:
            seen = browser.run(TOUCHING, f'map:{source}', 0, 1)
            [[where, (_, y), click]] = seen['surfaces']
            assert (where, click, seen['typed'], seen['left']) == (source, False, '', []) and y > .2, (controller, source, seen)
        # What a thumb presses stands back, and none of it lights up under the mouse. What a finger presses is as ever.
        idle = browser.js('return [...document.querySelectorAll(".control[data-idle]:not(.click)")].map(node => node.dataset.control)')
        assert idle and not any(re.search('bumper|trigger|_back_', control) for control in idle), (controller, idle)
        for control in idle:
            seen = browser.run(TOUCHING, f'control:{control}', 0, 0)
            assert (seen['held'], seen['typed']) == ([], ''), (controller, control, seen)
        for control, lit in ((idle[0], False), ('switch/left_bumper', True)):
            paint = 'return getComputedStyle(demoPage.find(arguments[0]).querySelector(".face")).fill'
            browser.mouse('Moved', 2, 2)
            before = browser.js(paint, f'control:{control}')
            browser.cdp('Input.dispatchMouseEvent', dict(zip(('type', 'x', 'y'), ('mouseMoved', *browser.at(f'control:{control}')))))
            browser.run('await new Promise(done => setTimeout(done, 200))')
            assert (browser.js(paint, f'control:{control}') != before) == lit, (controller, control, 'lights up' if lit else 'stays')
        seen = browser.run(TOUCHING, 'control:right_trigger/edge', 0, 0)
        assert 'right_trigger/edge' in seen['held'], (controller, seen)
    if 'generic' in shown(browser):
        choose(browser, 'generic', 'default')
        assert browser.js('return demoPage.find("[data-pointer=touch]").disabled && demoPage.find("#stage").dataset.pointer') == 'click', 'there is only Click where nothing feels a touch'
        assert 'touch' in browser.text('.left-over').lower(), 'and the page says why'
        choose(browser, 'ibex', 'default')
        assert browser.js('return demoPage.find("#stage").dataset.pointer') == 'touch', 'Touch is back with a controller that feels one'
    choose(browser, 'ibex', 'default')
    fresh(browser)
    for target in ('stick:joystick', 'control:joystick/click'):
        # Two separate single touches. A fast browser can otherwise trigger Held Gyro on the second drag.
        browser.wait(lambda: not engine(browser, 'countdowns'), 'previous touch window closed')
        lean, axes = drag(browser, target, 60, 0, y=.7 if target.startswith('stick') else 0)
        assert lean == '' and not any(axes.values()), ('a stick that is only touched, with the gyro off, turns nothing', lean, axes)
    assert tapped(browser) == [] and engine(browser, 'held') == [], 'and leans nothing'
    browser.js('demoPage.find("stick:joystick").focus()')
    browser.keys('\ue014')
    browser.run('await demoPage.frames(3)')
    assert tapped(browser) == [], 'nor does an arrow key'
    browser.click('pad:left_trackpad', button=2, x=.1, y=.2)
    browser.wait(lambda: engine(browser, 'surfaces', 'left_trackpad', 'touching') and not engine(browser, 'surfaces', 'left_trackpad', 'click'), 'a right-click leaves a thumb on a pad')
    mode(browser, 'click')
    browser.click('pad:left_trackpad', x=-.9, y=.9)
    browser.wait(lambda: not engine(browser, 'surfaces', 'left_trackpad', 'touching'), 'and a click lifts it as well')
    browser.click('control:right_joystick/click')
    browser.wait(lambda: engine(browser, 'output', 'text') == 'e', 'to click, the middle of a stick is R3')
    browser.click('stick:joystick', button=2, x=.8)
    browser.wait(lambda: engine(browser, 'output', 'down') == ['D'], 'and its ring leans it')
    fresh(browser)
    print('PASS: to touch, sticks and pads only feel a thumb, on each controller that has them, and nothing is pressed or leaned', flush=True)


CLICKING = CLOCKED % """
  const [target, x, y] = args, {at, point, settle, find, engine} = demoPage, seen = new Set();
  const note = () => { for (const row of document.querySelectorAll('#stack li')) seen.add(row.textContent); engine().held.filter(id => id.endsWith('touch')).forEach(id => seen.add(id)); };
  find('#reset').click(); demoPage.speed(1); await settle(20);
  // Quicker than a double tap has to be, and then as long as its window is open.
  for (const wait of [60, 60, 900]) {
    point('pointerdown', at(target, x, y));
    for (let i = 0; i < 4; i++) { await settle(16); note(); }
    point('pointerup', at(target, x, y));
    for (let left = wait; left > 0; left -= 30) { await settle(30); note(); }
  }
  return [[...seen], engine().stack.length, find('#log').textContent];
"""


def clicking(browser):
    """To click is no touch: whatever is clicked or leaned on a stick or a pad, and however fast, the layout feels no thumb.
    No layer that a touch brings is ever on the list, and none is left when it is over."""
    count = 0
    for controller in shown(browser):
        choose(browser, controller, 'default')
        mode(browser, 'click')
        targets = [(f'control:{stick}/click', 0, 0) for stick in ('joystick', 'right_joystick')] + [(f'stick:{stick}', *way) for stick in ('joystick', 'right_joystick') for way in ((.8, 0), (0, -.8))]
        targets += [(f'map:{pad}', *way) for pad in browser.js('return [...document.querySelectorAll("[data-pad]")].map(node => node.dataset.pad)') for way in ((0, 0), *WAYS.values())]
        for target in targets:
            seen, left, told = browser.run(CLICKING, *target)
            felt = [layer for layer in seen if layer.endswith('touch') or re.match(r'(Entry Point|Tap Cover|Double Tap)', layer)]
            assert not felt and left == 1 and 'touching' not in told, (controller, target, seen, left, told)
            count += 1
    choose(browser, 'ibex', 'default')
    fresh(browser)
    print(f'PASS: {count} places on sticks and pads, clicked fast on each controller, are never felt as a touch', flush=True)


RESTING = CLOCKED % """
  const [goal, source] = args, {at, point, settle, find} = demoPage, on = () => find('#gyro-state').hasAttribute('data-on');
  const begin = async () => { demoPage.restart(); await settle(20); if (goal !== 'base') {
    find(`layer:${goal}`).click();
    // Paint the new layer before advancing through the brief period that preserves labels across a tap.
    await settle(1200); await settle(300);
  } };
  const words = () => demoPage.words().filter(word => word.owner === `stick:${source}` && word.kind.includes('felt')).map(word => word.text);
  const tap = async wait => { point('pointerdown', at(`stick:${source}`)); await settle(80); const now = on(); point('pointerup', at(`stick:${source}`)); await settle(wait); return now; };
  await begin();
  const [before, said] = [on(), words()], once = await tap(100), twice = await tap(200), held = words();
  return {before, said, once, twice, held};
"""


def resting(browser):
    """What a stick says that touching it does, under what clicking it does: how to have the gyro on, and how to end that. It is
    done as it says on each layer. The sticks of an Edge feel nothing, and say nothing of it."""
    seen = {}
    for controller in ('ibex', 'neptune'):
        choose(browser, controller, 'default')
        mode(browser, 'touch')
        for goal in ('base', 'mod0', 'mod1', 'mod2', 'fn', 'gyro', 'cursor', 'steering', 'gamepad', 'menu'):
            for source in ('joystick', 'right_joystick'):
                does = browser.run(RESTING, goal, source)
                said, was = tuple(does['said']), does['before']
                brings = {('double tap', 'Gyro'): (False, True), ('touch', 'Gyro'): (True, True), (): (was, was)}[said]
                assert (does['once'], does['twice']) == brings or not said and not (does['once'] or does['twice']) > was, (controller, goal, source, does)
                seen.setdefault(said, []).append(goal)
                if goal == 'base':
                    assert does['held'] == ['tap to stop', 'Gyro'], (controller, source, does)
    assert ('double tap', 'Gyro') in seen and () in seen, seen
    choose(browser, 'dse', 'default')
    mode(browser, 'touch')
    assert [browser.run(RESTING, 'base', source)['said'] for source in ('joystick', 'right_joystick')] == [[], []], 'the Edge'
    choose(browser, 'ibex', 'default')
    under = browser.run('''const {find, at, owner, frames} = demoPage, there = at('stick:joystick');
      find('[data-pointer=click]').click();
      await frames(1);
      return owner(document.elementFromPoint(...there));''')
    assert under == 'control:joystick/click', ('L3 can be pressed as soon as the pointer clicks again', under)
    fresh(browser)
    print(f'PASS: to touch, a stick says how it has the gyro on, and does as it says: {({" ".join(k) or "nothing": len(v) for k, v in seen.items()})}', flush=True)


DOUBLE_TAP = CLOCKED % """
  const [target, scale, gap] = args, {at, point, settle, find, engine} = demoPage;
  demoPage.restart(scale); await settle(20);
  for (const wait of [gap, 300]) { point('pointerdown', at(target)); await settle(80 * scale); point('pointerup', at(target)); await settle(wait * scale); }
  return [find('#gyro-state').textContent, engine().held];
"""


def aiming(browser):
    """A double tap on a stick has the gyro on and leaves the thumb there, at any speed. Then the drawing aims, by its body,
    and face buttons press only in Click. The next tap lifts the thumb. So does the end of a drag that began on the stick."""
    for controller in ('ibex', 'neptune'):
        choose(browser, controller, 'default')
        mode(browser, 'touch')
        for source, side in (('joystick', 'left'), ('right_joystick', 'right')):
            for scale in (1, 8):
                assert browser.run(DOUBLE_TAP, f'stick:{source}', scale, 100) == [f'Held Gyro · {side}', [f'{source}/touch']], (controller, source, scale)
            assert browser.run(DOUBLE_TAP, f'stick:{source}', 1, 700) == ['Gyro · off', []], (controller, source, 'two single taps')
    choose(browser, 'ibex', 'default')
    browser.run(DOUBLE_TAP, 'stick:right_joystick', 1, 100)
    assert browser.text('#gyro-text') == 'Drag the body to aim', browser.text('#gyro-text')
    drag(browser, '.controller', 90, 0, y=.24)
    x, y = engine(browser, 'output', 'pointer')
    assert x > 0 and abs(y) < 1e-6 and browser.text('#gyro-state') == 'Held Gyro · right', ('right is right, and the thumb is still there', x, y)
    browser.click(A)
    assert engine(browser, 'output', 'text') == '', 'a thumb cannot press A in Touch'
    mode(browser, 'click')
    browser.click(A)
    browser.wait(lambda: engine(browser, 'output', 'text') == 'f', 'A presses again in Click')
    drag(browser, '.controller', 90, 0, y=.24)
    assert engine(browser, 'output', 'pointer')[0] > x, 'it aims to click as well'
    mode(browser, 'touch')
    browser.click('stick:right_joystick')
    browser.wait(lambda: engine(browser, 'held') == [] and browser.text('#gyro-state') == 'Gyro · off', 'the next tap lifts the thumb')
    fresh(browser)
    lean, axes = drag(browser, 'stick:right_joystick', 90, 0, again=True)
    assert 'rotate' in lean and axes['Yaw'] > 10 and engine(browser, 'output', 'pointer')[0] > 0 and engine(browser, 'held') == [], ('a second touch that is held and dragged aims until it ends', lean, axes)
    fresh(browser)
    browser.js('demoPage.find("stick:right_joystick").focus()')
    soon(browser, *[lambda: browser.keys(' ')] * 2)
    browser.wait(lambda: browser.text('#gyro-state') == 'Held Gyro · right', 'Space twice does it as well')
    mode(browser, 'click')
    fresh(browser)
    print('PASS: a double tap on a stick has the gyro on and leaves the thumb there, at two speeds, and a drag of the controller then aims', flush=True)


def tilt(browser):
    """Only an active gyro accepts simulated motion."""
    choose(browser, 'ibex', 'default')
    fresh(browser)
    for pointer in ('click', 'touch'):
        mode(browser, pointer)
        lean, axes = drag(browser, '.controller', 90, -40, y=.24)
        assert not lean and axes == {'Yaw': 0., 'Pitch': 0., 'Roll': 0.}, ('the body stays still while the gyro is off', lean, axes)
        assert browser.js('return demoPage.find("#motion").hasAttribute("data-off")') and browser.text('#gyro-state') == 'Gyro · off', 'the card says so'
    assert engine(browser, 'output', 'pointer') == [0, 0], 'Base has no gyro without a thumb on a stick'
    browser.click('layer:cursor')
    browser.wait(lambda: engine(browser, 'mode') == 'Gyro Cursor', 'Gyro Cursor')
    browser.wait(lambda: browser.text('#gyro-text') == 'Double tap a stick, or hold it, to aim', 'it says what the gyro waits for')
    browser.run('for (let i = 0; i < 2; i++) await demoPage.press("stick:right_joystick");')
    browser.wait(lambda: browser.text('#gyro-state') == 'Held Gyro · right', 'a double tap opens it here too')
    lean, axes = drag(browser, '.controller', 120, 0, y=.24)
    assert 'rotate' in lean and axes == {'Yaw': 18., 'Pitch': 0., 'Roll': 0.} and not browser.js('return demoPage.find("#motion").hasAttribute("data-off")'), ('with the gyro on the card reads it', lean, axes)
    state = browser.snapshot()
    assert state['output']['pointer'][0] > 0 and abs(state['output']['pointer'][1]) < 1e-6, ('right is right', state['output']['pointer'])
    ticks = state['gyro']['motion']['ticks']
    assert ticks > 0 and browser.text('#gyro-threshold') == '5', (browser.text('#gyro-threshold'), state['gyro'])
    browser.wait(lambda: browser.js('return demoAudio.events.some(e => e.frequency === 720)'), 'a tick is heard for a step')
    count = browser.js('return demoAudio.events.length')
    drag(browser, '.controller', 0, 60, y=.24)
    after = browser.snapshot()['output']['pointer']
    assert after[1] > state['output']['pointer'][1], ('down is down', after)
    browser.wait(lambda: browser.js('return demoAudio.events.length') > count, 'sound stays enabled')
    browser.js('demoPage.find("#motion").focus()')
    browser.keys('\ue014')
    browser.wait(lambda: engine(browser, 'output', 'pointer')[0] > after[0], 'the arrow keys tilt it as well')
    browser.click('stick:right_joystick')
    browser.wait(lambda: browser.text('#gyro-state') == 'Gyro · off', 'the next tap closes it')
    mode(browser, 'click')
    fresh(browser)
    print('PASS: dragging its body tilts the controller only with the gyro on, and each step ticks', flush=True)


GOALS = {'base': 'Base', 'mod0': 'Base + mod0', 'mod1': 'Base + mod1', 'mod2': 'Base + mod2', 'gamepad': 'Gamepad', 'steering': 'Steering', 'menu': 'Menu'}


def table(browser):
    return browser.js('return Object.fromEntries([...document.querySelectorAll("#lookup tr")].map(row => [row.dataset.tone, row.lastChild.textContent]))')


def lookup(browser):
    """The table of one control on every layer, against the truth, and that reading it never moves the page."""
    browser.size(1440, 800)
    for layout in DEFAULTS:
        choose(browser, layout['controller'], 'default')
        browser.wait(lambda: '…' not in table(browser).values(), 'every layer has been read')
        states = {s['state']: s for s in layout['states']}
        for control in ('button_diamond/button_a', 'button_diamond/button_y', 'dpad/dpad_west', 'switch/button_back_left'):
            browser.js('demoPage.find(arguments[0]).dispatchEvent(new PointerEvent("pointerover", {bubbles: true}))', f'control:{control}')
            browser.run('await demoPage.frames(2)')
            shown = table(browser)
            for goal, state in GOALS.items():
                want = states[state]['buttons'][control].get('tap')
                # Those four have short names everywhere; the table spells a few of them out.
                assert name(want) in (shown[goal], {'Left Shift': 'Shift', 'Left Ctrl': 'Ctrl', 'Backspace': 'Bksp', 'Escape': 'Esc'}.get(shown[goal])), (layout['controller'], control, goal, want, shown[goal])
        moved = browser.run('''
          const card = document.querySelector('.lookup'), below = document.querySelector('#keyboard'), top = below.getBoundingClientRect().y, wrong = [];
          const look = async what => {
            await demoPage.frames(1);
            if (card.scrollHeight > card.clientHeight + 1) wrong.push(`${what} needs ${card.scrollHeight} px`);
            if (Math.abs(below.getBoundingClientRect().y - top) > .5) wrong.push(`${what} moves the page`);
          };
          for (const node of document.querySelectorAll('[data-control],[data-stick],[data-pad],[data-map]')) {
            node.dispatchEvent(new PointerEvent('pointerover', {bubbles: true}));
            await look(node.getAttribute('aria-label'));
          }
          for (const node of document.querySelectorAll('[data-key]')) { node.dispatchEvent(new MouseEvent('click')); await look(node.dataset.key); }
          return wrong;''')
        assert not moved, moved
    choose(browser, 'ibex', 'default')
    browser.click('key:T')
    browser.run('await demoPage.frames(2)')
    assert browser.text('#lookup-title') == 'Ways to press T' and table(browser)['mod0'] == 'Y', table(browser)
    print('PASS: a control on every layer reads as the simulator does it, and looking never moves the page', flush=True)


def manual_mode(browser, expected):
    state = browser.js("""const {find} = demoPage;
        return [find('#stage').dataset.pointer, find('#pointer').checkVisibility(),
          [...document.querySelectorAll('#pointer button')].map(node => node.dataset.pointer),
          find('#pointer [aria-pressed=true]').dataset.pointer, !!document.querySelector('#automatic:not([hidden])')];""")
    assert state == [expected, True, ['click', 'touch'], expected, False], state


def automatic_mode(browser):
    """Real reports supply touch and pressure separately. A pointer cannot preview over that thumb."""
    browser.wait(lambda: browser.js("""return demoPage.find('#stage').dataset.pointer === 'both'
        && demoPage.find('#automatic').checkVisibility() && !demoPage.find('#pointer').checkVisibility()"""), 'automatic Both')
    shots = browser.run(CLOCKED % """
        const {find, settle, point, at} = demoPage, id = 'pad:right_trackpad', node = find(id);
        const maps = [find('pad:left_trackpad'), node].map(p => p.querySelector('.pad-map'));
        point('pointermove', at(id,0,0), 0, {buttons:0,target:node});
        const shots = [];
        const read = map => {
          const center = map.querySelector('.pad-keys text:last-child');
          return [map.dataset.hit, +map.querySelector('.pad-keys rect').getAttribute('width'),
            map.querySelector('.pad-contact').getAttribute('opacity'), map.dataset.capture,
            map.hasAttribute('data-press'), map.hasAttribute('data-clear'), center.textContent, +center.getAttribute('x')];
        };
        for (const [bits,x,wait] of [[0,0,20],[34,.735,60],[34,.735,150],[34,.91,400],
                                      [38,.91,40],[38,.735,40],[0,0,600]]) {
          // Both thumbs touch, only the right moves fast, then pressure wins over motion.
          fakeHid.device.frame(bits*0x100000, {19:12000,25:Math.round(x*32767)});
          await settle(wait);
          await new Promise(done => setTimeout(done, 370));
          shots.push(maps.map(read));
        }
        return shots;
    """)
    left, right = zip(*shots)
    rest, landed, middle, moving, pressed, moved, lifted = right
    assert rest == lifted and rest[1:5] == [66.42, '0', None, False], shots
    assert landed[:5] == ['4', 66.42, '1', None, False], shots
    assert middle[0] == '4' and middle[1] > 120 and middle[2:] == ['1', None, False, False, 'Middle Click', 0], shots
    assert moving[0] == '-1' and moving[2:6] == ['1', None, False, True], shots
    assert all(shot[1] > 120 and shot[5:] == [False, 'Caps Lock', 0] for shot in left[2:6]), shots
    assert pressed[3:6] == moved[3:6] == ['edge', True, False] and pressed[1] > 120, shots
    # The same contact without pressure can start a wheel. Inspect the real report path,
    # including the idle rim and both targets between the two touches.
    states = browser.run(CLOCKED % """
        const pad = demoPage.find('pad:right_trackpad'), map = pad.querySelector('.pad-map');
        const states = [];
        for (const [bits, y] of [[0x200000,0],[0,0],[0x200000,27500],[0x200000,0],[0,0]]) {
          fakeHid.device.frame(bits, {27:y});
          await demoPage.settle(40);
          states.push([map.hasAttribute('data-window'), map.hasAttribute('data-scroll'),
            map.querySelector('.pad-contact').getAttribute('opacity'),
            getComputedStyle(map.querySelector('.pad-border')).strokeDasharray === 'none']);
        }
        return states;
    """)
    assert states[:4] == [[False, False, '1', False], [True, False, '0', True],
                          [False, True, '1', True], [False, True, '1', True]], states
    browser.wait(lambda: browser.js('''const map = demoPage.find("pad:right_trackpad").querySelector(".pad-map");
        return !map.hasAttribute("data-scroll") && !map.hasAttribute("data-window") &&
          getComputedStyle(map.querySelector(".pad-border")).strokeDasharray !== "none"'''), 'idle rim restored')
    print('PASS: Both previews each pad independently and follows motion, pressure, scroll entry and lift', flush=True)


def hardware(browser):
    """A controller over WebHID: reports in, the layout's answer out. A real hand plays at full speed."""
    manual_mode(browser, 'click')
    mode(browser, 'touch')
    assert browser.text('#speed-now') == '1/8×', 'the drawn controller starts slow'
    browser.click('#connection')
    browser.click('#connect')
    browser.wait(lambda: browser.text('#connection') == 'Disconnect', 'the controller is connected')
    browser.wait(lambda: browser.text('#speed-now') == '1×', 'full speed for a real hand')
    automatic_mode(browser)
    # Two reports in one task must both reach the layout.
    browser.js('fakeHid.device.frame(1); fakeHid.device.frame(0)')
    browser.wait(lambda: engine(browser, 'output', 'text') == 'f', 'a press and a release in one task')
    browser.js('fakeHid.device.frame(1)')
    browser.wait(lambda: browser.js('return demoPage.find(arguments[0]).hasAttribute("data-held")', A), 'the drawing shows what the hand holds')
    browser.js('fakeHid.device.frame(0)')
    # A real stick never rests in its exact middle, and its words must go with the layer all the same.
    sticks = """return ['joystick', 'right_joystick'].map(name => [...demoPage.find(`stick:${name}`).querySelectorAll(':scope > .way')].map(node => node.textContent).join(''))"""
    drift = {'9': 120, '11': -200, '13': 90, '15': 60}
    for buttons, words in ((0, ['WDSA', 'Mouse']), (0x4000, ['\\]/[', ";.',"]), (0, ['WDSA', 'Mouse'])):
        browser.js('fakeHid.device.frame(arguments[0], arguments[1])', buttons, drift)
        browser.wait(lambda: browser.js(sticks) == words, f'sticks a hair off their middle say {words}, not {browser.js(sticks)}')
    # Its gyro says how it is turned in every layer. The drawing goes with it only where the layout has the gyro on.
    lean = 'return document.querySelector(".body").style.transform'
    turn = lambda touches, at: browser.js('fakeHid.device.frame(arguments[0], {31: arguments[1], 43: 16384})', touches, at)
    pose = lambda: engine(browser, 'gyro', 'motion', 'pose')
    turn(0, 1000)
    browser.wait(lambda: any(pose()), 'it is turned')
    for at in range(1500, 4000, 500):
        turn(0, at)
        browser.run('await demoPage.frames(2)')
        assert browser.js(lean) == '', ('in Base the drawing lies still', at, browser.js(lean))
    # Tap and rest on the left stick, and with that thumb still there on the right one.
    left, right = 0x1000000, 0x100000
    feel = 'for (const touches of args) { fakeHid.device.frame(touches); await new Promise(done => setTimeout(done, 40)); }'
    for touches, badge in (((left, 0, left), 'left'), ((left | right, left, left | right), 'left + right'), ((right,), 'right'), ((0,), None)):
        browser.run(feel, *touches)
        browser.wait(lambda: browser.text('#gyro-state') == (f'Held Gyro · {badge}' if badge else 'Gyro · off'), f'its thumbs have it on: {badge}, not {browser.text("#gyro-state")}')
    browser.js('for (const buttons of [0x4000, 0x4020, 0x4000, 0, 0x100000]) fakeHid.device.frame(buttons)')
    browser.wait(lambda: engine(browser, 'mode') == 'Gyro Cursor', 'Select and R3 bring Gyro Cursor')
    turn(0x100000, 1000)
    browser.wait(lambda: engine(browser, 'gyro', 'motion', 'ticks') > 0, 'its gyro moves the pointer')
    browser.wait(lambda: 'rotate' in browser.js(lean), 'the drawing turns with the one in the hand')
    browser.wait(lambda: browser.js(lean) == '', 'and however that is held then, the drawing comes back to rest')
    turn(0x100000, 2000)
    browser.wait(lambda: 'rotate' in browser.js(lean), 'it turns again')
    browser.js("""clearInterval(fakeHid.device.timer); fakeHid.at = 2000;
      fakeHid.device.timer = setInterval(() => fakeHid.device.frame(0, {31: fakeHid.at = (fakeHid.at + 200) % 32000, 43: 16384}), 8)""")
    browser.wait(lambda: browser.text('#gyro-state') == 'Gyro · off', 'the thumb lifts')
    browser.wait(lambda: browser.js(lean) == '', 'and the drawing lies down, though the hand goes on turning')
    before = pose()
    browser.run('await demoPage.frames(10)')
    assert pose() != before and browser.js(lean) == '', ('and stays there', before, pose(), browser.js(lean))
    browser.click('#connection')
    browser.wait(lambda: browser.text('#connection') == 'Connect', 'it is disconnected')
    browser.wait(lambda: engine(browser, 'output', 'down') == [] and held(browser) == [], 'nothing stays held')
    browser.wait(lambda: browser.text('#speed-now') == '1/8×', 'and the drawn one is slow again')
    manual_mode(browser, 'touch')
    print('PASS: a controller over WebHID plays the layout, restores Touch and leaves nothing held', flush=True)


def pad_alignment(browser):
    """Compare the drawn cross, glyphs and expanded seams to the physical surface, in its own axes."""
    for width, height, mobile in ((1440, 900, False), (390, 844, True)):
        browser.size(width, height, mobile)
        for controller in ('ibex', 'neptune'):
            choose(browser, controller, 'default')
            fresh(browser)
            mode(browser, 'click')
            result = browser.run("""
                const {find, point, at} = demoPage;
                const names = ['pad:left_trackpad', 'pad:right_trackpad'];
                const wait = () => new Promise(resolve => setTimeout(resolve, 390));
                const samples = names.map(name => {
                  const pad = find(name), face = pad.querySelector('.ground'), keys = pad.querySelector('.pad-keys');
                  const radius = face.getBBox().width / 2;
                  const local = (node, x, y) => new DOMPoint(x,y).matrixTransform(node.getScreenCTM())
                    .matrixTransform(face.getScreenCTM().inverse());
                  const check = () => {
                    const {x,y} = local(keys,0,0);
                    const up = local(keys,0,-100);
                    const hub = keys.querySelector('rect').getBBox();
                    const errors = [x,y,up.x,up.y+radius,hub.x+hub.width/2,hub.y+hub.height/2];
                    for (const [i,word] of [...keys.querySelectorAll('text')].entries()) {
                      const box = word.getBBox();
                      const p = local(word,box.x+box.width/2,box.y+box.height/2);
                      if (i !== 4) errors.push(i%2 ? p.y : p.x);
                      else errors.push(p.x,p.y);
                    }
                    return Math.max(...errors.map(Math.abs));
                  };
                  return {name,pad,face,keys,check};
                });
                await wait();
                const rest = samples.map(p=>p.check());
                const geometry = samples.map(({keys,pad}) => {
                  const hub = keys.querySelector('rect').getBBox();
                  const arm = keys.querySelector('path').getBBox();
                  const labels = [...keys.querySelectorAll('text')];
                  const spacing = [0,2].map(i => (arm.width-labels[i].getComputedTextLength())/2);
                  return {hub:hub.width, tip:-arm.y, spacing,
                    rim:[...pad.querySelectorAll('.pad-caption text')].map(t=>t.textContent)};
                });
                const corners = [];
                for (const {name,pad,face,keys,check} of samples) {
                  point('pointermove',at(name,.73,0),0,{target:pad,buttons:0});
                  await wait();
                  const arm = keys.querySelector('path'), path = face.getTotalLength();
                  const edge = Array.from({length:1201},(_,i)=>face.getPointAtLength(i*path/1200));
                  const outer = Math.max(...edge.map(p=>Math.hypot(p.x,p.y)));
                  const reach = Math.max(...Array.from({length:601},(_,i)=>{
                    const p = arm.getPointAtLength(i*arm.getTotalLength()/600);
                    const q = new DOMPoint(p.x,p.y).matrixTransform(arm.getScreenCTM())
                      .matrixTransform(face.getScreenCTM().inverse());
                    return Math.hypot(q.x,q.y);
                  }));
                  corners.push([Math.abs(outer-reach),check()]);
                  point('pointerleave',at(name,0,0),0,{target:pad,buttons:0});
                }
                return {rest,corners,geometry};
            """)
            left, right = result['geometry']
            for pad in (left, right):
                assert abs(pad['hub'] - 66.42) < .01 and pad['tip'] == 82, (controller, width, pad)
            assert right['rim'] == ['Mouse'], (controller, width, right)
            assert min(right['spacing']) >= 8.9, (controller, width, right)
            assert left['rim'] == ['Tab', 'Enter', 'Backspace', 'Escape'], (controller, width, left)
            assert max(result['rest']) < 2, (controller, width, result)
            for gap, error in result['corners']:
                assert gap < .35 and error < 2, (controller, width, result)
    browser.size(1440, 900, False)
    print('PASS: centered D-pads, label padding, text axes and expanded corners match both pads on desktop and phone', flush=True)



def pad_lesson(browser):
    """A real layout in isolation and the same two layers in each paused example."""
    assert browser.js("return document.querySelector('#chips [data-goal=middle]').textContent") == 'Center Click'
    browser.js("location.hash='trackpads'")
    browser.wait(lambda: browser.js("return document.querySelector('#pad-lesson').checkVisibility()"), 'pad lesson')
    assert browser.js("return [...document.querySelectorAll('.mapping strong')].map(n=>n.textContent)") == [
        'Center Click', 'Caps Lock', 'Middle Click']
    assert browser.js("""return [...document.fonts].some(f=>f.family.includes('Playground Arrows') && f.status==='loaded')""")

    def seek(ms):
        return browser.js("""
            const el = key => document.getElementById('lesson-' + key);
            const bar = el('bar');
            if (arguments[0] != null) {
                bar.value = arguments[0];
                bar.dispatchEvent(new Event('input'));
            }
            return ['layer','output'].map(n=>el(n).textContent);
        """, ms)

    def topic(key):
        browser.js("document.querySelector('[data-topic='+arguments[0]+']').click()", key)
        assert seek(None)[0] == 'None', key

    for side, key, edge in [('left','Caps Lock','Arrow Keys'), ('right','Middle Click','Mouse Buttons')]:
        browser.js("document.querySelector('[data-path='+arguments[0]+']').click()", 'right-pad' if side=='right' else 'trackpads')
        for which in ('center', 'overlap', 'edge'):
            topic(which)
            expected = edge if which == 'edge' else 'Center Click'
            if which == 'center':
                browser.js("document.querySelector('#lesson-play').click()")
                browser.wait(lambda: seek(None)[0] == expected, expected)
                browser.js("document.querySelector('#lesson-play').click()")
            assert seek(1380) == [expected, ('→' if side == 'left' else 'Forward') if which == 'edge' else key]
            if which == 'edge':
                assert seek(2450) == [expected, 'Neutral']
            assert seek(3500) == [expected, ('←' if side == 'left' else 'Back') if which == 'edge' else key]
            assert seek(4100) == [expected, 'None']
            assert seek(5000) == ['None', 'None']
            browser.js("document.querySelector('#lesson-play').click();document.querySelector('#lesson-reset').click()")
        topic('intent')
        assert seek(3100) == ['Center Click',key]
        browser.js("document.querySelector('#lesson-extra button:last-child').click()")
        seek(2600)
        assert browser.js("return !!document.querySelector('#lesson-diagram [data-clear]')")
    topic('mouse')
    assert seek(2100) == ['None','Mouse']
    topic('scroll')
    seek(1100)
    assert browser.js("return !!document.querySelector('#lesson-diagram [data-window]')")
    for i in (0, 1, 2):
        browser.js("document.querySelector('#lesson-extra').children[arguments[0]].click()", i)
        assert seek(3400) == (['Circular Scroll','Scroll ↓'] if i != 2 else ['None','Mouse'])
        if i != 2:
            assert seek(5700) == ['Circular Scroll','Scroll ↑']
        assert seek(6800) == ['None','None']
    browser.js("document.querySelector('[data-path=trackpads]').click()")
    topic('swipe')
    for i, name in enumerate(('Tab','Enter','Backspace','Escape')):
        browser.js("document.querySelector('#lesson-extra').children[arguments[0]].click()", i)
        assert seek(1500) == seek(3900) == ['None',name]
    for width in (320,390,768,1300):
        browser.size(width,844,width < 500)
        assert browser.js("""return document.body.scrollWidth <= innerWidth &&
            [...document.querySelectorAll('#pad-lesson button')].every(b=>b.scrollWidth <= b.clientWidth+1)"""), width
    browser.size(390,844,True)
    topic('overlap')
    browser.run("document.querySelector('#lesson-diagram').scrollIntoView({block:'center'}); await demoPage.frames(2)")
    def at(x, y):
        return browser.js("""const point = new DOMPoint(...arguments).matrixTransform(
            document.querySelector('#lesson-diagram > g').getScreenCTM());
            return [point.x,point.y]""", x, y)
    browser.fingers('touchStart', at(73.5,0))
    browser.wait(lambda: seek(None) == ['Center Click','Caps Lock'], 'direct overlap')
    browser.fingers('touchMove', at(90,0))
    assert seek(None) == ['Center Click','Caps Lock']
    browser.fingers('touchEnd')
    browser.wait(lambda: seek(None) == ['None','None'], 'direct lift')
    browser.js("document.querySelector('[data-path=right-pad]').click()")
    topic('edge')
    browser.fingers('touchStart', at(91,0))
    browser.wait(lambda: seek(None) == ['Mouse Buttons','Forward'], 'stationary outer press')
    browser.fingers('touchMove', at(0,0))
    browser.wait(lambda: seek(None) == ['Mouse Buttons','Neutral'], 'cross the center')
    browser.fingers('touchMove', at(-91,0))
    browser.wait(lambda: seek(None) == ['Mouse Buttons','Back'], 'outer press stays locked')
    browser.fingers('touchEnd')
    browser.wait(lambda: seek(None) == ['None','None'], 'release the edge')
    topic('intent')
    browser.fingers('touchStart', at(0,0))
    browser.wait(lambda: browser.js("return document.querySelector('#lesson-diagram .pad-keys rect').getAttribute('width') > 120"), 'rest expands click preview')
    browser.fingers('touchEnd')
    assert not browser.js("return !!document.querySelector('#pad-lesson [data-pad]')")
    assert browser.snapshot()['stack'] == ['Base']
    browser.size(1440,900,False)
    for controller in shown(browser, 'dse', 'generic', 'neptune', 'ibex'):
        choose(browser, controller, 'default')
        has_pads = controller in ('ibex','neptune')
        if controller != 'generic':
            browser.js("location.hash='trackpads'")
            browser.wait(lambda: browser.js("return demoPage.find('#trackpads').checkVisibility()"), 'available pads')
        assert browser.js("return document.querySelector('#pad-lesson').checkVisibility()") == has_pads
        assert browser.js("return !!document.querySelector('#lesson-list [data-topic=trackpads]')") == (controller != 'generic')
    print('PASS: Trackpads lessons, Center Click mapping, timing, direct input and mobile fit', flush=True)



def pad_views(browser):
    """Changing the view must not manufacture a press, swipe, timer or release."""
    browser.size(1440, 900)
    choose(browser, 'ibex', 'default')
    fresh(browser)
    mode(browser, 'click')
    result = browser.run("""
        const {find, frames, at, point, engine} = demoPage;
        const id = 'pad:right_trackpad', pad = find(id), map = pad.querySelector('.pad-map');
        const send = (type,x,more={}) => point(type, at(id,x,0), 0, {target:pad,...more});
        const snap = () => [map.dataset.hit, map.querySelector('.pad-keys rect').getAttribute('width'),
          map.querySelector('.pad-keys').getAttribute('transform'), map.querySelector('.pad-contact').getAttribute('opacity')];
        const wait = () => new Promise(resolve => setTimeout(resolve, 370));
        const shots = [];
        for (const [view,x] of [['click',.735],['click',.91],['touch',.735]]) {
          find('#pointer [data-pointer='+view+']').click();
          send('pointermove',x,{buttons:0});
          await wait();
          shots.push(snap());
        }
        send('pointerleave',.95,{buttons:0});
        await wait();
        shots.push(snap());
        await demoPage.mode('click');
        const tools = !!document.querySelector('#tools,#glide,#tool');
        send('pointerdown',.91);
        await wait();
        const rings = map.querySelectorAll('.pad-contact circle').length;
        const closed = getComputedStyle(map.querySelector('.pad-border')).strokeDasharray === 'none';
        const clickWindow = () => map.hasAttribute('data-window');
        const hit = () => [map.dataset.capture, map.hasAttribute('data-press'), engine().output.down];
        const held = hit();
        send('pointermove',.735);
        await frames(3);
        const overlap = hit();
        send('pointerup',.735);
        await frames(2);
        const opened = clickWindow();
        await wait();
        return {shots,held,overlap,tools,rings,closed,opened,released:engine().output.down,stack:engine().stack};
    """)
    middle, edge, touch, rest = result['shots']
    mode(browser, 'touch')
    for x, y, label in ((0, .87, 'Backspace'), (-.87, 0, 'Escape')):
        assert browser.run("""
            const [x,y,label] = args, {find,point,at,frames} = demoPage;
            const id = 'pad:left_trackpad', pad = find(id);
            const word = [...pad.querySelectorAll('.pad-caption text')].find(t=>t.textContent===label);
            const visible = () => word?.isConnected && word.textContent===label &&
              word.checkVisibility({opacityProperty:true,visibilityProperty:true});
            point('pointerdown',at(id,0,0),0,{target:pad});
            await frames(4);
            point('pointermove',at(id,x,y),0,{target:pad});
            await frames(4);
            const active = visible() && !!pad.querySelector('.pad-caption [data-release]');
            point('pointerup',at(id,x,y),0,{target:pad});
            await new Promise(resolve => setTimeout(resolve, 680));
            return active && visible() && !pad.querySelector('.pad-caption [data-release]');
        """, x, y, label), label
    mode(browser, 'click')
    assert middle[0] == '4' and middle[-1] == '1' and edge == ['1', *middle[1:]], result
    assert float(middle[1]) > 120 and touch[2] == 'scale(0)', result
    assert rest[1:] == ['66.42', 'scale(1)', '0'], result
    assert result['held'] == result['overlap'] == ['edge', True, ['mouse_button FORWARD']], result
    assert not result['tools'] and result['rings'] == 1 and result['closed'] and not result['opened'], result
    assert result['released'] == [] and result['stack'] == ['Base'], result
    browser.size(390, 844, True)
    browser.reload()
    manual_mode(browser, 'click')
    browser.run("demoPage.find('pad:right_trackpad').scrollIntoView({block:'center'}); await demoPage.frames(2)")
    browser.fingers('touchStart', browser.at('pad:right_trackpad'))
    browser.wait(lambda: 'mouse_button MIDDLE' in browser.snapshot()['output']['down'], 'a phone starts in Click')
    browser.fingers('touchEnd')
    browser.wait(lambda: browser.snapshot()['stack'] == ['Base'], 'lift after pressing')
    browser.tap('#pointer [data-pointer=touch]')
    manual_mode(browser, 'touch')
    browser.run("demoPage.find('pad:right_trackpad').scrollIntoView({block:'center'}); await demoPage.frames(2)")
    browser.fingers('touchStart', browser.at('pad:right_trackpad'))
    browser.wait(lambda: 'RTP: Entry Point' in browser.snapshot()['stack'], 'a resting finger touches the pad')
    assert not browser.snapshot()['output']['down']
    browser.fingers('touchEnd')
    browser.wait(lambda: browser.snapshot()['stack'] == ['Base'], 'lift')
    browser.size(1440, 900, False)
    pad_lesson(browser)
    browser.js("location.hash=''")
    browser.wait(lambda: browser.js("return demoPage.find('#stage').checkVisibility()"), 'Playground')
    fresh(browser)
    browser.click('layer:gyro')
    browser.wait(lambda: browser.snapshot()['stack'][-1] == 'Gyro', 'Gyro')
    browser.click('layer:mod0')
    browser.wait(lambda: browser.js("return document.querySelectorAll('#routes button[aria-expanded]').length") == 2, 'grouped exits')
    browser.click('#more-routes')
    browser.wait(lambda: browser.js("""const list = demoPage.find('#routes');
        const hold = [...list.querySelectorAll(':scope > button')].find(b => b.textContent.includes('for Mod 2'));
        return hold && list.scrollTop > 0 && list.scrollTop <= hold.offsetTop &&
            list.scrollTop + list.clientHeight >= hold.offsetTop + hold.offsetHeight;"""), 'show the opposite hold')
    assert browser.text('#more-routes') == 'More'
    browser.click('#more-routes')
    browser.wait(lambda: browser.text('#more-routes') == 'First', 'reach the last exit')
    assert browser.js("""const list = demoPage.find('#routes');
        return list.scrollTop > 0 && list.scrollTop + list.clientHeight >= list.scrollHeight - 1""")
    browser.click('#more-routes')
    browser.wait(lambda: browser.text('#more-routes') == 'More', 'return to the first exits')
    assert browser.js("return demoPage.find('#routes').scrollTop === 0")
    for action in ('Show', 'Hide', 'Show'):
        assert browser.js("""const head = document.querySelector('#routes button[aria-expanded]');
          const panel = document.getElementById(head.getAttribute('aria-controls'));
          const label = head.querySelector('.control-action').textContent;
          if (panel.hidden !== (label === 'Show')) throw Error('Exit group label disagrees with visibility');
          head.click(); return label;""") == action
    assert browser.js("""const [first,second] = document.querySelectorAll('#routes button[aria-expanded]');
      const isOpen = head => !document.getElementById(head.getAttribute('aria-controls')).hidden;
      second.click();
      if (isOpen(first) || !isOpen(second)) return false;
      first.click();
      return isOpen(first) && !isOpen(second);"""), 'only the selected exit group is open'
    selection = browser.js('''const group = document.querySelector('#routes [aria-expanded=true] + .exit-keys');
      const key = group.querySelector('button'), choice = group.nextElementSibling;
      if (!choice.hidden) return false;
      key.click();
      return key.getAttribute('aria-pressed') === 'true' && !choice.hidden &&
        choice.querySelector('b').textContent.startsWith(key.getAttribute('aria-label')) &&
        demoPage.find('#rail-title').textContent === 'Held Gyro Cursor';''')
    assert selection, 'choosing a control previews its exit without playing it'
    browser.js("document.querySelector('#routes .exit-choice:not([hidden]) button').click()")
    browser.wait(lambda: browser.js("return demoPage.find('#rail-title').textContent") == 'Mod 0', 'explicit exit')
    fresh(browser)
    print('PASS: pad previews, contact ring, guide and grouped exits', flush=True)
