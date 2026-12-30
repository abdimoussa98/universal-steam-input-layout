"""The Guide owns playback. Only explicit exit previews outline the live controller."""
import json
from pathlib import Path

from browser_labels import choose
from browser_page import fresh
from browser_look import SIDEWAYS, SIZES, TABLET, UPRIGHT

EXITS = {(e['controller'], e['variant']): e['layers']      # hold gyro ends every layer the same way
         for e in json.loads((Path(__file__).resolve().parents[1] / 'tests/fixtures/demo-exits.json').read_text())}
# The groups on the page and the layer, by its name in the layout, that each gesture is about.
GROUPS = {
    'Layers you hold': {'Mod 0': 'Modifier 0', 'Mod 1': 'Modifier 1', 'Mod 2': 'Modifier 2', 'Fn': 'Fn Layer',
                        'Held Gyro': 'Held Gyro', 'Held Gyro Cursor': 'Held Gyro Cursor'},
    'Stateful layers': {mode: mode for mode in ('Gyro', 'Gyro Cursor', 'Steering', 'Gamepad', 'Menu')},
    'Taps and swipes': dict.fromkeys(('Tap a modifier', 'Swipe for keys')),
}
# Those are about a layer too, but one that is over with the gesture: the page may sort them either way.
LAYERS = {**GROUPS['Layers you hold'], **GROUPS['Stateful layers'], 'Tap, then hold': 'Scroll Down', 'Circle to scroll': 'Circular Scroll'}
MODES = set(GROUPS['Stateful layers'])
LACKS = {'dse': {'Held Gyro'}, 'generic': {'Held Gyro', 'Swipe for keys'}}
LAYOUTS = tuple(which for which in (('ibex', 'default'), ('neptune', 'default'), ('dse', 'alternative'), ('generic', 'default')) if which in EXITS)
RED = 'rgb(255, 77, 94)'

def expected(controller, variant, layer):
    """Every control that has a part in a way out of this layer."""
    modifiers = ('left_trigger/edge', 'right_trigger/edge') if variant == 'alternative' else ('switch/left_bumper', 'switch/right_bumper')
    both, found = {'sticks': ('joystick', 'right_joystick'), 'modifiers': modifiers}, set()
    for way in EXITS[controller, variant].get(layer, ()):
        kind, *named = way.replace('let go', 'let_go').split()
        found.update(both.get(kind, named))
    return found



def show(browser, open=True):
    browser.js("location.hash = arguments[0]", 'gestures' if open else '')
    browser.wait(lambda: browser.js("return !!document.querySelector('#demo-stage .controller')") == open, 'switch pages')


def sorted_out(browser):
    for controller, variant in LAYOUTS:
        choose(browser, controller, variant)
        groups = browser.js('''return Object.fromEntries([...document.querySelectorAll('#scenes optgroup')].map(g =>
          [g.label,[...g.children].map(o=>o.textContent)]))''')
        assert list(groups) == list(GROUPS), groups
        for title, wanted in GROUPS.items():
            missing = set(wanted) - set(groups[title]) - LACKS.get(controller, set())
            assert not missing, (controller, title, missing)
        assert not browser.js("return !!document.querySelector('.play #scenes')")
    print('PASS: the Guide groups the scenes supported by each controller', flush=True)


WATCH = '''
const {frames, find} = demoPage, [index] = args, pick = find('#scenes'), speed = find('#demo-speed');
demoClock.begin();
try {
  speed.value = 1; speed.dispatchEvent(new Event('change'));
  pick.value = index; pick.dispatchEvent(new Event('change'));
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
      seen.push({at, count: marks.length, done:marks.filter(n=>n.hasAttribute('data-done')).length,
        act:line.firstChild.textContent, result:line.lastChild.textContent, target:line.children[1].textContent,
        leaving:line.hasAttribute('data-leaving'), outlined, arrows});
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
        titles = browser.js("return [...document.querySelector('#scenes').options].map(o=>o.textContent)")
        for index, name in enumerate(titles):
            *playing, over = browser.run(WATCH, index)
            assert [v['at'] for v in playing] == list(range(over['count'])), (name, playing)
            assert over['done'] == over['count'] and not over['outlined'] and over['at'] == -1
            assert browser.snapshot()['stack'] == ['Base'] and not browser.snapshot()['held']
            for view in playing:
                assert view['act'] and view['result'] and view['done'] == view['at'], (name, view)
                if not view['leaving']:
                    assert not view['outlined'] and not view['arrows']
                    continue
                assert view['target'] and all(c == RED for _, c in view['outlined']), (name, view)
                if view['act'] == 'Push both sticks out':
                    assert view['arrows'] == 2, (name, view)
            exits = [v for v in playing if v['leaving']]
            wanted = expected(controller, variant, LAYERS.get(name))
            if wanted and exits:
                controls = {c for c, _ in exits[0]['outlined']}
                assert controls and controls <= wanted, (name, controls, wanted)
        show(browser, False)
        print(f'PASS: {len(titles)} isolated demonstrations on {controller}', flush=True)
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
    browser.js("document.querySelector('#show-exits').focus()")
    browser.keys('\ue00d')
    browser.wait(lambda: browser.js("return document.querySelector('#routes').hidden"), 'collapse exits')
    browser.js("document.querySelector('#show-exits').focus()")
    browser.keys('\ue00d')
    browser.wait(lambda: not browser.js("return document.querySelector('#routes').hidden"), 'expand exits')
    browser.js("document.querySelector('#reset').focus()")
    browser.keys('\ue004')
    browser.wait(lambda: marked() == ['switch/left_bumper'], 'keyboard release preview')
    browser.keys('\ue004')
    browser.wait(lambda: marked() == ['joystick', 'right_joystick'], 'keyboard stick preview')
    browser.keys('\ue00c')
    assert not marked()
    show(browser)
    show(browser, False)
    assert browser.snapshot()['stack'] == before
    fresh(browser)
    print('PASS: direct transitions, touch and slide preview without executing the exit', flush=True)


def walked(browser):
    show(browser)
    browser.js('''const p=document.querySelector('#scenes');p.value=[...p.options].find(o=>o.textContent==='Gyro Cursor').value;
        p.dispatchEvent(new Event('change')); document.querySelector('#scene-play').click()''')
    def step():
        return browser.text('#scene .step-info b')
    assert step().startswith('Step 1')
    browser.click('#scene .steps li:nth-child(4) button')
    assert step().startswith('Step 4') and 'Gyro' in browser.text('#scene .line span')
    browser.click('#scene-back')
    assert step().startswith('Step 3')
    browser.click('#scene-next')
    browser.wait(lambda: browser.text('#scene-play') == 'Play', 'auto-pause')
    browser.click('#scene-restart')
    assert step().startswith('Step 1') and browser.text('#scene-play') == 'Pause'
    browser.click('#scene-play')
    choose(browser, 'dse', 'alternative')
    assert browser.js("return !!document.querySelector('#demo-stage svg.dse') && !document.querySelector('#demo-stage svg.ibex')")
    show(browser, False)
    print('PASS: step, pause, restart and change controller', flush=True)


def roomy(sizes, touch=False):
    def part(browser):
        for width, height in sizes:
            browser.size(width, height, touch=touch)
            show(browser)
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
