"""Guide playback shows alternatives. Only explicit previews outline the live controller."""
import json
from pathlib import Path

from browser_labels import choose
from browser_page import fresh
from browser_look import SIDEWAYS, SIZES, TABLET, UPRIGHT

EXITS = {(e['controller'], e.get('gyro', 'always'), e['variant']): e
         for e in json.loads((Path(__file__).resolve().parents[1] / 'tests/fixtures/demo-exits.json').read_text())}
# The groups on the page and the layer, by its name in the layout, that each gesture is about.
GROUPS = {
    'Held layers': {'Mod 0': 'Modifier 0', 'Mod 1': 'Modifier 1', 'Mod 2': 'Modifier 2', 'Fn': 'Fn Layer',
                        'Held Gyro': 'Held Gyro', 'Held Gyro Cursor': 'Held Gyro Cursor',
                    'Center Click': None, 'Mouse Buttons': None, 'Arrow Keys': None},
    'Stateful layers': {mode: mode for mode in ('Gyro', 'Gyro Cursor', 'Steering', 'Gamepad', 'Menu')},
    'Button gestures': {},
    'Trackpad gestures': dict.fromkeys(('Swipe for keys', 'Mouse movement', 'Circular scroll')),
}
# Those are about a layer too, but one that is over with the gesture: the page may sort them either way.
LAYERS = {**GROUPS['Held layers'], **GROUPS['Stateful layers'], 'Tap, then hold': 'Scroll Down', 'Circular scroll': 'Circular Scroll'}
MODES = set(GROUPS['Stateful layers'])
SINGLE = {'Held Gyro', 'Center Click', 'Mouse Buttons', 'Arrow Keys', 'Circular scroll', 'Mouse movement'}
LACKS = {'dse': SINGLE, 'generic': SINGLE | {'Swipe for keys'}}
LAYOUTS = tuple(which for which in (('ibex', 'default'), ('neptune', 'default'), ('dse', 'alternative'), ('generic', 'default')) if (which[0], "always", which[1]) in EXITS)
RED = 'rgb(255, 77, 94)'

def expected(controller, variant, layer, alternate=False, gyro="always"):
    """Every control that has a part in a way out of this layer."""
    modifiers = ('left_trigger/edge', 'right_trigger/edge') if variant == 'alternative' else ('switch/left_bumper', 'switch/right_bumper')
    both, found = {'sticks': ('joystick', 'right_joystick'), 'modifiers': modifiers}, set()
    fixture = EXITS[controller, gyro, variant]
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
          [g.querySelector(':scope > button > span:first-child').textContent,[...g.querySelectorAll('[data-scene]')].map(o=>o.firstChild.textContent)])'''))
        expected_groups = ['Stateful layers', 'Held layers', 'Button gestures', 'Trackpad gestures']
        assert list(groups) == (expected_groups[:-1] if controller == 'generic' else expected_groups), groups
        assert len(groups['Button gestures']) == 6
        assert not browser.js("return !!document.querySelector('#scene-choices,#all-gestures')")
        for title, wanted in GROUPS.items():
            missing = set(wanted) - set(groups.get(title, [])) - LACKS.get(controller, set())
            assert not missing, (controller, title, missing)
        assert not browser.js("return !!document.querySelector('.play #scenes')")
    print('PASS: the Guide groups the scenes supported by each controller', flush=True)


WATCH = '''
const {frames, find} = demoPage, [index, side] = args, pick = find('#scenes'), speed = find('#demo-speed');
demoClock.begin();
try {
  speed.value = 6; speed.dispatchEvent(new Event('input'));
  const row = pick.querySelectorAll('[data-scene]')[index];
  const choice = row.matches('button') ? row : row.nextElementSibling.children[side];
  if (choice.hasAttribute('aria-current')) find('#scene-restart').click();
  else choice.click();
  if (!choice.hasAttribute('aria-current')) throw new Error('Unselected');
  if (pick.querySelectorAll('[aria-current]').length !== 1) throw new Error('Multiple selections');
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
        getComputedStyle(n.querySelector(':scope > .face, :scope > .well')).stroke, n.dataset.exit]);
      const arrows = document.querySelectorAll('#demo-stage .direction:not([display])').length;
      const line = find('#scene .line');
      for (const pad of document.querySelectorAll('#demo-stage .pad-map')) {
        const labels = [...pad.querySelectorAll('[data-side]')].map(e=>e.dataset.side);
        if (new Set(labels).size !== labels.length) throw new Error('Stale swipe text');
      }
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
        titles = browser.js('''return [...document.querySelectorAll('#scenes [data-scene]')].map(row=>
           [row.firstChild.textContent, row.matches('button') ? 0 : row.nextElementSibling.children.length])''')
        routes = [(i, name, side) for i, (name, count) in enumerate(titles) for side in range(count or 1)]
        if controller in ('ibex', 'neptune'):
            assert len(routes) == 52, titles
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
                assert view['target'] and all(c == (RED if kind == 'taken' else 'rgb(200, 121, 131)')
                                              for _, c, kind in view['outlined']), (name, view)
                if name == 'Steering':
                    assert view['vertical'] == 2 and not view['arrows'], view
                if view['act'] == 'Push both sticks out':
                    assert view['arrows'] == 2, (name, view)
            exits = [v for v in playing if v['leaving']]
            layer = 'Scroll Up' if name == 'Tap, then hold' and side else LAYERS.get(name)
            alternate = side == 0 if name == 'Held Gyro' else side == 1
            wanted = expected(controller, variant, layer, alternate)
            if wanted and exits:
                controls = {c for c, _, _ in exits[0]['outlined']}
                assert controls == wanted, (name, controls, wanted)
        inspect_routes(browser, controller)
        show(browser, False)
        print(f'PASS: {len(routes)} isolated demonstrations on {controller}', flush=True)
    return part


def inspect_routes(browser, controller):
    """Check complete groups separately from the bright, demonstrated action."""
    browser.run("""
      const {find,frames} = demoPage;
      const check = (ok,message)=>{if(!ok)throw Error(message)};
      const marks = () => [...document.querySelectorAll('#demo-stage [data-exit=taken]')]
        .map(n=>n.dataset.control||n.dataset.stick||n.dataset.pad);
      const box=find('#scene-exits'), caption=()=>find('#scene .line').textContent;
      const keyButtons=()=>[...box.querySelectorAll('.exit-keys:not([hidden]) button')];
      const visit = path => {
        find('[data-path="gestures/'+path+'"]').click();
        find('#scene .steps [data-part=leave] button').click();
        check(!box.hidden,path);
      };
      for(const side of ['left','right']){
        visit('held/temp/'+side);
        const count=box.querySelectorAll('.exit-options button').length;
        check(count===5,'count '+count);
        const press = kind=>{
          box.querySelector('.exit-tools button')?.click();
          box.querySelector('[data-kind='+kind+']').click();
        };
        press('press');
        check(marks().length===8 && keyButtons().length===8,'missing actions');
        const key=args[0]==='dse'?'Cross':'A';
        keyButtons().find(b=>b.textContent===key).click();
        check(caption().includes('Press '+key) && caption().includes('sends '+(side==='left'?'G':'H')),'binding '+caption());
        check(marks().join()==='button_diamond/button_a','wrong face button');
        const play = box.querySelector('.exit-play');
        play.click();
        check(play.disabled && play.textContent==='Playing','exit did not start');
        const speed=find('#demo-speed');
        speed.dispatchEvent(new Event('input'));
        await frames(2);
        if(side==='left'){
          for(let i=0;i<250 && play.disabled;i++)await frames(1);
          check(!play.disabled && caption().includes('Press '+key),'did not restore step');
        }
        press('hold');
        check(caption().includes('Mod 2') && marks().length===1,'opposite');
        press('release');
        check(marks().length===1,'release');
        press('sticks');
        check(marks().length===2,'sticks');
        find('#scene-next').click();
        check(box.querySelectorAll('.exit-row').length===1 && find('#scene .step-info span').textContent==='Exit Mod '+(side==='left'?0:1),'stale step');
      }
      for(const path of ['stateful/gamepad/right','stateful/menu/left','stateful/steering','held/mod2/right']){
        visit(path);
        const count=box.querySelectorAll('.exit-row').length;
        for(let i=0;i<count;i++){
          box.querySelectorAll('.exit-row')[i].click();
          for(const key of keyButtons()){
            key.click();
            check(marks().length===2,'missing pair '+key.textContent);
          }
          box.querySelector('.exit-tools button').click();
        }
      }
      visit('held/temp/left');
      find('#scene-play').click();
      box.querySelector('[data-kind=press]').click();
      check(find('#scene-play').textContent==='Play' && marks().length===8,'selection must pause and preview');
      find('#scene-play').click();
      check(marks().join()==='joystick,right_joystick','resume restores the script');
      find('#scene-restart').click();
      check(box.hidden && !marks().length,'stale preview');
      await frames(1);
    """,controller)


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
    browser.wait(lambda: browser.js("return document.querySelector('#routes [data-kind=sticks] span')?.textContent") == 'Push both sticks out', 'two exits')
    before = browser.snapshot()['stack']
    def marked():
        return browser.js('''return [...document.querySelectorAll('#stage [data-exit]')].map(n=>n.dataset.control||n.dataset.stick)''')
    assert not marked()
    sticks = browser.at('#routes [data-kind=sticks]')
    browser.fingers('touchStart', sticks)
    browser.wait(lambda: marked() == ['joystick', 'right_joystick'], 'both sticks only')
    assert browser.js("return document.querySelectorAll('#stage .direction:not([display])').length") == 2
    browser.fingers('touchCancel')
    browser.run('await demoPage.frames(2)')
    assert not marked() and browser.snapshot()['stack'] == before, 'cancel without playing'
    browser.tap('#routes [data-kind=release]')
    browser.wait(lambda: marked() == ['switch/left_bumper'], 'release only')
    assert browser.snapshot()['stack'] == before, 'selection alone never plays'
    browser.tap('#routes .exit-tools button')
    browser.js("document.querySelector('#show-exits').focus()")
    browser.keys('\ue00d')
    browser.wait(lambda: browser.js("return document.querySelector('#routes').hidden"), 'collapse exits')
    assert browser.text('#show-exits .control-action') == 'Show'
    browser.js("document.querySelector('#show-exits').focus()")
    browser.keys('\ue00d')
    browser.wait(lambda: not browser.js("return document.querySelector('#routes').hidden"), 'expand exits')
    assert browser.text('#show-exits .control-action') == 'Hide'
    browser.js("document.querySelector('#show-exits').focus()")
    browser.keys('\ue004')
    browser.wait(lambda: marked() == ['joystick', 'right_joystick'], 'keyboard stick preview')
    browser.keys('\ue004')
    browser.wait(lambda: len(marked()) == 8, 'keyboard cluster preview')
    browser.keys('\ue00c')
    assert not marked()
    show(browser)
    show(browser, False)
    assert browser.snapshot()['stack'] == before
    browser.tap('#routes [data-kind=press]')
    browser.tap('#routes .exit-keys [aria-label="Press Y"]')
    browser.run('await demoPage.frames(3)')
    assert marked() == ['button_diamond/button_y'], 'keep the selected key outlined after touchend'
    browser.keys('\ue00c')
    browser.tap('#routes [data-kind=sticks]')
    browser.tap('#routes .exit-play')
    browser.wait(lambda: browser.text('#rail-title') == 'Mod 0', 'two sticks leave Mod 0 held')
    assert 'switch/left_bumper' in browser.snapshot()['held']
    browser.tap('#routes [data-kind=release]')
    browser.tap('#routes .exit-play')
    browser.wait(lambda: 'switch/left_bumper' not in browser.snapshot()['held'], 'release the latch')
    fresh(browser)
    browser.tap('layer:steering')
    browser.wait(lambda: browser.js("return !!document.querySelector('#routes [data-kind=vertical]')"), 'Steering exits')
    browser.fingers('touchStart', browser.at('#routes [data-kind=vertical]'))
    browser.wait(lambda: browser.js("return document.querySelectorAll('#stage .deflect:not([display])').length") == 2, 'vertical cues')
    browser.fingers('touchEnd')
    assert browser.snapshot()['mode'] == 'Steering'
    browser.tap('#routes .exit-play')
    browser.wait(lambda: browser.snapshot()['mode'] == 'Base', 'play the vertical exit')
    fresh(browser)
    print('PASS: touch previews, two-stick and Steering exits, and intentional playback', flush=True)


def walked(browser):
    show(browser)
    def browse(group):
        browser.tap('#lesson-row')
        toggle = f'#scenes [data-group={group}] > button'
        if browser.js('return demoPage.find(arguments[0]).getAttribute("aria-expanded") !== "true"', toggle):
            browser.tap(toggle)
    browse('stateful')
    browser.tap('#scenes [data-tone=cursor]')
    assert browser.text('#scene-play') == 'Play'
    assert browser.js("return !demoPage.find('#lesson-list').checkVisibility() && demoPage.find('#gestures').checkVisibility()")
    browse('stateful')
    browser.tap('#scenes [data-tone=cursor]')
    assert browser.js("return !demoPage.find('#gestures').hidden")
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
    browse('stateful')
    assert browser.js("return [...document.querySelectorAll('[data-tone=gamepad] + .shortcuts button')].map(b=>b.textContent)") == [
        'Create + L3', 'Options + R3']
    browser.js("const speed = demoPage.find('#demo-speed'); speed.value = 3; speed.dispatchEvent(new Event('input'))")
    browser.tap('[data-path="gestures/stateful/gamepad/left"]')
    browser.tap('#scene-play')
    browse('stateful')
    browser.tap('[data-path="gestures/stateful/gamepad/right"]')
    assert step().startswith('Step 1') and browser.text('#scene-play') == 'Play'
    assert browser.js("return demoPage.find('#demo-speed').value") == '3'
    assert browser.text('#scene .line b') == 'Hold Options, click R3'
    browser.tap('#scene-next')
    browser.tap('#scene-next')
    assert browser.text('#scene .line b') == 'Press Cross'
    browser.tap('#lesson-row')
    browser.tap('[data-topic=trackpads] > button')
    browser.tap('[data-path=touchpad]')
    browser.wait(lambda: browser.js("return demoPage.find('#watch-swipe').checkVisibility()"), 'Edge instructions')
    assert browser.js("return [...document.querySelectorAll('#touchpad-swipes a')].map(a=>a.textContent)") == [
        'Swipe up · Tab', 'Swipe right · Enter', 'Swipe down · Backspace', 'Swipe left · Escape']
    assert 'Mute for Middle click' in browser.text('#touchpad-click')
    browser.tap('#watch-swipe')
    browser.wait(lambda: browser.text('#scene-title') == 'Swipe for keys', 'single-pad lesson')
    assert browser.js("return document.querySelectorAll('[data-tone=arrow] + .shortcuts button').length === 4 && demoPage.find('#gestures').checkVisibility()")
    show(browser, False)
    print('PASS: step, pause, restart and change controller', flush=True)


def linked(browser):
    """Follow each Hold to its matching layer step, and come back to the exact shortcut."""
    for width in (1320, 390):
        browser.size(width, 844, touch=width < 800)
        choose(browser, 'ibex', 'default')
        show(browser)
        browser.js("""
            const btn = document.querySelector('#scenes [data-group=buttons] > button');
            if (btn.getAttribute('aria-expanded') !== 'true') btn.click();
            btn.click();
            if (btn.getAttribute('aria-expanded') !== 'false') throw new Error('group stayed open');
            btn.click();
        """)
        visited = browser.run("""
            const find = s => document.querySelector(s), click = s => find(s).click();
            const speed = find('#demo-speed');
            const rows = document.querySelectorAll('#scenes [data-group=buttons] [data-scene]');
            const visited = [];
            for (const row of rows) {
                if (row.nextElementSibling.hidden) row.click();
                const [tap, repeat, hold] = row.nextElementSibling.children;
                tap.click();
                if (find('#scene-note button')) throw new Error('unrelated lesson');
                repeat.click();
                if (find('#scene-note button')) throw new Error('unrelated repeat');
                hold.click();
                const layer = hold.querySelector('small').textContent;
                const beats = document.querySelectorAll('#scene .steps li').length;
                if (beats !== (layer === 'Menu' ? 3 : 2)) throw new Error('extra action on hold ' + layer);
                const act = find('#scene .line b').textContent;
                speed.value = 3; speed.dispatchEvent(new Event('input'));
                click('#scene-next');
                const before = find('#scene .line').textContent;
                click('#scene-note button');
                if (find('#scene-title').textContent !== layer || !find('.step-info span').textContent.startsWith('Use '))
                    throw new Error('wrong layer step ' + layer);
                click('#scene-restart');
                if (find('#scene .line b').textContent !== act) throw new Error('wrong hand ' + act);
                speed.value = 6; speed.dispatchEvent(new Event('input'));
                click('#scene-note button');
                for (let i=0; i<90 && !hold.hasAttribute('aria-current'); i++) await demoPage.frames(1);
                if (find('#scene .line').textContent !== before || !hold.hasAttribute('aria-current') ||
                    speed.value !== '3' || find('#scene-play').textContent !== 'Play') throw new Error('lost ' + act);
                visited.push(layer);
            }
            return visited;
        """)
        assert visited == ['Mod 0', 'Mod 1', 'Fn', 'Fn', 'Menu', 'Menu'], visited
        browser.js("document.querySelector('#demo-speed').value=4")
        show(browser, False)
    print('PASS: all six Hold links restore the hand, step and speed on desktop and mobile', flush=True)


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
        # Compare at the actual player width. On a phone the inline list has its own padding.
        show(browser)
        size = browser.js("return demoPage.find('#demo-stage').clientWidth")
        show(browser, False)
        browser.js("""const stage = demoPage.find('#stage');
          stage.style.width=arguments[0]+'px'; stage.style.height=arguments[0]*476/530+'px'; stage.style.flex='none';
          window.dispatchEvent(new Event('resize'))""", size)
        browser.run('await document.fonts.ready; await demoPage.frames(6)')
        live = browser.js(geometry, '#stage')
        show(browser)
        browser.wait(lambda: browser.js("return !!document.querySelector('#demo-stage .controller')"), 'lesson')
        assert browser.text('#scene-title') == 'Gyro'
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
            for controller, variant in LAYOUTS:
                choose(browser, controller, variant)
                ok = browser.js('''const r = document.querySelector('#demo-stage .controller').getBoundingClientRect();
                    const scene = document.querySelector('#scene').getBoundingClientRect();
                    const controls = document.querySelector('.walk').getBoundingClientRect();
                    return document.documentElement.scrollWidth<=innerWidth && r.width>0 && r.left>=-1 && r.right<=innerWidth+1 &&
                      scene.bottom <= r.top && controls.top >= r.bottom && Math.abs((r.left+r.right-controls.left-controls.right)/2)<=1''')
                assert ok, (width,height,controller)
            show(browser, False)
        print('PASS: Guide drawing fits', sizes, flush=True)
    return part
