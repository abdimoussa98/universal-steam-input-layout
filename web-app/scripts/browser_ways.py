"""Every way in: each kind of control on the drawing, by each kind of hand, to click and to touch, and what must come of it.

A control or a way to press it that has no line here fails the suite, so nothing new goes in untried."""
import time

from browser_page import choose, engine, fresh, mode, shown

# What can be seen to come of a move, while the hand is still down.
#   press    a button is held                click   a stick is pressed in        push   a pad is pressed
#   lean     a stick leans to where it goes  touch   a thumb is felt              swipe  a pad sends what a swipe does
#   turn     the drawing turns               gyro    the gyro is on and reads it
MOVES = ('press', 'drag', 'press, then drag')
# A button is under a thumb, or under a finger: the bumpers, the triggers and the back. To touch, the thumbs only rest.
CLICK = {
    'thumb': ('press', 'press', 'press'),
    'finger': ('press', 'press', 'press'),
    'cap': ('click', 'lean', 'click lean'),
    'ring': ('lean', 'lean', 'lean'),
    'pad': ('push', 'push', 'push'),
    'body': ('', '', ''),
}
TOUCH = {
    'thumb': ('', '', ''),
    'finger': ('press', 'press', 'press'),
    'cap': ('touch', 'touch', 'touch'),
    'ring': ('touch', 'touch', 'touch'),
    'pad': ('touch', 'touch swipe', 'touch swipe'),
    'body': ('', '', ''),
}
# The second touch of a double tap has the gyro on, and then the hand that rests on the stick aims.
AGAIN = {'cap': ('touch gyro', 'touch gyro turn', 'touch gyro turn'), 'ring': ('touch gyro', 'touch gyro turn', 'touch gyro turn')}
NUMB = {'cap': ('', '', ''), 'ring': ('', '', '')}  # The sticks of an Edge feel no touch. On a generic one nothing does, and there is no Touch to choose.
SCROLLS = {'body': ('', '', '')}  # A finger on the body scrolls the page, as anywhere else on it, unless it is there to touch.
# By keyboard, on what has the focus: the way in, and what comes of it.
KEYS = {
    'click': {'thumb': {' ': 'press'}, 'finger': {' ': 'press'}, 'cap': {' ': 'click'}, 'ring': {' ': 'click', 'arrow': 'lean'}, 'pad': {' ': 'push', 'arrow': 'push'}, 'body': {'arrow': ''}},
    'touch': {'thumb': {' ': ''}, 'finger': {' ': 'press'}, 'cap': {' ': 'touch', 'arrow': ''}, 'ring': {' ': 'touch', 'arrow': ''}, 'pad': {' ': 'touch', 'arrow': 'swipe'}, 'body': {'arrow': ''}},
}
WHERE = {'thumb': ('control:button_diamond/button_a', 0, 0), 'finger': ('control:switch/left_bumper', 0, 0), 'cap': ('control:joystick/click', 0, 0), 'ring': ('stick:joystick', .8, 0)}
PADS = {'ibex': 'left_trackpad', 'neptune': 'left_trackpad', 'dse': 'center_trackpad'}
SLIDE = 40  # pixels
ARROW, SPACE = {'key': 'ArrowRight', 'code': 'ArrowRight'}, {'key': ' ', 'code': 'Space', 'text': ' '}

SEEN = """const {held, surfaces, output} = demoPage.engine(), on = Object.entries(surfaces).filter(([, s]) => s.touching), stick = ([name]) => name.endsWith('joystick'), seen = [];
  const any = (word, truth) => { if (truth) seen.push(word); };
  any('press', held.some(id => !/stick|trackpad|_click$/.test(id)));
  any('click', held.some(id => id.endsWith('stick/click')));
  any('push', on.some(one => !stick(one) && one[1].click));
  any('lean', on.some(one => stick(one) && Math.hypot(...one[1].position) > .3));
  any('touch', held.some(id => id.endsWith('/touch') || id.startsWith('switch/') && id.includes('trackpad')) && on.every(([, s]) => !s.click));
  const pressed = part => output.events.some(e => e.kind === 'press' && e.detail.includes('trackpad/') && e.detail.includes(part));
  any('swipe', pressed('/dpad_') && !pressed('/click'));
  any('turn', document.querySelector('.body').style.transform);
  any('gyro', demoPage.find('#gyro-state').hasAttribute('data-on'));
  return seen.sort().join(' ');"""


def seen(browser):
    browser.run('await demoPage.frames(2)')
    return browser.js(SEEN)


class Pointer:
    """A mouse, a pen or a finger, as the browser hands them on."""
    def __init__(self, browser, kind):
        self.browser, self.kind, self.at = browser, kind, None

    def pen(self, *actions):
        self.browser.request('POST', f'/session/{self.browser.session}/actions', {'actions': [
            {'type': 'pointer', 'id': 'pen', 'parameters': {'pointerType': 'pen'}, 'actions': list(actions)}]})

    def go(self, kind, x, y):
        self.at = x, y
        if self.kind == 'mouse':
            self.browser.mouse(kind, x, y)
        elif self.kind == 'finger':
            self.browser.fingers({'Pressed': 'touchStart', 'Moved': 'touchMove', 'Released': 'touchEnd'}[kind], *[(x, y)] * (kind != 'Released'))
        else:
            to = {'type': 'pointerMove', 'x': round(x), 'y': round(y), 'duration': 0}
            self.pen(*{'Pressed': (to, {'type': 'pointerDown', 'button': 0}), 'Moved': (to,), 'Released': ({'type': 'pointerUp', 'button': 0},)}[kind])

    def down(self, x, y):
        self.go('Pressed', x, y)

    def move(self, x, y):
        self.go('Moved', x, y)

    def up(self):
        self.go('Released', *self.at)


def moved_to(browser, hand, place, move, again=False):
    """Do one move, stay there, and say what came of it. A `drag` starts at once, before a stick's cap is taken to be clicked."""
    x, y = browser.at(*place)
    if again:
        # Two taps are a double tap by the time between them, which must not be how long this machine takes for them.
        browser.js('demoClock.begin()')
        for act in (hand.down, lambda *at: hand.up()):
            act(x, y)
            browser.run('await demoPage.settle(30)')
    hand.down(x, y)
    if move != 'drag':
        browser.run('await demoPage.settle(200)') if again else time.sleep(.2)
    if move != 'press':
        for part in range(1, 5):
            hand.move(x + SLIDE * part / 4, y)
            browser.run('await demoPage.settle(50)' if again else 'await demoPage.frames(1)')
    return seen(browser)


def moved(browser, hand, place, move, again):
    fresh(browser)
    found = moved_to(browser, hand, place, move, again)
    hand.up()
    if again:
        browser.js('demoClock.end()')
    # A double tap leaves the thumb on the stick, so that the gyro stays on. What a swipe sent stays on the list of what
    # happened. Nothing else is left.
    left = 'gyro touch' if again and move == 'press' else ''
    browser.wait(lambda: seen(browser).replace('swipe', '') == left, f'{place}, {move}, let go: {left or "nothing"} is left')
    return found


def grabbed(browser, hand, place):
    """The drawing taken by its body again and again while it is still on its way back from the last turn, on a slow phone."""
    fresh(browser)
    browser.click('layer:gyro')
    browser.wait(lambda: engine(browser, 'mode') == 'Gyro', 'enter Gyro')
    browser.js("if(demoPage.find('stick:right_joystick').hasAttribute('data-feels')) keybindApp.park('right_joystick',0,0,false)")
    browser.wait(lambda: browser.js("return demoPage.find('#gyro-state').hasAttribute('data-on')"), 'gyro is active')
    browser.cdp('Emulation.setCPUThrottlingRate', {'rate': 6})
    for again in range(6):
        found = moved_to(browser, hand, place, 'drag')
        assert 'turn' in found.split(), f'taken by its body for the {again + 1}. time it turns, not {found or "nothing"}'
        hand.up()
        time.sleep(.05 * again)
    browser.cdp('Emulation.setCPUThrottlingRate', {'rate': 1})


def bare(browser):
    """The place on the body that is furthest from everything there is to press, from its middle, with some of the body all
    round it: a Deck is cut in two, and has nothing to take hold of in between. It stays on the body while a drag to the right
    turns that, or the next hand would come down beside it."""
    return browser.js("""const drawn = document.querySelector('.body'), turned = (how, see) => {
        Object.assign(drawn.style, {transition: 'none', transform: how});
        try { return see(); } finally { drawn.style.transform = ''; drawn.getBoundingClientRect(); drawn.style.transition = ''; }
      };
      const box = document.querySelector('.controller').getBoundingClientRect(), all = [...document.querySelectorAll('.controller [tabindex]')].map(node => node.getBoundingClientRect());
      const far = (x, y) => Math.min(...all.map(b => Math.hypot(Math.max(b.left - x, 0, x - b.right), Math.max(b.top - y, 0, y - b.bottom))));
      const body = (x, y) => [[0, 0], [14, 0], [-14, 0], [0, 14], [0, -14]].every(([dx, dy]) => { const under = document.elementFromPoint(x + dx, y + dy); return under?.closest('.controller') && !under.matches('.controller'); });
      const stays = (x, y) => [2, 4, 6, 8].every(far => turned(`perspective(1100px) translate3d(${far}px,0,-35px) rotateZ(${far}deg)`, () => body(x, y)));
      let best = [0];
      for (let i = 4; i < 37; i++) for (let j = 4; j < 37; j++) {
        const x = box.left + box.width * i / 40, y = box.top + box.height * j / 40;
        if (far(x, y) > best[0] && body(x, y) && stays(x, y)) best = [far(x, y), i / 20 - 1, j / 20 - 1];
      }
      return best.slice(1);""")


def typed(browser, key, pressed):
    browser.cdp('Input.dispatchKeyEvent', {'type': 'keyDown' if pressed else 'keyUp', **key})


def kinds(browser):
    """What there is to press on the drawing, by what it is. Whatever has no name here has no line in the table either."""
    return set(browser.js("""const kind = node => node.closest('.cap') ? 'cap' : node.dataset.stick ? 'ring' : node.dataset.pad || node.dataset.map ? 'pad' : node.matches('.face-key,.plate,.arm,.control.face,.behind') ? /bumper|trigger|_back_/.test(node.dataset.control) ? 'finger' : 'thumb' : `a new one: ${node.getAttribute('class')}`;
      return [...new Set([...document.querySelectorAll('.controller [tabindex]')].map(kind)), 'body']"""))


def pointers(browser):
    """What there is to choose for the pointer. Touch only where something feels one."""
    return browser.js('return [...document.querySelectorAll("#pointer button:not(:disabled)")].map(node => node.dataset.pointer)')


def tables(controller, pointer, kind):
    """What must come of each move, by the first and by the second touch of two."""
    first = dict(CLICK if pointer != 'touch' else TOUCH)
    if pointer == 'touch' and controller == 'dse':
        first |= NUMB
    if pointer != 'touch' and kind == 'finger':
        first |= SCROLLS
    return [(False, first)] + [(True, AGAIN)] * (pointer == 'touch' and controller != 'dse')


def hands(kind):
    """Each control by mouse, pen or finger, pressed and dragged, to click and to touch."""
    def part(browser):
        count = 0
        browser.size(*((1180, 900) if kind == 'finger' else (1440, 900)), touch=kind == 'finger')
        hand = Pointer(browser, kind)
        for controller in shown(browser):
            choose(browser, controller, 'default')
            pad = PADS.get(controller)      # a generic one has none
            places = {**WHERE, **({'pad': (f'pad:{pad}', -.4, .1)} if pad else {}), 'body': ('.controller', *bare(browser))}
            assert kinds(browser) == set(places), ('each of these needs a line in the table', kinds(browser))
            for pointer in pointers(browser):
                mode(browser, pointer)
                for again, table in tables(controller, pointer, kind):
                    for place, wanted in table.items():
                        if place not in places:
                            continue
                        for move, want in zip(MOVES, wanted):
                            found = moved(browser, hand, places[place], move, again)
                            assert found == ' '.join(sorted(want.split())), f"{controller}, {kind} to {pointer}, {place}, {move}{' again' * again}: {found or 'nothing'}, not {want or 'nothing'}"
                            count += 1
            grabbed(browser, hand, places['body'])
        print(f'PASS: {count} ways to press, hold and drag each kind of control by {kind} do what the table says, and leave nothing behind', flush=True)
    return part


def keyboard(browser):
    """Each control by Space and the arrows, while it has the focus."""
    count = 0
    focus = {**{name: where[0] for name, where in WHERE.items()}, 'body': '#motion'}
    for controller in shown(browser):
        choose(browser, controller, 'default')
        for pointer in pointers(browser):
            table = KEYS['click' if pointer == 'both' else pointer]
            mode(browser, pointer)
            for place, ways in table.items():
                if place == 'pad' and controller not in PADS:
                    continue
                for key, want in ways.items():
                    fresh(browser)
                    browser.js('demoPage.find(arguments[0]).focus()', focus.get(place, f'pad:{PADS.get(controller)}'))
                    typed(browser, SPACE if key == ' ' else ARROW, True)
                    want = '' if controller == 'dse' and pointer == 'touch' and place in NUMB else want
                    try:
                        browser.wait(lambda: seen(browser) == want, '', timeout=3)
                    except AssertionError:
                        raise AssertionError(f'{controller}, {key} to {pointer} on the {place}: {seen(browser)}, not {want}') from None
                    typed(browser, SPACE if key == ' ' else ARROW, False)
                    count += 1
    choose(browser, 'ibex', 'default')
    print(f'PASS: {count} ways in by keyboard do what the table says', flush=True)
