"""What a quick tap does to the words and lines on the drawing, read on every frame by the browser's own clock."""
from browser_labels import choose, shown
from browser_page import fresh, mode
from browser_ways import pointers

# A word that is new may come up slowly, and one that no longer holds may stand back slowly. What none of them may do is go
# down as it arrives, or go away and come back the same, unless its button said something else in between. The line round a pad says how long a second tap counts: it starts
# once, full, when the thumb has left, and only gets shorter.
WATCH = '''
  const [target, scale] = args, {find, at, point, frames} = demoPage, wrong = new Set();
  find('#reset').click(); demoPage.speed(scale); await frames(12);
  const words = [...document.querySelectorAll('.controller .legend')], pads = [...document.querySelectorAll('.surface[data-pad]')];
  const where = node => { const on = node.closest('[data-control],[data-stick],[data-pad],[data-map]'); return demoPage.owner(on) + (node.matches('.felt') ? ' felt' : ''); };
  const seen = words.map(node => ({text: node.textContent, light: +getComputedStyle(node).opacity, since: -Infinity, gone: null})), lines = pads.map(() => ({left: 0, runs: 0}));
  let thumb = false, most = 0, news = 0;
  const look = now => {
    const changed = words.map((node, i) => node.textContent && node.textContent !== seen[i].text ? node.closest('[data-control]') : null).filter(Boolean);
    words.forEach((node, i) => {
      const was = seen[i], text = node.textContent, light = +getComputedStyle(node).opacity;
      if (text !== was.text) {
        if (!text) was.gone = changed.includes(node.closest('[data-control]')) ? null : {text: was.text, now};
        else if (was.gone?.text === text && now - was.gone.now < 400 * scale) wrong.add(`${where(node)}: "${text}" went away and came back`);
        news++;
        Object.assign(was, {text, since: now, light: 0});
      }
      if (text && now - was.since < 140 && light < was.light - .3) wrong.add(`${where(node)}: "${text}" fades as it arrives`);
      was.light = Math.max(was.light, light);
    });
    pads.forEach((pad, i) => {
      const left = parseFloat(pad.querySelector(':scope > .timer').getAttribute('stroke-dasharray')) || 0, was = lines[i];
      if (left > was.left + .01) was.runs++;
      if (left && thumb && where(pad) === target) wrong.add(`${where(pad)}: its line runs under the thumb`);
      if (was.runs > 1) wrong.add(`${where(pad)}: its line starts again`);
      most = Math.max(most, left);
      was.left = left;
    });
  };
  // RAF timestamps use real time. Earlier gesture simulations advance performance.now().
  const stay = async ms => { const until = demoClock.realNow() + ms; for (;;) { const now = await new Promise(requestAnimationFrame); look(now); if (now > until) return; } };
  point('pointerdown', at(target)); thumb = true; await stay(70 * scale);
  point('pointerup', at(target)); thumb = false; await stay(500 * scale + 250);
  return {wrong: [...wrong], most, news};
'''


def tapping(browser):
    """Each pad, stick and bumper, tapped once, on each controller."""
    idle_ring(browser)
    modifier(browser)
    count, news, lines = 0, 0, 0
    browser.size(1440, 900)
    for controller in shown(browser):
        choose(browser, controller, 'default')
        for pointer in pointers(browser):
            mode(browser, pointer)
            fresh(browser)
            targets = browser.js("return [...document.querySelectorAll('.surface[data-pad],.stick')].map(node => node.dataset.pad ? `pad:${node.dataset.pad}` : `stick:${node.dataset.stick}`)")
            for target in (*targets, 'control:switch/left_bumper', 'control:right_trigger/edge', 'control:button_diamond/button_a'):
                for scale in (1, 4):
                    found = browser.run(WATCH, target, scale)
                    assert not found['wrong'], f"{controller}, {pointer}, a tap on {target} at 1/{scale}: {found['wrong']}"
                    count, news, lines = count + 1, news + found['news'], lines + (found['most'] > .5)
    assert news and lines, 'some taps change words, and on a pad some run a line'
    choose(browser, 'ibex', 'default')
    print(f'PASS: after each of {count} quick taps no word blinks and no line runs twice', flush=True)


# A right-pad touch inherits the left edge. Its short-tap window actually blocks
# movement. Check geometry separately from the lamp, engine and keyboard.
MODIFIER = """
  const [scale, distance, target] = args, {find, point, at, frames, settle} = demoPage;
  find('#reset').click(); demoPage.speed(scale); await demoPage.mode('touch'); await frames(3);
  const ring = find('#stage .modifier-zone'), key = find('[data-key="W"]'), rows = [];
  const read = async ms => {
    await settle(ms * scale);
    const view = JSON.parse(keybindApp.frame(performance.now(), -1, 0));
    rows.push([ring.getAttribute('r'), ring.hasAttribute('data-on'), view.modifier.active,
               key.hasAttribute('data-down'), view.down.some(item => item.id === 'W')]);
  };
  demoClock.begin();
  try {
    if (distance) keybindApp.thumb('joystick', 'lean', new Float64Array([0, -distance]), false);
    demoPage.speed(scale);  // Wake rendering after the direct thumb input.
    await read(600);
    const pos = at(target);
    point('pointerdown', pos); await read(0); await read(20); await read(50);
    point('pointerup', pos); await read(0); await read(149); await read(2); await read(40);
    point('pointerdown', pos); await read(0); await read(151); await read(180);
    point('pointermove', at(target, .65, .25)); await read(10);
    point('pointerup', pos); await read(30); await read(20);
    return rows;
  } finally {
    keybindApp.let_go('lean');
    demoClock.end();
  }
"""


def modifier(browser):
    browser.size(1440, 900)
    for controller in ('ibex', 'neptune'):
        for variant in ('default', 'alternative'):
            for gyro in ('always', 'hold'):
                choose(browser, controller, variant, gyro)
                for scale in (1, 8):
                    rows = browser.run(MODIFIER, scale, .6, 'pad:right_trackpad')
                    radius = rows[0][0]
                    assert float(radius) > 0
                    for i, row in enumerate(rows):
                        active, movement = i not in (4, 5, 6), i not in (4, 5)
                        assert row == [radius, True, active, movement, movement], (controller, variant, gyro, scale, i, rows)
    choose(browser, 'ibex', 'default')
    for distance, target in ((0, 'pad:right_trackpad'), (1, 'pad:right_trackpad'), (.6, 'pad:left_trackpad')):
        rows = browser.run(MODIFIER, 8, distance, target)
        for i, row in enumerate(rows):
            # Swiping right on the left pad holds Enter, which owns the stick edge.
            left = target == 'pad:left_trackpad'
            radius = '0' if not distance or (left and i == 11) else rows[0][0]
            light = left and i not in (11, 12)
            movement = left or (distance == 1 and i not in (4, 5))
            assert row == [radius, light, light, movement, movement], (distance, target, i, rows)
    fresh(browser)
    mode(browser, 'click')
    print('PASS: WASD ring, modifier and W during pad taps, holds and swipes', flush=True)


def idle_ring(browser):
    """The Playground's position guide belongs to the left stick alone, even on a phone."""
    browser.size(440, 840, touch=True)
    choose(browser, 'ibex', 'default')
    for pointer in ('click', 'touch'):
        mode(browser, pointer)
        fresh(browser)
        result = browser.run("""
          const {find, at, point, settle} = demoPage, ring = find('#stage .modifier-zone');
          const visible = () => Number(ring.getAttribute('r')) > 0;
          demoClock.begin();
          try {
            if (visible()) return 'at rest';
            for (const target of ['pad:right_trackpad', 'pad:left_trackpad', 'control:switch/left_bumper',
                                  'control:switch/right_bumper', 'stick:right_joystick']) {
              const pos = at(target);
              for (const type of ['pointerdown', 'pointerup']) {
                point(type, pos, 0, {pointerType: 'touch'});
                await settle(30);
                if (visible()) return target + ' ' + type;
              }
              await settle(500);
              if (visible()) return target + ' after release';
            }
            keybindApp.thumb('joystick', 'lean', new Float64Array([0, -.6]), false);
            demoPage.speed(1);
            await settle(500);
            if (!visible()) return 'missing on lean';
            keybindApp.let_go('lean');
            await settle(500);
            return visible() ? 'still visible after centering' : '';
          } finally { keybindApp.let_go('lean'); demoClock.end(); }
        """)
        assert not result, (pointer, result)
    browser.size(1440, 900)
    mode(browser, 'click')
    fresh(browser)
    print('PASS: only the left stick reveals its zone in Click and Touch', flush=True)
