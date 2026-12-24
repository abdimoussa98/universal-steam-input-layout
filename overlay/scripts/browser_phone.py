"""The page on a phone, played with real touches: they go through the browser's own scrolling, as a thumb's do."""
import time

from browser_labels import choose
from browser_page import A, L1, engine, held, tapped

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
      return [scrollX, scrollY, demoPage.find('#stage').scrollLeft, x, y].map(Math.round)''')


def seen(browser, target):
    """Whether a finger that comes down in the middle of this would touch it."""
    return browser.js('''const [x, y] = demoPage.at(arguments[0]);
      return x > 0 && x < innerWidth && demoPage.find(arguments[0]).contains(document.elementFromPoint(x, y))''', target)


def side(browser, name):
    browser.js('[...demoPage.find("#sides").children].find(node => node.textContent === arguments[0]).click()', name)
    browser.wait(lambda: browser.js('return demoPage.find("#sides [aria-pressed=true]").textContent') == name, f'the {name} side is up')
    browser.run('await demoPage.settled(demoPage.find("#stage"))')


def sides(browser):
    """Upright, one side of the controller fills the screen. The buttons and a swipe on the body bring the other."""
    browser.size(*UPRIGHT, touch=True)
    for controller, stops in (('ibex', 2), ('neptune', 2), ('dse', 3)):
        choose(browser, controller, 'default')
        fresh(browser)
        assert browser.js('return [...demoPage.find("#sides").children].filter(node => !node.hidden).length') == stops, controller
        side(browser, 'Right')
        assert seen(browser, A) and not seen(browser, UP), f'{controller}: the right side is up'
        browser.tap(A)
        browser.wait(lambda: text(browser) == 'f', f'{controller}: A plays')
        side(browser, 'Left')
        browser.tap(UP)
        browser.wait(lambda: text(browser) == 'f1', f'{controller}: up plays')
    choose(browser, 'ibex', 'default')
    side(browser, 'Left')
    # Below the pad there is only the body.
    x, y = browser.js('''const box = demoPage.find('pad:left_trackpad').getBoundingClientRect(); return [box.right - 30, box.bottom + 14]''')
    browser.drag([x, y], [x - 260, y])
    browser.fingers('touchEnd')
    browser.wait(lambda: browser.js('return demoPage.find("#sides [aria-pressed=true]").textContent') == 'Right', 'a swipe on the body brings the other side')
    print('PASS: upright, one side fills the screen, and the other is a tap or a swipe away on every controller', flush=True)


def thumbs(browser):
    """Touches on controls play them, and never scroll, select or zoom the page."""
    browser.size(*UPRIGHT, touch=True)
    choose(browser, 'ibex', 'default')
    side(browser, 'Left')
    fresh(browser)
    pad = 'pad:left_trackpad'
    middle, out = browser.at(pad, -.5, .3), browser.js('return demoPage.at(arguments[0], .75, .3)', pad)
    before = still(browser)

    def stays():
        assert still(browser) == before, f'the page moved from {before} to {still(browser)}'
    browser.drag(middle, out)
    browser.fingers('touchEnd')
    browser.wait(lambda: tapped(browser) == ['RETURN'], f'a swipe right sends Enter, not {tapped(browser)}')
    stays()
    middle, down = browser.at(CLICK), browser.js('return demoPage.at(arguments[0], 0, 1)', STICK)
    before = still(browser)
    browser.drag(middle, down)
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
    x, y = browser.js('''const box = demoPage.find('[data-map=left_trackpad] [data-way="2"]').getBoundingClientRect(); return [box.right + 7, box.y + box.height / 2]''')
    browser.fingers('touchStart', [x, y])
    browser.fingers('touchEnd')
    browser.wait(lambda: tapped(browser)[-1:] == ['DOWN_ARROW'], f'a fingertip beside a key of the pad means the key, not {tapped(browser)}')
    print('PASS: thumbs swipe a pad, push a stick from its middle, click it and hit a small key, and the page stays put', flush=True)


def keeping(browser):
    """One hand is enough: a button can be told to stay, on one side, for a press on the other."""
    browser.size(*UPRIGHT, touch=True)
    choose(browser, 'ibex', 'default')
    side(browser, 'Left')
    fresh(browser)
    browser.tap('#keep')
    browser.tap(L1)
    browser.wait(lambda: held(browser) == ['switch/left_bumper'], 'L1 stays')
    assert browser.js('return demoPage.find("#keep").getAttribute("aria-pressed")') == 'false', 'it counts once'
    side(browser, 'Right')
    browser.tap(A)
    browser.wait(lambda: text(browser) == 'g', 'A under L1')
    side(browser, 'Left')
    browser.tap(L1)
    browser.wait(lambda: held(browser) == [], 'a tap lets it go')
    print('PASS: a kept button holds while the other side is played, and a tap lets it go', flush=True)


def watching(browser):
    """A gesture asked for further down the page plays where it can be seen."""
    browser.size(*UPRIGHT, touch=True)
    choose(browser, 'ibex', 'default')
    side(browser, 'Left')
    fresh(browser)
    recipe = browser.js('return [...document.querySelectorAll("#recipes button")].findIndex(node => node.textContent === "Circle to scroll")')
    browser.tap(f'[data-recipe="{recipe}"]')
    browser.wait(lambda: seen(browser, 'pad:right_trackpad'), 'the right pad comes into view as it is played')
    print('PASS: a gesture that plays by itself brings its side of the drawing into view', flush=True)


def turning(browser):
    """Sideways, all of the controller is in view and stays there. What is held stays held through a turn."""
    browser.size(*UPRIGHT, touch=True)
    choose(browser, 'neptune', 'default')
    side(browser, 'Left')
    fresh(browser)
    browser.tap('#keep')
    browser.tap(L1)
    browser.wait(lambda: held(browser) == ['switch/left_bumper'], 'L1 stays')
    browser.size(*SIDEWAYS, touch=True)
    out = '''return [...document.querySelectorAll('[data-control],[data-stick],[data-pad]')].map(node => [node.dataset, node.querySelector('.face,.well').getBoundingClientRect()])
      .filter(([, box]) => box.x < 0 || box.y < 0 || box.right > innerWidth || box.bottom > innerHeight).map(([data]) => Object.values(data)[0])'''
    assert held(browser) == ['switch/left_bumper'] and browser.js('return demoPage.find(arguments[0]).hasAttribute("data-kept")', L1), 'L1 is still held after a turn'
    for controller in ('neptune', 'dse', 'ibex'):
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
        for controller in ('ibex', 'dse'):
            choose(browser, controller, 'default')
            moved = browser.run('''const top = () => Math.round(demoPage.find('.controller').getBoundingClientRect().y), out = [];
              demoPage.find('#reset').click(); demoClock.begin(); await demoPage.frames(2);
              const at = top();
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
    for check in (sides, thumbs, keeping, watching, turning, calm):
        check(browser)
