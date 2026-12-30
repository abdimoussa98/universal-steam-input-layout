"""The gestures the page plays by itself, watched as a person would: what is told of each, and the ways out in red.

What ends a layer is known from tests/fixtures/demo-exits.json, which the Python simulator made. The page has to outline
those controls and no others, while the layer is on and not a moment longer.
"""
import json
from itertools import product
from pathlib import Path

from browser_labels import choose
from browser_page import A, engine
from browser_look import LOOK, SIDEWAYS, SIZES, TABLET, UPRIGHT

EXITS = {(e['controller'], e['variant']): e['layers']      # hold gyro ends every layer the same way
         for e in json.loads((Path(__file__).resolve().parents[1] / 'tests/fixtures/demo-exits.json').read_text())}
# The groups on the page and the layer, by its name in the layout, that each gesture is about.
GROUPS = {
    'Layers you hold': {'Mod 0': 'Modifier 0', 'Mod 1': 'Modifier 1', 'Mod 2': 'Modifier 2', 'Fn': 'Fn Layer',
                        'Temp Gyro': 'Temporary Gyro', 'Temp Cursor Gyro': 'Temp Cursor Gyro'},
    'Stateful layers': {mode: mode for mode in ('Gyro', 'Cursor Gyro', 'Steering', 'Gamepad', 'Menu Keys')},
    'Taps and swipes': dict.fromkeys(('Tap a modifier', 'Swipe for keys')),
}
# Those are about a layer too, but one that is over with the gesture: the page may sort them either way.
LAYERS = {**GROUPS['Layers you hold'], **GROUPS['Stateful layers'], 'Tap, then hold': 'Scroll Down', 'Circle to scroll': 'Circular Scroll'}
MODES = set(GROUPS['Stateful layers'])
LACKS = {'dse': {'Temp Gyro'}, 'generic': {'Temp Gyro', 'Swipe for keys'}}
LAYOUTS = tuple(which for which in (('ibex', 'default'), ('neptune', 'default'), ('dse', 'alternative'), ('generic', 'default')) if which in EXITS)
RED = 'rgb(255, 77, 94)'

# Plays one gesture on a clock of its own, and returns every view of it that differs from the one before.
WATCH = '''
  const [index, pace] = args, {find, frames, owner, engine} = demoPage, seen = [], button = find(`[data-scene="${index}"]`), told = find('#scene');
  const words = node => [...node.children].map(one => one.textContent);
  const view = () => {
    const outlined = {}, [steps, line, out] = ['.steps', '.line', '.exits'].map(name => told.querySelector(name)), {stack, error} = engine(), marks = [...steps.children];
    for (const node of document.querySelectorAll('.controller [data-exit]')) {
      const shape = getComputedStyle(node.querySelector(':scope > .face, :scope > .well'));
      outlined[owner(node).replace(/^\\w+:/, '')] = [node.dataset.exit, shape.stroke, parseFloat(shape.strokeWidth)];
    }
    return {playing: button.getAttribute('aria-pressed') === 'true', at: marks.findIndex(node => node.hasAttribute('aria-current')),
      steps: marks.length, done: marks.filter(node => node.hasAttribute('data-done')).length, part: steps.querySelector('[aria-current]')?.dataset.part,
      line: words(line), exits: getComputedStyle(out).visibility === 'visible' && !out.hidden ? words(out.lastElementChild) : [], open: out.hasAttribute('data-open'),
      taken: [...out.querySelectorAll('[data-taken]')].map(node => node.textContent), outlined, stack, error};
  };
  demoClock.begin();
  try {
    find('#reset').click(); demoPage.speed(1); await frames(2);
    button.click(); await frames(2);
    for (let last, i = 0; ; i++) {
      const now = view(), text = JSON.stringify(now);
      if (text !== last) seen.push(now);
      last = text;
      if (!now.playing) return seen;
      if (i > 400) throw new Error('it never ends');
      demoClock.advance(pace); await frames(2);
    }
  } finally { demoClock.end(); }
'''


def expected(controller, variant, layer):
    """Every control that has a part in a way out of this layer."""
    modifiers = ('left_trigger/edge', 'right_trigger/edge') if variant == 'alternative' else ('switch/left_bumper', 'switch/right_bumper')
    both, found = {'sticks': ('joystick', 'right_joystick'), 'modifiers': modifiers}, set()
    for way in EXITS[controller, variant].get(layer, ()):
        kind, *named = way.replace('let go', 'let_go').split()
        found.update(both.get(kind, named))
    return found


def scenes(browser):
    return browser.js('return [...document.querySelectorAll("#scenes button")].map(node => [Number(node.dataset.scene), node.textContent])')


def sorted_out(browser):
    """Layers that need a hand on them, layers that stay, and what is no layer, each group under its own heading."""
    for controller, variant in LAYOUTS:
        choose(browser, controller, variant)
        groups = browser.js('''return Object.fromEntries([...document.querySelectorAll('#scenes section')].map(section => [section.querySelector('h3').firstChild.textContent,
          [...section.querySelectorAll('button')].map(node => [node.textContent, Boolean(node.dataset.tone), Boolean(node.querySelector('.dot')), node.title.includes('›')])]))''')
        assert list(groups) == list(GROUPS), groups
        for title, wanted in GROUPS.items():
            shown = {name: rest for name, *rest in groups[title]}
            missing = set(wanted) - set(shown) - LACKS.get(controller, set())
            assert not missing, (controller, title, missing)
            layered = title != 'Taps and swipes'
            assert all(tone == dot == layered for tone, dot, _ in shown.values()), ('a dot in the colour of its layer', controller, shown)
            assert set(shown) <= set(wanted) or not layered, (controller, title, shown)
        assert all(how for rest in groups.values() for *_, how in rest), 'pointing at one says how it goes'
    print('PASS: gestures are sorted into layers you hold, stateful layers, and taps and swipes', flush=True)


def judge(case, views, layer, wanted):
    """One gesture from its first view to its last."""
    *playing, over = views
    lines = [view['at'] for view in playing]
    assert lines == sorted(lines) and set(lines) == set(range(over['steps'])), (case, 'one line after the other', lines)
    assert all(view['done'] == view['at'] and all(view['line']) for view in playing), (case, 'what is done and what comes of it')
    assert over['done'] == over['steps'] and over['line'][0] == 'That was it' and not over['outlined'], (case, over)
    assert all(view['error'] is None for view in views) and over['stack'] == ['Base'], (case, 'it ends as it began', over['stack'])
    opened = [view for view in playing if view['open']]
    assert bool(opened) == bool(layer), (case, 'ways out are for a layer')
    for view in playing:
        on = view['outlined']
        assert set(on) == (wanted if view['open'] else set()), (case, view['line'], 'outlined', sorted(on), 'not', sorted(wanted))
        assert all(stroke == RED for _, stroke, _ in on.values()), (case, on)
        assert not view['open'] or view['exits'], (case, 'the ways out are written too')
    if not layer:
        return
    assert any(view['part'] == 'use' for view in opened), (case, 'they can be read while the layer is in use')
    leaving = [view for view in opened if view['part'] == 'leave']
    assert leaving, (case, 'the way out can be seen before it is taken')
    for view in opened:
        taken = {control for control, (state, *_) in view['outlined'].items() if state == 'taken'}
        assert bool(taken) == (view['part'] == 'leave') == bool(view['taken']) and len(view['taken']) < 2, (case, view)
        widths = {state: width for state, _, width in view['outlined'].values()}
        assert 'taken' not in widths or 'open' not in widths or widths['taken'] > widths['open'] + 1, (case, 'the one it takes stands out', widths)


def played(controller, variant):
    """Every gesture on one layout, line by line, against the ways out that the simulator found."""
    def part(browser):
        choose(browser, controller, variant)
        shown = scenes(browser)
        for index, name in shown:
            views, layer = browser.run(WATCH, index, 60), LAYERS.get(name)
            judge(f'{controller} {variant}: {name}', views, layer, expected(controller, variant, layer))
            if name in MODES:
                assert any(name in title for view in views if view['open'] for title in view['stack']), (name, 'is on')
        print(f'PASS: {len(shown)} gestures on {controller} are told line by line, every way out of their layer in red and the one taken marked', flush=True)
    return part


def put_away(browser):
    """What is told of a gesture goes with a reset, with a hand on the controller, and with another layout."""
    choose(browser, 'ibex', 'default')
    index = next(index for index, name in scenes(browser) if name == 'Steering')
    start = '''const {find, frames, settle} = demoPage; demoClock.begin();
      try {
        find('#reset').click(); demoPage.speed(1); await frames(2);
        find(`[data-scene="${args[0]}"]`).click(); await frames(2);
        for (let i = 0; i < 200 && !document.querySelector('.controller [data-exit]'); i++) await settle(30);
        const before = document.querySelectorAll('.controller [data-exit]').length;
        %s
        await frames(2);
        return [before, document.querySelectorAll('.controller [data-exit]').length, find('#scene').hidden, document.querySelectorAll('[data-scene][aria-pressed=true]').length];
      } finally { demoClock.end(); }'''
    hand = "demoPage.point('pointerdown', demoPage.at('control:button_diamond/button_a')); await frames(2); demoPage.point('pointerup', demoPage.at('control:button_diamond/button_a'));"
    for what, does in (('a reset', "find('#reset').click();"), ('a hand', hand), ('another layout', "find('[data-controller=dse]').click();")):
        before, *after = browser.run(start % does, index)
        assert before and after == [0, True, 0], (what, before, after)
    choose(browser, 'ibex', 'default')
    print('PASS: a reset, a hand or another layout puts away what was told of a gesture', flush=True)


# One press on the line of a gesture, and what the page shows once it has stopped, or after so many milliseconds.
PRESS = '''
  const [target, ms] = args, {find, frames, engine} = demoPage;
  demoClock.begin();
  try {
    if (target) find(target).click();
    await frames(2);
    for (let i = 0; i < ms && !(target && i > 40 && find('#pause').getAttribute('aria-pressed') === 'true'); i += 20) { demoClock.advance(20); await frames(1); }
    await frames(2);
  } finally { demoClock.end(); }
  const marks = [...document.querySelectorAll('#scene .steps li')], button = name => { const node = find(`#scene-${name}`); return node.disabled ? null : node.getAttribute('aria-label').split(' ')[0]; };
  return {at: marks.findIndex(node => node.hasAttribute('aria-current')) + 1, line: find('#scene .line b').textContent, paused: find('#pause').getAttribute('aria-pressed') === 'true',
    buttons: ['back', 'play', 'next'].map(button), icon: ['play', 'pause'].filter(name => getComputedStyle(find(`#scene-play .${name}`)).visibility === 'visible').join(), now: engine().now, stack: engine().stack.length,
    acts: document.querySelectorAll('#log > li').length, flights: document.querySelectorAll('.flights > *').length};
'''


def walked(browser):
    """A gesture can be stopped, played on, gone through line by line and back, and taken to any line by its number."""
    choose(browser, 'ibex', 'default')
    index = next(index for index, name in scenes(browser) if name == 'Temp Cursor Gyro')
    acts = browser.js('return [...document.querySelectorAll("[data-scene]")][arguments[0]].title.split(" › ")', index)

    def press(target, at, ms=0, **rest):
        seen = browser.run(PRESS, target, ms)
        line = acts[at - 1] if at else 'That was it'
        assert (seen['at'], seen['line']) == (at, line) and {key: seen[key] for key in rest} == rest, (target, at, rest, seen)
        return seen
    browser.click('#reset')
    browser.js('demoPage.speed(1)')
    press(f'[data-scene="{index}"]', 1, 60, paused=False, buttons=['Back', 'Pause', 'Play'], icon='pause')
    there = press('#scene-play', 1, 0, paused=True, buttons=['Back', 'Play', 'Play'], icon='play')['now']
    assert press(None, 1, 400)['now'] == there, 'it stands still'
    press('#scene-back', 1, 0, paused=True, buttons=[None, 'Play', 'Play'], now=0, acts=0)
    for line in range(1, len(acts)):
        press('#scene-next', line, 4000, paused=True, icon='play')
    last = press('#scene-next', 0, 1500, paused=False, buttons=['Back', 'Play', None], icon='play', stack=1)
    told = last['acts']
    assert told > 3, last
    for line in range(len(acts), 0, -1):
        press('#scene-back', line, 0, paused=True)
    press('#scene .steps li:nth-child(4) button', 4, 0, paused=True, flights=0)
    assert browser.js('return document.querySelectorAll("#log > li").length') > 1, 'what led there is told'
    press('#scene-play', 4, 60, paused=False, icon='pause')
    press('#scene .steps li:nth-child(2) button', 2, 60, paused=False)
    press(None, 0, 9000, buttons=['Back', 'Play', None])
    assert browser.js('return document.querySelectorAll("#log > li").length') == told, 'and in the end all of it, once'
    press('#scene .steps li:nth-child(3) button', 3, 60, paused=False, icon='pause')
    press(None, 0, 9000)
    press('#scene-play', 1, 60, paused=False, icon='pause')
    browser.click(A)
    browser.wait(lambda: engine(browser, 'output', 'text') == 'f' and browser.js('return demoPage.find("#scene").checkVisibility({visibilityProperty: true})') is False, 'a hand ends it')
    print(f'PASS: a gesture of {len(acts)} lines can be stopped, played on, and gone through line by line, on and back', flush=True)


# Goes on with a gesture until it uses its layer, or from there to its end. The page is paused in between, to be looked at.
ALONG = '''
  const [index, to] = args, {find, frames} = demoPage, tops = [];
  // Sideways the drawing stays on the screen, and elsewhere in its place on the page.
  const stays = getComputedStyle(find('#stage')).position === 'fixed';
  const top = () => { tops.push(Math.round(find('#stage').getBoundingClientRect().y + (stays ? 0 : scrollY))); }, part = () => document.querySelector('#scene .steps [aria-current]')?.dataset.part;
  demoClock.begin();
  try {
    if (to === 'use') { find('#reset').click(); demoPage.speed(1); await frames(2); top(); find(`[data-scene="${index}"]`).click(); }
    else find('#pause').click();
    await frames(2);
    for (let i = 0; i < 200; i++) {
      top();
      if (to === 'use' ? part() === to && document.querySelector('.controller [data-exit]') : !part()) break;
      demoClock.advance(60); await frames(2);
    }
    if (to === 'use') { find('#pause').click(); await frames(2); }
  } finally { demoClock.end(); }
  for (const motion of document.getAnimations()) motion.finish();
  return tops;
'''


def roomy(sizes, touch=False):
    """Nothing told of a gesture covers, clips or crowds anything, and the drawing stands still from its first line to its
    last. On a computer it stands where it stood before, too; a phone has less room and brings it into view."""
    def part(browser):
        wrong, count = [], 0
        for (width, height), controller in product(sizes, ('ibex', 'dse')):
            browser.size(width, height, touch)
            choose(browser, controller, 'default')
            known = {name: index for index, name in scenes(browser)}
            for name in ('Temp Cursor Gyro', 'Menu Keys'):
                case = f'{width}×{height} {controller} {name}'
                idle, *tops = browser.run(ALONG, known[name], 'use')
                # Where a page begins is for the page at rest. A gesture is brought into view.
                wrong += [f'{case}: {line}' for line in browser.run(LOOK, False) if not (touch and 'the controller starts' in line)]
                tops = sorted({*tops, *browser.run(ALONG, known[name], 'over')})
                if len(tops) > 1 or width >= 1400 and tops != [idle]:
                    wrong.append(f'{case}: the drawing moves from {idle} to {tops} px down')
                count += 1
        assert not wrong, f'{len(wrong)} faults:\n  ' + '\n  '.join(dict.fromkeys(wrong))
        print(f'PASS: a gesture that plays has room on {"touch screens" if touch else "computers"}, in {count} views at {len(sizes)} sizes', flush=True)
    return part
