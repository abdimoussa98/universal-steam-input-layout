"""Every kind of controller that can play the page, made up here: which screen it brings, what it does there, and what is left to
the pointer. `WAYS` has a line for each way into the page that a controller or the pointer beside it has."""
from browser_labels import choose, shown
from browser_page import A, engine, held, manual_mode, mode
from browser_ways import Pointer, bare, moved_to, seen

CHROME = '%s (STANDARD GAMEPAD Vendor: %s Product: %s)'
XBOX, EDGE, SWITCH = CHROME % ('Xbox Wireless Controller', '045e', '0b13'), CHROME % ('DualSense Edge', '054c', '0df2'), CHROME % ('Pro Controller', '057e', '2009')
# What the browser says it is, its name on the page, and its screen, if it has one.
KINDS = (
    (XBOX, 'Xbox controller', None),
    (SWITCH, 'Nintendo controller', None),
    (CHROME % ('8BitDo Ultimate', '2dc8', '3106'), '8BitDo Ultimate', None),
    (CHROME % ('DualSense Wireless Controller', '054c', '0ce6'), 'DualSense', 'dse'),
    (EDGE, 'DualSense Edge', 'dse'),
    (CHROME % ('Steam Controller', '28de', '1304'), 'Steam Controller', 'ibex'),
    (CHROME % ('Steam Deck', '28de', '1205'), 'Steam Deck', 'neptune'),
)
# By the hand on the controller, in the standard map's places: what comes of it. A stick there is never felt as a touch.
BUTTON, CLICK, LEAN = {'buttons': {'0': 1}}, {'buttons': {'10': 1}}, {'axes': [0, -.9, 0, 0]}
PLAYS = ((BUTTON, 'press'), (CLICK, 'click'), (LEAN, 'lean'), ({**CLICK, **LEAN}, 'click lean'), ({'buttons': {'6': 1}}, 'press'), ({'axes': [.03, .02, -.02, 0]}, ''))
L4 = 'control:switch/button_back_left_upper'
# By the pointer meanwhile: what the controller doesn't have, and nothing of what it has.
# In Base the gyro is off, so dragging the body must leave the drawing still.
LEFT = {
    'click': (('back', 'press', 'press'), ('pad', 'push', 'push'), ('button', '', ''), ('cap', '', ''), ('ring', '', ''), ('body', '', '')),
    'touch': (('back', 'press', 'press'), ('pad', 'touch', 'touch swipe'), ('button', '', ''), ('ring', 'touch', 'touch'), ('body', '', '')),
}
PADS = {'ibex': 'pad:left_trackpad', 'neptune': 'pad:left_trackpad', 'dse': 'pad:center_trackpad'}
LACKS = {'generic': 'back buttons and gyro', 'ibex': 'trackpads, stick touch, back buttons and gyro', 'neptune': 'trackpads, stick touch, back buttons and gyro', 'dse': 'touchpad, back buttons, Mute and gyro'}


def does(browser, now=None, index=0):
    browser.js('fakePads.does(arguments[0], arguments[1])', index, now or {})
    browser.run('await demoPage.frames(3)')


def up(browser, controller, why):
    pressed = 'return demoPage.find("#controllers [aria-pressed=true]").dataset.controller + " " + demoPage.find("#variants [aria-pressed=true]").dataset.variant'
    browser.wait(lambda: browser.js(pressed) == controller and engine(browser, 'layout').startswith(controller.split()[0]), f'{why}: {controller}, not {browser.js(pressed)}')


def says(browser, words, why):
    line = lambda: browser.text('#rail .left-over')
    try:
        browser.wait(lambda: words in line(), '', timeout=6)
    except AssertionError:
        raise AssertionError(f'{why}: "{words}", not "{line()}"') from None


def plug(browser, ident, index=0, mapping='standard'):
    browser.js('fakePads.plug(arguments[0], arguments[1], arguments[2])', index, ident, mapping)
    browser.run('await new Promise(done => setTimeout(done, 260)); await demoPage.frames(2)')


def pull(browser, index=0):
    browser.js('fakePads.pull(arguments[0])', index)
    browser.wait(lambda: held(browser) == [] and not browser.js('return demoPage.find("#stage").hasAttribute("data-live")'), 'a controller that is pulled out leaves nothing held')


def drawn(browser):
    """Where the drawing is, to a pixel. A controller that comes or goes must not move it."""
    return browser.js('const {x, y, width} = document.querySelector(".controller").getBoundingClientRect(); return [x, y, width].map(Math.round)')


def kinds(browser):
    """The first press on any controller plays, with nothing to choose, and each way in has its outcome."""
    count, hand = 0, Pointer(browser, 'mouse')
    choose(browser, 'neptune', 'default')    # from here on the visitor's choice stands (`arrivals` has the other case)
    for ident, name, home in KINDS:
        for start, variant in (('ibex', 'default'), ('dse' if home != 'dse' else 'neptune', 'alternative')):
            choose(browser, start, variant)
            plug(browser, ident)
            up(browser, f'{home or start} {variant}', f'{name} is plugged in')
            assert browser.js('return !demoPage.find("#stage").hasAttribute("data-live")'), 'the page is the pointer\'s until it is used'
            for now, want in PLAYS:
                does(browser, now)
                browser.wait(lambda: seen(browser) == want, f'{name}, {now}: {want or "nothing"}, not {seen(browser)}')
                does(browser)
                browser.wait(lambda: seen(browser) == '', f'{name} lets go')
                count += 1
            says(browser, f'{name} plays. Use the mouse for the {LACKS[home or start]}', 'one line says what is left')
            pull(browser)
        count += beside(browser, hand, ident, home or 'ibex')
    choose(browser, 'ibex', 'default')
    print(f'PASS: {len(KINDS)} kinds of controller play at their first press on their own screen: {count} ways in, by them and beside them', flush=True)


def arrivals(browser):
    """One without a screen of its own comes up on the generic one, until the visitor picks another. Steam's own stand-in, which
    can be any controller, comes up where the page is."""
    generic = 'generic default' if shown(browser, 'generic') else 'ibex default'
    steams = CHROME % ('Microsoft X-Box 360 pad 0', '28de', '11ff')
    for ident, comes in ((XBOX, generic), (SWITCH, generic), ('Xbox 360 Controller (XInput STANDARD GAMEPAD)', generic), (KINDS[2][0], generic), (steams, 'ibex default')):
        for before in (False, True):
            browser.reload()
            plug(browser, ident)
            if before:                  # it is there before its first press, which it isn't in every browser
                up(browser, comes, f'{ident} is plugged in')
            does(browser, BUTTON)
            up(browser, comes, f'{ident} plays')
            does(browser)
            pull(browser)
        choose(browser, 'neptune', 'default')
        plug(browser, ident)
        does(browser, BUTTON)
        browser.wait(lambda: seen(browser) == 'press', f'{ident} plays')
        up(browser, 'neptune default', f'{ident}, after another screen was picked')
        does(browser)
        pull(browser)
    choose(browser, 'ibex', 'default')
    print('PASS: a controller without a screen of its own comes up on the generic one, until another is picked', flush=True)


def beside(browser, hand, ident, home):
    """What it doesn't have stands back on the drawing, and only that is still the pointer's."""
    choose(browser, home, 'default')
    before = drawn(browser)
    plug(browser, ident)
    does(browser, BUTTON)
    browser.wait(lambda: browser.js('return demoPage.find("#stage").hasAttribute("data-live")'), 'it plays')
    does(browser)
    dim = browser.js("""return Object.fromEntries(arguments[0].map(target => [target, Number(getComputedStyle(demoPage.find(target)).opacity)]))""", [L4, PADS[home], A, 'stick:joystick'])
    says(browser, ' plays. Use the mouse for the ', 'it has let go')
    assert drawn(browser) == before, ('the drawing stays where it is', before, drawn(browser))
    assert dim[L4] < .5 and dim[PADS[home]] < .5 and dim[A] == dim['stick:joystick'] == 1, dim
    places, count = {'back': (L4, 0, 0), 'pad': (PADS[home], -.4, .1), 'button': (A, 0, 0), 'cap': ('control:joystick/click', 0, 0), 'ring': ('stick:joystick', .8, 0), 'body': ('.controller', *bare(browser))}, 0
    for pointer, table in LEFT.items():
        mode(browser, pointer)
        manual_mode(browser, pointer)
        for place, *wanted in table:
            browser.click('#reset')  # What was pressed before is no longer listed. The controller plays on.
            manual_mode(browser, 'click')
            assert browser.text('#speed-now') == '1×'
            if pointer == 'touch':
                mode(browser, pointer)
            for move, want in zip(('press', 'drag'), wanted):
                # Two touches soon after each other are a double tap.
                browser.wait(lambda: engine(browser, 'countdowns') == [], 'no window is open')
                want = '' if home == 'dse' and pointer == 'touch' and place == 'ring' else want
                found = moved_to(browser, hand, places[place], move)
                assert found == ' '.join(sorted(want.split())), f"{ident} on {home}, the pointer to {pointer} the {place}, {move}: {found or 'nothing'}, not {want or 'nothing'}"
                hand.up()
                browser.wait(lambda: seen(browser).replace('swipe', '') == '', 'nothing is left')
                count += 1
    mode(browser, 'click')
    # Both at once: the controller leans a stick while the pointer holds a back button.
    does(browser, LEAN)
    hand.down(*browser.at(L4))
    browser.wait(lambda: {'joystick/dpad_north', L4.split(':')[1]} <= set(held(browser)), 'both hands play at once')
    browser.wait(lambda: browser.js('return Number(getComputedStyle(demoPage.find(arguments[0])).opacity)', L4) == 1, 'what is held stands out')
    does(browser)
    hand.up()
    pull(browser)
    assert browser.js('return document.querySelectorAll("[data-beyond],[data-untouched]").length') == 0, 'and all of it is back'
    return count


def swaps(browser):
    """Two at once: the one used last plays. Looking at another screen puts one that has its own down until its next press."""
    choose(browser, 'ibex', 'default')
    plug(browser, XBOX)
    plug(browser, EDGE, 1)
    up(browser, 'dse default', 'an Edge brings its screen as it is plugged in')
    does(browser, BUTTON)
    says(browser, 'Xbox controller plays', 'the first to press plays')
    up(browser, 'dse default', 'on the screen that is up')
    does(browser)
    browser.run('await new Promise(done => setTimeout(done, 600))')
    browser.click('#layout-choice')
    browser.click('[data-controller="neptune"]')
    browser.click('#layout-choice')
    up(browser, 'neptune default', 'any screen will do for an Xbox pad')
    says(browser, 'Xbox controller plays', 'which goes on')
    does(browser, LEAN, 1)
    says(browser, 'DualSense Edge plays', 'the last one used plays')
    up(browser, 'dse default', 'on its own screen')
    browser.wait(lambda: engine(browser, 'output', 'down') == ['W'], 'and what it did to get there counts')
    does(browser, None, 1)
    browser.click('#layout-choice')
    browser.click('[data-controller="ibex"]')
    browser.click('#layout-choice')
    up(browser, 'ibex default', 'the pointer can look around')
    browser.click(A)
    browser.wait(lambda: engine(browser, 'output', 'text') == 'f', 'and play there')
    does(browser, BUTTON, 1)
    up(browser, 'dse default', "the Edge's next press brings its screen back")
    says(browser, 'DualSense Edge plays', 'and it plays')
    does(browser, None, 1)
    browser.click('layer:mod0')
    browser.wait(lambda: held(browser) == ['switch/left_bumper'], 'a click on a layer goes there')
    does(browser, BUTTON, 1)
    browser.wait(lambda: engine(browser, 'output', 'text') == 'f', 'until the next press, which plays from Base')
    does(browser, None, 1)
    browser.click('#layout-choice')
    browser.click('[data-variant="alternative"]')
    browser.click('#layout-choice')
    up(browser, 'dse alternative', 'its other variant')
    says(browser, 'DualSense Edge plays', 'is no reason to stop')
    # Held while it is pulled out, with the other still there.
    does(browser, BUTTON, 1)
    pull(browser, 1)
    does(browser, BUTTON)
    says(browser, 'Xbox controller plays', 'the one that is left takes over')
    does(browser)
    says(browser, 'While Steam runs, any controller can look like one of these.', 'and the page says who may be behind it')
    for width in (1181, 1280, 1366, 1440):
        browser.size(width, 900)
        rows = browser.js('return [...document.querySelectorAll("header.top .toolbar > *")].filter(node => node.checkVisibility() && node.offsetWidth).map(node => { const {y, height} = node.getBoundingClientRect(); return Math.round(y + height / 2); })')
        assert max(rows) - min(rows) < 4, (width, 'the bar over the page stays one line high', rows)
    pull(browser)
    says(browser, 'right-click keeps it held', 'nobody plays, and the line says what the pointer does')
    assert browser.js('return demoPage.find("#put-down").hidden && demoPage.find("#calibrate").hidden')
    choose(browser, 'ibex', 'default')
    print('PASS: with two controllers the last one used plays, and a look at another screen lasts until its next press', flush=True)


def gamepad_access(browser):
    """Absent hardware APIs leave the viewer usable. A blocked API needs a readable status."""
    def with_reader(value):
        script = f"Object.defineProperty(navigator, 'getGamepads', {{configurable:true,value:{value}}})"
        hook = browser.cdp('Page.addScriptToEvaluateOnNewDocument', {'source': script})
        browser.reload()
        browser.cdp('Page.removeScriptToEvaluateOnNewDocument', hook)

    with_reader('undefined')
    assert browser.text('#input-status') == ''
    with_reader("() => { throw new Error('internal device diagnostics') }")
    message = 'This browser blocked gamepad access. You can still use the on-screen controls.'
    browser.wait(lambda: browser.text('#input-status') == message, 'explain blocked access')
    assert browser.js("return demoPage.find('#input-status').hasAttribute('data-error')")
    browser.reload()
    assert browser.text('#input-status') == ''


def odd(browser):
    """What a browser has no button map for can't play, any can be put down, and a phone gets one short line."""
    plug(browser, 'Some arcade stick (Vendor: 1234 Product: 5678)', 0, '')
    does(browser, BUTTON)
    assert not browser.js('return demoPage.find("#stage").hasAttribute("data-live")') and held(browser) == [], 'not without a map'
    browser.wait(lambda: browser.text('#input-status') == 'Some arcade stick is there, but this page can’t tell its buttons apart', 'and the page says so')
    pull(browser)
    plug(browser, XBOX)
    plug(browser, XBOX, 1)
    does(browser, BUTTON, 1)
    does(browser, None, 1)
    says(browser, 'Xbox controller plays', 'either of two that are alike')
    browser.click('#put-down')
    says(browser, 'right-click keeps it held', 'and it can be put down')
    browser.click(A)
    browser.wait(lambda: engine(browser, 'output', 'text') == 'f', 'so that the pointer plays all of it')
    does(browser, BUTTON)
    browser.wait(lambda: browser.js('return demoPage.find("#stage").hasAttribute("data-live")'), 'the next press takes it up again')
    does(browser)
    says(browser, 'Xbox controller plays', 'and then it plays')
    assert browser.text('#gyro-text') == 'Choose Touch and double tap a stick to aim', 'the pointer has to do that'
    browser.js('fakePads.pull(1)')
    pull(browser)
    browser.size(390, 844, touch=True)
    plug(browser, SWITCH)
    does(browser, BUTTON)
    says(browser, 'Nintendo controller plays. Tap the rest here.', 'on a phone')
    tops = browser.js('return ["#rail .left-over", "#put-down"].map(name => demoPage.find(name).getBoundingClientRect()).map(box => box.y + box.height / 2)')
    assert abs(tops[0] - tops[1]) < 3, ('one line, with its button', tops)
    browser.tap('#put-down')
    hint = 'Tap, hold or drag. Nothing here feels a touch.' if shown(browser, 'generic') else 'Tap or hold a control. Drag a stick.'
    says(browser, hint, 'a finger puts down the controller')
    manual_mode(browser, 'click')
    print('PASS: one without a map stays out, any can be put down, and a phone has one line for it', flush=True)


# An 8BitDo Ultimate 2C on a cable. In its Xbox mode it is read over USB, where each button is a bit. In its other mode the
# browser lists its buttons in an order of their own, where each has a place.
TWO_C = '8BitDo Ultimate 2C Wired Controller (Vendor: 2dc8 Product: 301d)'
CABLE = (
    ('button_diamond/button_a', 0x1000, 0), ('button_diamond/button_b', 0x2000, 1), ('button_diamond/button_x', 0x4000, 3), ('button_diamond/button_y', 0x8000, 4),
    ('switch/left_bumper', 0x100, 6), ('switch/right_bumper', 0x200, 7), ('switch/button_menu', 0x20, 10), ('switch/button_escape', 0x10, 11),
    ('joystick/click', 0x40, 13), ('right_joystick/click', 0x80, 14), ('dpad/dpad_north', 0x1, -1), ('dpad/dpad_south', 0x2, 1 / 7), ('dpad/dpad_west', 0x4, 5 / 7), ('dpad/dpad_east', 0x8, -3 / 7),
    ('switch/button_back_left_upper', None, 2), ('switch/button_back_right_upper', None, 5),
)


def cable(browser):
    """One that macOS hides from a browser is found over USB from the help beside Connect, and plays like any other."""
    choose(browser, 'ibex', 'default')
    for width in (1181, 1280, 1440):
        browser.size(width, 900)
        rows = browser.js('return [...document.querySelectorAll("header.top .toolbar > *")].filter(node => node.checkVisibility() && node.offsetWidth).map(node => { const {y, height} = node.getBoundingClientRect(); return Math.round(y + height / 2); })')
        assert max(rows) - min(rows) < 4 and browser.js('return document.documentElement.scrollWidth <= innerWidth'), (width, 'one line over the page', rows)
    browser.click('#connection')
    browser.wait(lambda: browser.js('return demoPage.find("#help").matches(":popover-open")'), 'the help opens')
    browser.click('#over-usb')
    browser.wait(lambda: browser.js('return fakeUsb.asked.length === 1 && !demoPage.find("#help").matches(":popover-open")'), 'the browser asks which one')
    browser.wait(lambda: browser.text('#connection') == 'Connect' and not browser.js('return demoPage.find("#input-status").hasAttribute("data-error")'), 'and to choose none is no fault')
    browser.js('globalThis.fakePad = fakeUsb.chosen = new FakePad()')
    browser.click('#connection')
    browser.click('#over-usb')
    browser.wait(lambda: browser.text('#connection') == 'Disconnect', 'it is connected')
    says(browser, '8BitDo Ultimate 2C plays. Use the mouse for the trackpads, stick touch, back buttons and gyro', 'it plays at once')
    assert browser.js('return demoPage.find("#connection").textContent === "Disconnect"'), 'there is nothing left to help with'
    usb = lambda bits=0, pulls=(0, 0), axes=(0, 0, 0, 0): browser.js('fakePad.does(arguments[0], arguments[1], arguments[2])', bits, list(pulls), list(axes))

    def holds(what, why):
        browser.wait(lambda: held(browser) == what, f'{why}: {what}, not {held(browser)}')
    for control, bits, _ in CABLE:
        if bits:
            usb(bits)
            holds([control], 'over USB')
    usb(0x1000)
    holds(['button_diamond/button_a'], 'a press')
    browser.run('await new Promise(done => setTimeout(done, 1900))')
    holds(['button_diamond/button_a'], 'which it says once, and is held for as long as nothing else is said')
    usb(0, (255, 0), (0, 32767, 0, 0))
    browser.wait(lambda: engine(browser, 'surfaces', 'joystick', 'position') == [0, -1] and 'left_trigger/edge' in held(browser), 'sticks and triggers')
    usb()
    holds([], 'and lets go')
    usb(0x100)
    browser.wait(lambda: browser.text('#rail-title') == 'Held Gyro Cursor', 'live modifier held')
    assert browser.js("""const routes = demoPage.find('#routes');
        routes.querySelector('[data-kind=release]').click();
        const manual = routes.querySelector('.exit-play');
        if (!manual.disabled || manual.textContent !== 'Manual') return false;
        manual.click();
        return true;"""), 'live exits are manual'
    browser.run('await demoPage.frames(3)')
    holds(['switch/left_bumper'], 'preview cannot release a connected hand')
    assert browser.text('#rail-title') == 'Held Gyro Cursor'
    usb(0x1100)
    browser.wait(lambda: browser.text('#rail-title') == 'Mod 0', 'a physical face button ends the cursor')
    usb()
    holds([], 'release after the manual exit')
    usb(0x1000)
    holds(['button_diamond/button_a'], 'held as it is unplugged')
    browser.js('fakeUsb.pull(fakePad)')
    holds([], 'nothing stays held')
    browser.js('fakeUsb.plug(globalThis.fakePad = new FakePad())')
    browser.wait(lambda: browser.text('#connection') == 'Disconnect', 'it is plugged in again')
    usb(0x2000)
    holds(['button_diamond/button_b'], 'and plays without being asked for')
    usb()
    browser.click('#connection')
    browser.wait(lambda: browser.text('#connection') == 'Connect' and browser.js('return !fakePad.opened'), 'it is let go')
    plug(browser, TWO_C, 0, '')
    rest = [0, 0, 0, -1, -1, 0, 0, 0, 0, 9 / 7]
    for control, _, place in CABLE:
        hat = control.startswith('dpad')
        does(browser, {'axes': [*rest[:9], place]} if hat else {'axes': rest, 'buttons': {str(place): 1}})
        holds([control], 'in its own order')
    does(browser, {'axes': rest})
    says(browser, '8BitDo Ultimate 2C plays.', 'and it is known by its name')
    assert browser.text('#input-status') == ''
    pull(browser)
    print(f'PASS: an 8BitDo Ultimate 2C on a cable plays in both of its modes, over USB and in its own order: {len(CABLE)} buttons', flush=True)


def told(browser):
    """A connected controller still owns the live session while a demonstration is paused."""
    for size, phone in (((1440, 900), False), ((390, 664), True)):
        browser.size(*size, touch=phone)
        choose(browser, 'ibex', 'default')
        plug(browser, XBOX)
        does(browser, BUTTON)
        does(browser)
        says(browser, 'Xbox controller plays', 'the line of the one that plays')
        browser.js("location.hash='gestures'")
        browser.wait(lambda: browser.js("return !!document.querySelector('#demo-stage .controller')"), 'demo visible')
        assert browser.text('#scene-play') == 'Play'
        before = browser.text('#scene')
        does(browser, BUTTON)
        does(browser)
        plug(browser, EDGE, 1)
        # Allow the live session to sample the new pad at rest while Guide is open.
        browser.run('await new Promise(done => setTimeout(done, 600))')
        does(browser, BUTTON, 1)
        browser.wait(lambda: engine(browser, 'layout').startswith('dse ') and held(browser), 'an Edge takes over the live layout')
        does(browser, None, 1)
        assert browser.text('#scene') == before
        browser.js("location.hash=''")
        browser.wait(lambda: browser.js("return !document.querySelector('.play').hidden"), 'live controls visible')
        says(browser, 'DualSense Edge plays', 'the last player is still active after the demo')
        pull(browser, 1)
        does(browser, BUTTON)
        says(browser, 'Xbox controller plays', 'still plays after the demo')
        does(browser)
        pull(browser)
    browser.size(1440, 900)


def reader(browser):
    """What the page reads itself: once allowed, it is there by itself from then on, and comes before the browser's own gamepad."""
    browser.reload()
    assert browser.js('return fakeHid.requests.length') == 0 and browser.text('#connection') == 'Connect', 'nothing is asked for'
    choose(browser, 'dse', 'alternative')
    browser.click('#connection')
    browser.click('#connect')
    says(browser, 'Your Steam Controller plays.', 'one that is asked for plays at once')
    up(browser, 'ibex alternative', 'on its screen')
    assert browser.js('return document.querySelectorAll("[data-beyond],[data-untouched]").length') == 0, 'it has all there is'
    assert browser.text('#gyro-text') == 'Double tap a stick to aim', 'and nothing has to be chosen for its gyro'
    # It lies there while its gyro says a little: that is taken as none from then on.
    browser.js('fakeHid.device.frame(0, {31: 300})')
    browser.click('#calibrate')
    browser.js('fakeHid.device.frame(0)')
    plug(browser, XBOX, 0)
    browser.js('fakeHid.device.frame(1); fakePads.does(0, {buttons: {0: 1}})')
    browser.wait(lambda: engine(browser, 'output', 'text') == 'f', 'a press')
    browser.run('await new Promise(done => setTimeout(done, 700))')
    says(browser, 'Your Steam Controller plays.', "the stand-in that Steam makes of it doesn't take its place")
    browser.js('fakeHid.device.frame(0); fakePads.does(0)')
    pull_out = 'fakePads.pull(0); fakeHid.remove()'
    browser.js(pull_out)
    browser.wait(lambda: browser.text('#connection') == 'Connect' and held(browser) == [], 'it is unplugged')
    says(browser, 'right-click keeps it held', 'and the page is the pointer\'s')
    choose(browser, 'neptune', 'default')
    browser.js('fakeHid.reconnect()')
    up(browser, 'ibex default', 'plugged in again it brings its screen')
    says(browser, 'right-click keeps it held', 'and waits')
    browser.js('fakeHid.device.frame(1)')
    says(browser, 'Your Steam Controller plays.', 'for its first press')
    browser.js('fakeHid.device.frame(0)')
    browser.click('#connection')
    browser.wait(lambda: browser.text('#connection') == 'Connect', 'it can be let go')
    # A browser remembers what it allowed. The made-up one is told so before the page comes up again.
    browser.cdp('Page.addScriptToEvaluateOnNewDocument', {'source': 'fakeHid.deck(); fakeHid.granted = true;'})
    browser.reload()
    up(browser, 'neptune default', 'a Deck that was allowed once brings its screen with nothing to click')
    assert browser.js('return fakeHid.requests.length') == 0
    browser.js('fakeHid.device.frame(0x80)')
    browser.wait(lambda: engine(browser, 'output', 'text') == 'f', 'and plays at its first press')
    browser.js('fakeHid.device.frame(0)')
    says(browser, 'Your Steam Deck plays.', 'with all it has')
    print('PASS: a controller that the page reads itself is asked for once, and comes back by itself after that', flush=True)


def edge(browser):
    """An Edge that the page reads itself has all of its screen: a touchpad, Mute, four buttons on its back, and a gyro. A plain
    DualSense has all but those four."""
    browser.js('fakeHid.edge()')
    browser.click('#connection')
    browser.click('#connect')
    says(browser, 'Your DualSense Edge plays.', 'it plays at once')
    up(browser, 'dse default', 'on its screen')
    assert browser.js('return document.querySelectorAll("[data-beyond],[data-untouched]").length') == 0, 'it has all there is'
    assert browser.js('return fakeHid.device.asked') == 5, 'it is asked how its gyro was measured'
    names = {'button_diamond/button_a': {7: 0x28}, 'switch/button_capture': {9: 4}, 'switch/button_back_left_upper': {9: 0x10}, 'switch/button_back_left': {9: 0x40},
             'switch/button_back_right_upper': {9: 0x20}, 'switch/button_back_right': {9: 0x80}, 'joystick/dpad_north': {1: 0}, 'right_joystick/click': {8: 0x80}}
    for control, report in names.items():
        browser.js('fakeHid.device.sony(arguments[0])', report)
        browser.wait(lambda: control in held(browser), f'{control}, not {held(browser)}')
        browser.js('fakeHid.device.sony()')
        browser.wait(lambda: held(browser) == [], f'{control} is let go')
    # A finger at the right of the touchpad, at rest, and then pressing it. Then one that swipes from the left to the right.
    finger = lambda x, y=535: {32: 1, 33: x & 255, 34: x >> 8 | (y & 15) << 4, 35: y >> 4}
    browser.js('fakeHid.device.sony(arguments[0])', finger(1700))
    browser.wait(lambda: seen(browser) == 'touch', 'a thumb that rests is felt')
    assert browser.js('return demoPage.find("pad:center_trackpad").dataset.lead') == 'touch', 'and brings the swipes forward'
    browser.js('fakeHid.device.sony(arguments[0])', {**finger(1700), 9: 2})
    browser.wait(lambda: 'push' in seen(browser), 'pressing it presses')
    assert browser.js('return demoPage.find("pad:center_trackpad").dataset.lead') == 'click', 'and brings the clicks forward'
    browser.js('fakeHid.device.sony()')
    browser.click('#reset')
    browser.run('for (const report of args[0]) { fakeHid.device.sony(report); await demoPage.frames(2); } fakeHid.device.sony();', [finger(x) for x in range(300, 1500, 200)])
    browser.wait(lambda: 'swipe' in seen(browser), 'a swipe sends what it says')
    # Its gyro, 1000 reports a second for a tenth of a second, 90 degrees a second to the left.
    browser.js("""fakeHid.device.sony({8: 0x10}); fakeHid.device.sony({8: 0x90}); fakeHid.device.sony({8: 0x10}); fakeHid.device.sony();""")
    browser.wait(lambda: engine(browser, 'mode') == 'Gyro Cursor', 'Create and R3 bring Gyro Cursor')
    browser.js("""clearInterval(fakeHid.device.timer);
      for (let i = 0; i < 101; i++) { const tick = 1e6 + i * 3000, turn = 90 * 16; fakeHid.device.sony({17: turn & 255, 18: turn >> 8, 27: tick & 255, 28: tick >> 8 & 255, 29: tick >> 16 & 255, 30: tick >> 24}); }""")
    turned = lambda: engine(browser, 'gyro', 'motion', 'pose')[1]
    browser.wait(lambda: abs(turned() - 9) < .2, f'nine degrees of a tenth of a second at ninety, not {turned()}')
    browser.click('#connection')
    browser.js('fakeHid.edge(0x0ce6)')
    browser.click('#connection')
    browser.click('#connect')
    says(browser, 'DualSense plays. Use the mouse for the back buttons.', 'a plain one lacks only those')
    print('PASS: an Edge that the page reads itself plays all of its screen: touchpad, Mute, back buttons and gyro', flush=True)
