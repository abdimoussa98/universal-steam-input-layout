"""The page on a phone, played with real touches: they go through the browser's own scrolling, as a thumb's do."""
import time

from browser_labels import choose, shown
from browser_page import A, L1, engine, held, soon, tapped

UPRIGHT, SIDEWAYS = (390, 664), (844, 340)
UP, CLICK, STICK = 'control:dpad/dpad_north', 'control:joystick/click', 'stick:joystick'


def fresh(browser):
    browser.tap('#reset')
    browser.js('demoPage.speed(1)')
    browser.wait(lambda: engine(browser, 'held') == [] and engine(browser, 'output', 'events') == [], 'a fresh start')


def text(browser):
    return engine(browser, 'output', 'text')


def still(browser):
    """Where the page and its drawing are."""
    return browser.js('''const {x, y} = demoPage.find('.controller').getBoundingClientRect();
      return [scrollX, scrollY, x, y].map(Math.round)''')


def seen(browser, target):
    """Whether a finger that comes down in the middle of this would touch it."""
    return browser.js('''const [x, y] = demoPage.at(arguments[0]);
      return x > 0 && x < innerWidth && demoPage.find(arguments[0]).contains(document.elementFromPoint(x, y))''', target)


def whole(browser):
    """Upright, all of the controller is on the screen at once, and a fingertip beside a small key still means that key."""
    browser.size(*UPRIGHT, touch=True)
    for controller in shown(browser):
        choose(browser, controller, 'default')
        fresh(browser)
        browser.at(UP)
        assert seen(browser, A) and seen(browser, UP), f'{controller}: both sides are on the screen'
        browser.tap(A)
        browser.wait(lambda: text(browser) == 'f', f'{controller}: A plays')
        browser.tap(UP)
        browser.wait(lambda: text(browser) == 'f1', f'{controller}: up plays')
        x, y = browser.js("const box = demoPage.face(demoPage.find(arguments[0]).firstChild).getBoundingClientRect(); return [box.x + box.width / 2, box.bottom + 7]", A)
        browser.fingers('touchStart', [x, y])
        browser.wait(lambda: held(browser) == ['button_diamond/button_a'], f'{controller}: a fingertip that lands beside A means A')
        browser.fingers('touchEnd')
        browser.wait(lambda: text(browser) == 'f1f', f'{controller}: and plays it')
    choose(browser, 'ibex', 'default')
    print('PASS: upright, all of each controller is on the screen, and a finger beside a key plays it', flush=True)


def thumbs(browser):
    """Touches on controls play them, and never scroll, select or zoom the page."""
    browser.size(*UPRIGHT, touch=True)
    choose(browser, 'ibex', 'default')
    fresh(browser)
    browser.tap('[data-pointer=both]')
    browser.tap('#tool')
    assert browser.js("return demoPage.find('#tool').getAttribute('aria-pressed')") == 'true'
    pad = 'pad:left_trackpad'
    middle, out = browser.at(pad, -.5, .3), browser.js('return demoPage.at(arguments[0], .75, .3)', pad)
    before = still(browser)

    def stays():
        assert still(browser) == before, f'the page moved from {before} to {still(browser)}'
    browser.drag(middle, out)
    browser.fingers('touchEnd')
    browser.run('await demoPage.frames(3)')
    assert 'RETURN' not in tapped(browser), 'to click, a finger that slides over a pad swipes nothing'
    stays()
    fresh(browser)
    browser.tap('[data-pointer=touch]')
    middle, out = browser.at(pad, -.5, .3), browser.js('return demoPage.at(arguments[0], .75, .3)', pad)
    before = still(browser)
    browser.drag(middle, out)
    browser.fingers('touchEnd')
    browser.wait(lambda: tapped(browser) == ['RETURN'], f'a swipe right sends Enter, not {tapped(browser)}')
    stays()
    browser.tap('[data-pointer=click]')
    middle, down = browser.at(CLICK), browser.js('return demoPage.at(arguments[0], 0, 1)', STICK)
    before = still(browser)
    browser.drag(middle, down, steps=3)  # At once: one that waits clicks.
    browser.wait(lambda: engine(browser, 'output', 'down') == ['S'], 'a thumb pushes the stick from its middle')
    browser.fingers('touchEnd')
    browser.wait(lambda: engine(browser, 'output', 'down') == [], 'and lets it spring back')
    stays()
    assert 'q' not in text(browser), 'pushing a stick is no click'
    browser.tap(CLICK)
    browser.wait(lambda: text(browser)[-1:] == 'q', 'a tap on its middle clicks it')
    # The layout itself drops a quick press of the pad while the stick's double tap is still open.
    browser.wait(lambda: engine(browser, 'stack') == ['Base'], 'the double tap window is over')
    browser.at(pad)
    x, y = browser.js('return demoPage.at(arguments[0], .2, .985)', pad)   # on its rim, where no key is
    browser.fingers('touchStart', [x, y])
    browser.fingers('touchEnd')
    browser.wait(lambda: tapped(browser)[-1:] == ['DOWN_ARROW'], f'a fingertip beside a key of the pad means the key, not {tapped(browser)}')
    print('PASS: thumbs swipe a pad, push a stick from its middle, click it and hit a small key, and the page stays put', flush=True)


def keeping(browser):
    """One hand is enough: a button can be told to stay while another is pressed."""
    browser.size(*UPRIGHT, touch=True)
    choose(browser, 'ibex', 'default')
    fresh(browser)
    browser.tap('#keep')
    browser.tap(L1)
    browser.wait(lambda: held(browser) == ['switch/left_bumper'], 'L1 stays')
    assert browser.js('return demoPage.find("#keep").getAttribute("aria-pressed")') == 'false', 'it counts once'
    browser.tap(A)
    browser.wait(lambda: text(browser) == 'g', 'A under L1')
    browser.tap(L1)
    browser.wait(lambda: held(browser) == [], 'a tap lets it go')
    print('PASS: a kept button holds while another is played, and a tap lets it go', flush=True)


def aiming(browser):
    """One finger taps a stick twice, which has the gyro on, and then drags the controller by its body. A finger that stays
    on the stick leaves the body to another. To click, a finger on the body scrolls the page as anywhere."""
    browser.size(*UPRIGHT, touch=True)
    choose(browser, 'ibex', 'default')
    fresh(browser)
    browser.tap('[data-pointer=touch]')
    stick = browser.at('stick:right_joystick')
    before = still(browser)[:2]
    body = browser.js('return demoPage.at(".controller", 0, .3)')

    def moved():
        return engine(browser, 'output', 'pointer')[0]
    soon(browser, *[lambda: browser.fingers('touchStart', stick), lambda: browser.fingers('touchEnd')] * 2)
    browser.wait(lambda: browser.text('#gyro-state') == 'Held Gyro · right', 'a double tap has the gyro on')
    browser.drag(body, [body[0] + 50, body[1] - 30])
    browser.wait(lambda: moved() > 0 and 'rotate' in browser.js('return demoPage.find(".body").style.transform'), 'and one finger on the body aims')
    browser.fingers('touchEnd')
    browser.wait(lambda: browser.js('return demoPage.find(".body").style.transform') == '', 'it settles')
    assert still(browser)[:2] == before, 'the page stays'
    fresh(browser)
    browser.fingers('touchStart', stick)
    browser.fingers('touchEnd')
    browser.fingers('touchStart', stick)
    browser.wait(lambda: browser.text('#gyro-state') == 'Held Gyro · right', 'a finger that comes back to the stick has the gyro on')
    browser.fingers('touchStart', None, body)
    for i in range(1, 7):
        browser.fingers('touchMove', None, [body[0] + 8 * i, body[1]])
        time.sleep(0.016)
    browser.wait(lambda: moved() > 0, 'a second finger on the body aims')
    time.sleep(.5)  # That was no tap.
    browser.fingers('touchEnd')
    browser.wait(lambda: engine(browser, 'held') == [], 'both are gone')
    assert still(browser)[:2] == before, 'the page stays'
    browser.tap('[data-pointer=click]')
    fresh(browser)
    body = browser.js('return demoPage.at(".controller", 0, .3)')
    browser.drag(body, [body[0], body[1] - 120])
    browser.fingers('touchEnd')
    browser.wait(lambda: browser.js('return scrollY') > before[1] + 40, 'to click, the page scrolls under a finger on the body')
    print('PASS: a double tap on a stick has the gyro on, and a finger on the body then aims, or another beside one that stays', flush=True)


def watching(browser):
    """Playback belongs to the Guide. A tap on its drawing cannot press a button."""
    browser.size(*UPRIGHT, touch=True)
    choose(browser, 'ibex', 'default')
    fresh(browser)
    browser.js("location.hash='gestures'")
    browser.wait(lambda: browser.js("return !!document.querySelector('#demo-stage .controller')"), 'Guide demo')
    browser.js("[...document.querySelectorAll('#scenes [data-scene]')].find(o=>o.textContent==='Circle to scroll').click()")
    browser.tap('#scene-play')
    browser.tap('#demo-stage')
    assert browser.snapshot()['held'] == [] and browser.snapshot()['stack'] == ['Base']
    browser.js("location.hash=''")
    browser.wait(lambda: browser.js("return !document.querySelector('.play').hidden"), 'back to Playground')


def turning(browser):
    """Sideways, all of the controller is in view and stays there. What is held stays held through a turn."""
    browser.size(*UPRIGHT, touch=True)
    choose(browser, 'neptune', 'default')
    fresh(browser)
    browser.tap('#keep')
    browser.tap(L1)
    browser.wait(lambda: held(browser) == ['switch/left_bumper'], 'L1 stays')
    browser.size(*SIDEWAYS, touch=True)
    out = '''return [...document.querySelectorAll('[data-control],[data-stick],[data-pad]')].map(node => [node.dataset, node.querySelector('.face,.well').getBoundingClientRect()])
      .filter(([, box]) => box.x < 0 || box.y < 0 || box.right > innerWidth || box.bottom > innerHeight).map(([data]) => Object.values(data)[0])'''
    assert held(browser) == ['switch/left_bumper'] and browser.js('return demoPage.find(arguments[0]).hasAttribute("data-kept")', L1), 'L1 is still held after a turn'
    for controller in shown(browser, 'neptune', 'dse', 'generic', 'ibex'):
        choose(browser, controller, 'default')
        browser.run('await demoPage.frames(3)')
        assert browser.js(out) == [], f'{controller}: off the screen are {browser.js(out)}'
        browser.js('scrollTo(0, document.documentElement.scrollHeight)')
        browser.run('await demoPage.frames(2)')
        assert browser.js('return scrollY') > 200 and browser.js(out) == [], f'{controller}: it stays while the page scrolls'
        browser.js('scrollTo(0, 0)')
        fresh(browser)
        left, right = browser.js('return [demoPage.at(arguments[0]), demoPage.at(arguments[1])]', L1, A)
        browser.fingers('touchStart', left)
        browser.wait(lambda: held(browser) == ['switch/left_bumper'], 'one thumb on L1')
        time.sleep(.3)
        browser.fingers('touchStart', left, right)
        time.sleep(.05)
        browser.fingers('touchEnd', None, right)        # the second thumb lifts, and then the first
        browser.wait(lambda: held(browser) == ['switch/left_bumper'], 'only the thumb on L1 is left')
        browser.fingers('touchEnd')
        browser.wait(lambda: text(browser) == 'g', f'{controller}: two thumbs play a chord')
    print('PASS: sideways, all of each controller stays in view, two thumbs play a chord, and a turn keeps what is held', flush=True)


def calm(browser):
    """Nothing that is said of a press while it runs may push the drawing away from the finger."""
    for size in (UPRIGHT, (320, 460), (820, 1100)):
        browser.size(*size, touch=True)
        for controller in shown(browser, 'ibex', 'dse', 'generic'):
            choose(browser, controller, 'default')
            moved = browser.run('''const top = () => Math.round(demoPage.find('.controller').getBoundingClientRect().y), out = [];
              demoPage.find('#reset').click(); demoClock.begin(); await demoPage.frames(2);
              const at = top();
              for (const pointer of ['touch', 'click']) { await demoPage.mode(pointer); await demoPage.frames(2); if (top() !== at) out.push([pointer, top() - at]); }
              try {
                for (const control of ['switch/left_bumper', 'switch/button_menu', 'button_diamond/button_a', 'dpad/dpad_south']) {
                  for (const wait of [20, 200, 500]) { keybindApp.hold(control, 'test'); await demoPage.settle(wait); if (top() !== at) out.push([control, wait, top() - at]); }
                  keybindApp.let_go('test');
                  for (const wait of [20, 400]) { await demoPage.settle(wait); if (top() !== at) out.push([control, -wait, top() - at]); }
                }
              } finally { demoClock.end(); }
              return out;''')
            assert moved == [], f'{size} {controller}: the drawing moves: {moved}'
    print('PASS: the drawing stays where it is while presses run, on phones and a tablet', flush=True)


def touch(browser):
    for check in (whole, thumbs, keeping, aiming, watching, turning, calm):
        check(browser)
