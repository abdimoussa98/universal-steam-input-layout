"""Every way of holding the controller at once: keys, fingers, latches, and the gestures it plays itself."""

L1, SELECT, A = 'switch/left_bumper', 'switch/button_menu', 'button_diamond/button_a'


def key(browser, code, down):
    keys = {'q': 'KeyQ', 'k': 'KeyK', 'd': 'KeyD', 'w': 'KeyW', 'ArrowRight': 'ArrowRight'}
    browser.cdp('Input.dispatchKeyEvent', {'type': 'keyDown' if down else 'keyUp', 'key': code, 'code': keys[code],
                                          'text': code if down and len(code) == 1 else ''})


def held(browser):
    return browser.snapshot()['demo']['held']


def keyboard(browser):
    browser.click('reset'); browser.click('speed:1')
    key(browser, 'q', True)
    browser.wait(lambda: L1 in held(browser), 'a key holds its control')
    for _ in range(3):
        key(browser, 'q', True)  # Auto-repeat is one long press.
    browser.wait(lambda: browser.snapshot()['timeline'].get('phase') == 'Held', 'the hold matured')
    key(browser, 'k', True); key(browser, 'k', False)
    browser.wait(lambda: browser.snapshot()['demo']['output']['text'] == 'g', 'a key chord types through Modifier 0')
    presses = [e for e in browser.snapshot()['demo']['output']['events'] if e['kind'] == 'press' and e['detail'] == L1]
    assert len(presses) == 1, presses
    key(browser, 'q', False)
    browser.wait(lambda: held(browser) == [], 'the key lets go')
    key(browser, 'd', True); key(browser, 'w', True)
    browser.wait(lambda: {'D', 'W'} <= set(browser.snapshot()['demo']['output']['down']), 'two keys tilt diagonally')
    key(browser, 'd', False); key(browser, 'w', False)
    browser.wait(lambda: browser.snapshot()['demo']['output']['down'] == [], 'the stick springs back')
    key(browser, 'q', True)
    browser.wait(lambda: L1 in held(browser), 'held before the page lost focus')
    browser.js('document.querySelector("canvas").blur(); window.dispatchEvent(new Event("blur"))')
    browser.wait(lambda: held(browser) == [], 'losing focus drops held keys')
    key(browser, 'q', False)
    browser.js('window.dispatchEvent(new Event("focus")); document.querySelector("canvas").focus()')
    browser.click('reset')
    print('PASS: computer keys play chords and diagonals, repeats are one press, and blur lets go', flush=True)


def touch(browser, kind, points, changed):
    """A TouchEvent as a phone sends it: every finger still down, and the ones this event is about."""
    browser.js('''
      const [kind, points, changed] = arguments, canvas = document.querySelector('canvas');
      const make = ids => ids.map(id => new Touch({identifier: Number(id), target: canvas,
        clientX: points[id][0], clientY: points[id][1]}));
      const down = Object.keys(points).filter(id => kind !== 'touchend' || !changed.includes(id));
      canvas.dispatchEvent(new TouchEvent(kind, {bubbles: true, cancelable: true,
        touches: make(down), targetTouches: make(down), changedTouches: make(changed)}));
    ''', kind, points, changed)


def fingers(browser):
    browser.click('reset')
    bumper, face = browser.point(L1), browser.point(A)
    touch(browser, 'touchstart', {'0': bumper}, ['0'])
    browser.wait(lambda: held(browser) == [L1], 'first finger')
    browser.wait(lambda: browser.snapshot()['timeline'].get('phase') == 'Held', 'first finger held on')
    touch(browser, 'touchstart', {'0': bumper, '1': face}, ['1'])
    browser.wait(lambda: set(held(browser)) == {L1, A}, 'two fingers hold two controls')
    touch(browser, 'touchend', {'0': bumper, '1': face}, ['1'])
    browser.wait(lambda: held(browser) == [L1], 'the second finger lifts alone')
    touch(browser, 'touchend', {'0': bumper}, ['0'])
    browser.wait(lambda: held(browser) == [], 'the first finger lifts')
    assert browser.snapshot()['demo']['output']['text'] == 'g', browser.snapshot()['demo']['output']['text']
    presses = [e['detail'] for e in browser.snapshot()['demo']['output']['events'] if e['kind'] == 'press']
    assert presses == [L1, A], ('one finger must not press twice', presses)
    browser.click('reset')
    print('PASS: two fingers play a chord, each lifts alone, and none counts twice', flush=True)


def latches(browser):
    browser.click('reset')
    x, y = browser.point('joystick')
    width = browser.snapshot()['targets']['joystick'][2]
    right = [{'type': 'pointerDown', 'button': 2}, {'type': 'pointerUp', 'button': 2}]
    browser.actions([{'type': 'pointerMove', 'x': round(x + width * .45), 'y': round(y), 'duration': 0}] + right)
    browser.wait(lambda: 'D' in browser.snapshot()['demo']['output']['down'], 'a right-click leaves the stick leaning')
    assert 'joystick/touch' in held(browser), 'a leaning stick is touched'
    browser.actions(right)
    browser.wait(lambda: browser.snapshot()['demo']['output']['down'] == [], 'the next one lets it go')
    # A click on a pad needs no mode switch: the right button presses it.
    x, y = browser.point('left_trackpad')
    browser.actions([{'type': 'pointerMove', 'x': round(x), 'y': round(y), 'duration': 0},
                     right[0], {'type': 'pause', 'duration': 250}, right[1]])
    browser.wait(lambda: not any('trackpad' in c for c in held(browser)), 'the right button lifts from the pad')
    pad = [(e['kind'], e['detail']) for e in browser.snapshot()['demo']['output']['events']
           if e['detail'] in ('left_trackpad/touch', 'left_trackpad/click')]
    assert pad == [('press', 'left_trackpad/touch'), ('press', 'left_trackpad/click'),
                   ('haptic', 'left_trackpad/click'), ('release', 'left_trackpad/click'),
                   ('release', 'left_trackpad/touch')], pad
    # What is let go during a pause is let go when time runs again.
    browser.click('reset')
    browser.click(SELECT, button=2)
    browser.click('pause')
    browser.click(SELECT, button=2)
    assert SELECT in held(browser), 'paused input changes nothing yet'
    browser.click('pause')
    browser.wait(lambda: held(browser) == [], 'resuming catches up with the hands')
    browser.click('reset')
    print('PASS: leaning sticks, right-button pad clicks, and hands that change during a pause', flush=True)


def foresight(browser):
    """The rail's promises, against doing what it says."""
    browser.click('reset'); browser.click('speed:10')
    # One sequence on the controlled clock: between two, a slow machine's real time would close the window.
    after = browser.sequence([(0, L1, 'mousedown', 0, 0), (1000, L1, 'mouseup', 0, 0), (100, L1, 'mousemove', 0, 0),
                              (0, L1, 'mousedown', 0, 0), (400, L1, 'mouseup', 0, 0), (9000, L1, 'mousemove', 0, 0)])
    state = browser.js('return demoSequenceFrames[2]')
    assert state['timeline']['phase'] == 'ReleaseWindow', state['timeline']
    said = dict(state['timeline']['next'])
    assert said['Tap again'].startswith('Scroll down'), said
    assert after['demo']['output']['wheel'] > state['demo']['output']['wheel'], said
    countdowns = after['demo']['countdowns']
    assert countdowns == [], countdowns
    browser.click('reset')
    print('PASS: the next steps on the rail are what the gesture then does', flush=True)


def recipes(browser):
    browser.click('reset'); browser.click('speed:1')
    for index, reached in ((1, lambda d: d['output']['text'] == 'g'), (4, lambda d: d['mode'] == 'Cursor Gyro'),
                           (6, lambda d: d['mode'] == 'Gamepad'), (8, lambda d: d['output']['wheel'] > 2)):
        browser.click(f'recipe:{index}')
        browser.wait(lambda: browser.snapshot()['replaying'], 'recipe started')
        browser.wait(lambda: not browser.snapshot()['replaying'], 'recipe finished')
        demo = browser.snapshot()['demo']
        assert reached(demo) and demo['error'] is None, (index, demo['mode'], demo['output'])
    browser.click('reset')
    print('PASS: the playground performs its own gestures through the real engine', flush=True)


def run(browser):
    for check in (keyboard, fingers, latches, foresight, recipes):
        check(browser)
