"""The Guide owns playback. Only explicit exit previews outline the live controller."""
import json
from pathlib import Path

from browser_labels import choose
from browser_page import fresh
from browser_look import SIDEWAYS, SIZES, TABLET, UPRIGHT

EXITS = {(e['controller'], e['variant']): e      # hold gyro ends every layer the same way
         for e in json.loads((Path(__file__).resolve().parents[1] / 'tests/fixtures/demo-exits.json').read_text())}
# The groups on the page and the layer, by its name in the layout, that each gesture is about.
GROUPS = {
    'Held layers': {'Mod 0': 'Modifier 0', 'Mod 1': 'Modifier 1', 'Mod 2': 'Modifier 2', 'Fn': 'Fn Layer',
                        'Held Gyro': 'Held Gyro', 'Held Gyro Cursor': 'Held Gyro Cursor'},
    'Stateful layers': {mode: mode for mode in ('Gyro', 'Gyro Cursor', 'Steering', 'Gamepad', 'Menu')},
    'Taps & swipes': dict.fromkeys(('Tap a modifier', 'Swipe for keys')),
}
# Those are about a layer too, but one that is over with the gesture: the page may sort them either way.
LAYERS = {**GROUPS['Held layers'], **GROUPS['Stateful layers'], 'Tap, then hold': 'Scroll Down', 'Circle to scroll': 'Circular Scroll'}
MODES = set(GROUPS['Stateful layers'])
LACKS = {'dse': {'Held Gyro'}, 'generic': {'Held Gyro', 'Swipe for keys'}}
LAYOUTS = tuple(which for which in (('ibex', 'default'), ('neptune', 'default'), ('dse', 'alternative'), ('generic', 'default')) if which in EXITS)
RED = 'rgb(255, 77, 94)'

def expected(controller, variant, layer, alternate=False):
    """Every control that has a part in a way out of this layer."""
    modifiers = ('left_trigger/edge', 'right_trigger/edge') if variant == 'alternative' else ('switch/left_bumper', 'switch/right_bumper')
    both, found = {'sticks': ('joystick', 'right_joystick'), 'modifiers': modifiers}, set()
    fixture = EXITS[controller, variant]
    ways = fixture['alternate'] if alternate and layer in fixture['alternate'] else fixture['layers']
    for way in ways.get(layer, ()):
        kind, *named = way.replace('let go', 'let_go').split()
        found.update(both.get(kind, named))
    if layer == 'Steering':
        found.add('joystick')  # Full vertical travel is an analog exit.
    return found



def show(browser, open=True):
    browser.js("location.hash = arguments[0]", 'gestures' if open else '')
    browser.wait(lambda: browser.js("return !!document.querySelector('#demo-stage .controller')") == open, 'switch pages')


def sorted_out(browser):
    for controller, variant in LAYOUTS:
        choose(browser, controller, variant)
        # WebDriver may sort object keys. Keep DOM order in an array across the wire.
        groups = dict(browser.js('''return [...document.querySelectorAll('#scenes [data-group]')].map(g =>
          [g.firstChild.textContent,[...g.lastChild.children].map(o=>o.textContent)])'''))
        assert list(groups) == ['Stateful layers','Held layers','Taps & swipes'], groups
        for title, wanted in GROUPS.items():
            missing = set(wanted) - set(groups[title]) - LACKS.get(controller, set())
            assert not missing, (controller, title, missing)
        assert not browser.js("return !!document.querySelector('.play #scenes')")
    print('PASS: the Guide groups the scenes supported by each controller', flush=True)


WATCH = '''
const {frames, find} = demoPage, [index, side] = args, pick = find('#scenes'), speed = find('#demo-speed');
demoClock.begin();
try {
  speed.value = 1; speed.dispatchEvent(new Event('change'));
  pick.querySelectorAll('[data-scene]')[index].click();
  const options = find('#scene-choices');
  if (options.hidden !== !options.childElementCount || options.childElementCount === 1) throw new Error('Invalid selector');
  if (side) options.children[side].click();
  if (options.children.length && options.children[side].getAttribute('aria-pressed') !== 'true') throw new Error('Unselected');
  if (find('#scene-play').textContent !== 'Play') throw new Error('Selection started playback');
  find('#scene-play').click();
  let seen = [], last;
  for (let i=0; i<400; i++) {
    await frames(1);
    const marks = [...document.querySelectorAll('#scene .steps li')];
    const at = marks.findIndex(n=>n.hasAttribute('aria-current'));
    if (at!==last) {
      const outlined = [...document.querySelectorAll('#demo-stage [data-exit]')].map(n=>[
        n.dataset.control || n.dataset.stick || n.dataset.pad,
        getComputedStyle(n.querySelector(':scope > .face, :scope > .well')).stroke]);
      const arrows = document.querySelectorAll('#demo-stage .direction:not([display])').length;
      const line = find('#scene .line');
      if (document.querySelector('#demo-stage [font-size="NaN"]')) throw new Error('Invalid label size');
      seen.push({at, count: marks.length, done:marks.filter(n=>n.hasAttribute('data-done')).length,
        act:line.firstChild.textContent, result:line.lastChild.textContent, target:line.children[1].textContent,
        vertical:document.querySelectorAll("#demo-stage .deflect:not([display])").length, leaving:line.hasAttribute('data-leaving'), outlined, arrows});
      last=at;
    }
    if (at<0) return seen;
    demoClock.advance(50);
  }
  throw new Error('Playback did not finish');
} finally { demoClock.end(); }
'''


def played(controller, variant):
    def part(browser):
        choose(browser, controller, variant)
        fresh(browser)
        show(browser)
        titles = browser.js("return [...document.querySelectorAll('#scenes [data-scene]')].map(o=>o.textContent)")
        paired = {'Mod 2', 'Held Gyro', 'Held Gyro Cursor', 'Fn', 'Gamepad', 'Circle to scroll', 'Tap a modifier', 'Tap, then hold'}
        routes = [(i, name, side) for i, name in enumerate(titles) for side in range(2 if name in paired else 1)]
        for index, name, side in routes:
            *playing, over = browser.run(WATCH, index, side)
            assert [v['at'] for v in playing] == list(range(over['count'])), (name, playing)
            assert over['done'] == over['count'] and not over['outlined'] and over['at'] == -1
            assert browser.snapshot()['stack'] == ['Base'] and not browser.snapshot()['held']
            for view in playing:
                assert view['act'] and view['result'] and view['done'] == view['at'], (name, view)
                if not view['leaving']:
                    assert not view['outlined'] and not view['arrows']
                    continue
                assert view['target'] and all(c == RED for _, c in view['outlined']), (name, view)
                if name == 'Steering':
                    assert view['vertical'] == 2 and not view['arrows'], view
                if view['act'] == 'Push both sticks out':
                    assert view['arrows'] == 2, (name, view)
            exits = [v for v in playing if v['leaving']]
            layer = 'Scroll Up' if name == 'Tap, then hold' and side else LAYERS.get(name)
            alternate = side == 0 if name == 'Held Gyro' else side == 1
            wanted = expected(controller, variant, layer, alternate)
            if wanted and exits:
                controls = {c for c, _ in exits[0]['outlined']}
                assert controls and controls <= wanted, (name, controls, wanted)
        show(browser, False)
        print(f'PASS: {len(routes)} isolated demonstrations on {controller}', flush=True)
    return part


def put_away(browser):
    browser.size(390, 844, touch=True)
    choose(browser, 'ibex', 'default')
    fresh(browser)
    browser.tap('layer:gyro')
    browser.wait(lambda: browser.snapshot()['stack'][-1] == 'Gyro' and browser.js("return !demoPage.find('layer:cursor').disabled"), 'Gyro settles')
    browser.tap('layer:cursor')
    browser.wait(lambda: browser.snapshot()['stack'][-1] == 'Gyro Cursor', 'cursor above Gyro')
    browser.wait(lambda: browser.js("return demoPage.find('layer:gyro').disabled === false"), 'underlying Gyro is available')
    assert browser.js("return ['base','steering'].every(g=>demoPage.find('layer:'+g).matches(':disabled[data-blocked=stateful]'))")
    fresh(browser)
    browser.tap('layer:gyro')
    browser.wait(lambda: browser.snapshot()['stack'][-1] == 'Gyro', 'Gyro')
    browser.tap('#keep')
    browser.tap('control:switch/left_bumper')
    browser.wait(lambda: browser.js("return document.querySelector('#routes button:nth-child(2) b')?.textContent") == 'Push both sticks out', 'two exits')
    before = browser.snapshot()['stack']
    def marked():
        return browser.js('''return [...document.querySelectorAll('#stage [data-exit]')].map(n=>n.dataset.control||n.dataset.stick)''')
    assert not marked()
    browser.run("scrollTo(0,0); await demoPage.frames(2)")
    left, sticks = browser.js('''return [...document.querySelectorAll('#routes button')].slice(0,2).map(b=>{
        let r=b.getBoundingClientRect(); return [r.left+35,r.top+r.height/2]})''')
    browser.fingers('touchStart', left)
    browser.wait(lambda: marked() == ['switch/left_bumper'], 'release only')
    browser.fingers('touchMove', sticks)
    browser.wait(lambda: marked() == ['joystick', 'right_joystick'], 'both sticks only')
    assert browser.js("return document.querySelectorAll('#stage .direction:not([display])').length") == 2
    browser.fingers('touchEnd')
    browser.run("await demoPage.frames(2)")
    assert not marked() and browser.snapshot()['stack'] == before
    play = browser.at('#routes button .exit-play')
    browser.fingers('touchStart', left)
    browser.fingers('touchMove', play)
    browser.fingers('touchEnd')
    browser.run('await demoPage.frames(4)')
    assert not marked() and browser.snapshot()['stack'] == before
    browser.js("document.querySelector('#show-exits').focus()")
    browser.keys('\ue00d')
    browser.wait(lambda: browser.js("return document.querySelector('#routes').hidden"), 'collapse exits')
    browser.js("document.querySelector('#show-exits').focus()")
    browser.keys('\ue00d')
    browser.wait(lambda: not browser.js("return document.querySelector('#routes').hidden"), 'expand exits')
    browser.js("document.querySelector('#show-exits').focus()")
    browser.keys('\ue004')
    browser.wait(lambda: marked() == ['switch/left_bumper'], 'keyboard release preview')
    browser.keys('\ue004')
    browser.wait(lambda: marked() == ['joystick', 'right_joystick'], 'keyboard stick preview')
    browser.keys('\ue00c')
    assert not marked()
    show(browser)
    show(browser, False)
    assert browser.snapshot()['stack'] == before
    browser.tap('#routes button:nth-child(2) .exit-play')
    browser.wait(lambda: browser.text('#rail-title') == 'Mod 0', 'two sticks leave Mod 0 held')
    assert 'switch/left_bumper' in browser.snapshot()['held']
    browser.tap('#routes button .exit-play')
    browser.wait(lambda: 'switch/left_bumper' not in browser.snapshot()['held'], 'release the latch')
    fresh(browser)
    browser.tap('layer:steering')
    browser.wait(lambda: browser.js("return !!document.querySelector('#routes button .exit-play')"), 'Steering exits')
    browser.fingers('touchStart', browser.at('#routes button b'))
    browser.wait(lambda: browser.js("return document.querySelectorAll('#stage .deflect:not([display])').length") == 2, 'vertical cues')
    browser.fingers('touchEnd')
    assert browser.snapshot()['mode'] == 'Steering'
    browser.tap('#routes button .exit-play')
    browser.wait(lambda: browser.snapshot()['mode'] == 'Base', 'play the vertical exit')
    fresh(browser)
    print('PASS: touch previews, two-stick and Steering exits, and intentional playback', flush=True)


def walked(browser):
    show(browser)
    browser.tap('#scenes [data-tone=cursor]')
    assert browser.text('#scene-play') == 'Play'
    assert browser.js("return demoPage.find('#scenes').hidden && demoPage.find('.guide-topics').checkVisibility()")
    browser.tap('#all-gestures')
    assert browser.js("return !!document.querySelector('#scenes [data-tone=cursor][aria-current]')")
    browser.tap('#scenes [data-tone=cursor]')
    def step():
        return browser.text('#scene .step-info b')
    assert step().startswith('Step 1')
    browser.click('#scene .steps li:nth-child(4) button')
    assert step().startswith('Step 4') and 'Gyro' in browser.text('#scene .line span')
    browser.click('#scene-back')
    assert step().startswith('Step 3')
    browser.click('#scene-next')
    assert step().startswith('Step 4') and browser.text('#scene-play') == 'Play'
    for size in ((1180, 740), (390, 844)):
        browser.size(*size, touch=True)
        assert step().startswith('Step 4') and browser.text('#scene-play') == 'Play'
    browser.click('#scene-restart')
    assert step().startswith('Step 1') and browser.text('#scene-play') == 'Play'
    browser.click('#scene-play')
    choose(browser, 'dse', 'alternative')
    assert browser.text('#scene-play') == 'Play'
    assert browser.js("return !!document.querySelector('#demo-stage svg.dse') && !document.querySelector('#demo-stage svg.ibex')")
    browser.tap('#all-gestures')
    browser.tap('#scenes [data-tone=gamepad]')
    assert browser.js("return [...document.querySelectorAll('#scene-choices button')].map(b=>b.textContent)") == [
        'Create + L3', 'Options + R3']
    browser.js("const speed = demoPage.find('#demo-speed'); speed.value = 8; speed.dispatchEvent(new Event('change'))")
    browser.tap('#scene-play')
    browser.tap('#scene-choices button:last-child')
    assert step().startswith('Step 1') and browser.text('#scene-play') == 'Play'
    assert browser.js("return demoPage.find('#demo-speed').value") == '8'
    assert browser.text('#scene .line b') == 'Hold Options, click R3'
    browser.tap('#scene-next')
    browser.tap('#scene-next')
    assert browser.text('#scene .line b') == 'Press Cross'
    browser.tap('#guide nav a[href="#trackpads"]')
    browser.wait(lambda: browser.js("return demoPage.find('#watch-swipe').checkVisibility()"), 'Edge instructions')
    browser.tap('#watch-swipe')
    browser.wait(lambda: browser.text('#scene-title') == 'Swipe for keys', 'single-pad lesson')
    assert browser.js("return demoPage.find('#scene-choices').hidden && demoPage.find('#gestures').checkVisibility()")
    show(browser, False)
    print('PASS: step, pause, restart and change controller', flush=True)


def same_controller(browser):
    """Cues may differ. The paused lesson must have the live controller's geometry and typography."""
    geometry = """const svg = document.querySelector(arguments[0]+' .controller'), all = q=>[...svg.querySelectorAll(q)];
        return {box:svg.getAttribute('viewBox'), size:[svg.clientWidth,svg.clientHeight],
          paths:all('path').map(e=>e.getAttribute('d')),
          labels:all('text').map(e=>[e.textContent,e.getAttribute('x'),e.getAttribute('y'),
            e.getAttribute('transform'),getComputedStyle(e).fontSize,getComputedStyle(e).fontFamily])}"""
    for width, height in ((390, 844), (1440, 1030)):
        browser.size(width, height, touch=width < 800)
        browser.reload()
        choose(browser, 'ibex', 'default')
        if width > 800:
            browser.js("""const stage = demoPage.find('#stage');
              stage.style.width='530px'; stage.style.height='476px'; stage.style.flex='none';
              window.dispatchEvent(new Event('resize'))""")
        browser.run('await document.fonts.ready; await demoPage.frames(6)')
        live = browser.js(geometry, '#stage')
        show(browser)
        browser.wait(lambda: browser.js("return !!document.querySelector('#demo-stage .controller')"), 'lesson')
        browser.js("document.querySelector('#scenes [data-tone=gamepad]').click()")
        browser.run('await demoPage.frames(6)')
        guide = browser.js(geometry, '#demo-stage')
        for key in live:
            assert live[key] and live[key] == guide[key], (width, key, live['size'], guide['size'])
        show(browser, False)
        browser.wait(lambda: browser.js("return !location.hash"), 'home')
    print('PASS: equal-sized Guide and Playground controllers match on desktop and phone', flush=True)


def roomy(sizes, touch=False):
    def part(browser):
        for width, height in sizes:
            browser.size(width, height, touch=touch)
            show(browser)
            if width <= 800:
                browser.js("document.querySelector('#scenes [aria-current]').click()")
            for controller, variant in LAYOUTS:
                choose(browser, controller, variant)
                ok = browser.js('''const r = document.querySelector('#demo-stage .controller').getBoundingClientRect();
                    return document.documentElement.scrollWidth<=innerWidth && r.width>0 && r.left>=-1 && r.right<=innerWidth+1 &&
                      document.querySelector('#scene').getBoundingClientRect().bottom<=r.top &&
                      document.querySelector('.walk').getBoundingClientRect().top>=r.bottom''')
                assert ok, (width,height,controller)
            show(browser, False)
        print('PASS: Guide drawing fits', sizes, flush=True)
    return part
