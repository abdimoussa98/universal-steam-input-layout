"""The words on the drawn controller against what the layouts really do.

The truth is tests/fixtures/demo-labels.json, made by the Python simulator the rest of the repository trusts: every
control tapped and held in 69 to 77 states of each of six layouts. The page is driven to each state with the pointer,
its visible text is read back by position, and the two are compared here with this file's own names. A label that is
missing, misplaced, invented or left over from another layer fails, and so does any word that is neither a label nor a
name printed on the real controller.
"""
import json
from pathlib import Path

TRUTH = json.loads((Path(__file__).resolve().parents[1] / 'tests/fixtures/demo-labels.json').read_text())
# What the page must call each output. Written out here, not read from the page or from Rust.
KEYS = {
    'ESCAPE': 'Esc', 'TAB': 'Tab', 'RETURN': 'Enter', 'BACKSPACE': 'Bksp', 'DELETE': 'Del', 'INSERT': 'Ins', 'HOME': 'Home',
    'END': 'End', 'PAGE_UP': 'PgUp', 'PAGE_DOWN': 'PgDn', 'CAPSLOCK': 'Caps', 'NUM_LOCK': 'Num', 'SPACE': 'Space',
    'LEFT_SHIFT': 'Shift', 'RIGHT_SHIFT': 'R Shift', 'LEFT_CONTROL': 'Ctrl', 'RIGHT_CONTROL': 'R Ctrl', 'LEFT_ALT': 'Alt',
    'RIGHT_ALT': 'R Alt', 'LEFT_WINDOWS': 'Win', 'DASH': '−', 'EQUALS': '=', 'LEFT_BRACKET': '[', 'RIGHT_BRACKET': ']',
    'BACKSLASH': '\\', 'FORWARD_SLASH': '/', 'SEMICOLON': ';', 'SINGLE_QUOTE': "'", 'COMMA': ',', 'PERIOD': '.',
    'BACK_TICK': '`', 'UP_ARROW': '↑', 'DOWN_ARROW': '↓', 'LEFT_ARROW': '←', 'RIGHT_ARROW': '→',
    'mouse_button LEFT': 'Left click', 'mouse_button RIGHT': 'Right click', 'mouse_button MIDDLE': 'Middle',
    'mouse_button BACK': 'Back', 'mouse_button FORWARD': 'Fwd', 'mouse_wheel SCROLL_UP': 'Scroll ↑',
    'mouse_wheel SCROLL_DOWN': 'Scroll ↓', 'pointer': 'Mouse', 'scroll': 'Scroll',
    'Modifier 0': 'Mod 0', 'Modifier 1': 'Mod 1', 'Modifier 2': 'Mod 2', 'Fn Layer': 'Fn', 'Menu Keys': 'Menu Keys',
    'mode Base': 'Base', 'mode Gyro': 'Gyro', 'mode Cursor Gyro': 'Cursor', 'mode Steering': 'Steering', 'mode Gamepad': 'Gamepad',
    'stick 0': 'L stick', 'stick 1': 'R stick', 'trigger 1': 'LT', 'trigger 2': 'RT',
    'xinput_button A': 'A', 'xinput_button B': 'B', 'xinput_button X': 'X', 'xinput_button Y': 'Y',
    'xinput_button SHOULDER_LEFT': 'LB', 'xinput_button SHOULDER_RIGHT': 'RB', 'xinput_button JOYSTICK_LEFT': 'L3',
    'xinput_button JOYSTICK_RIGHT': 'R3', 'xinput_button SELECT': 'View', 'xinput_button START': 'Menu',
    'xinput_button DPAD_UP': '↑', 'xinput_button DPAD_DOWN': '↓', 'xinput_button DPAD_LEFT': '←', 'xinput_button DPAD_RIGHT': '→',
}
# The names printed on the controllers, which stay whatever the layer. The menu buttons and the D-pad have pictures.
PRINTED = {
    'switch/left_bumper': 'L1', 'switch/right_bumper': 'R1', 'left_trigger/edge': 'L2', 'right_trigger/edge': 'R2',
    'switch/button_back_left_upper': 'L4', 'switch/button_back_left': 'L5', 'switch/button_back_right_upper': 'R4',
    'switch/button_back_right': 'R5', 'switch/button_capture': 'Mute', 'button_diamond/button_a': 'A',
    'button_diamond/button_b': 'B', 'button_diamond/button_x': 'X', 'button_diamond/button_y': 'Y',
    'joystick/click': 'L3', 'right_joystick/click': 'R3',
}
# The Edge has shapes there, which are drawn. `browser_look` checks those.
SHAPES = {f'button_diamond/button_{key}' for key in 'abxy'}
WAYS = {'up': (0, -1), 'right': (1, 0), 'down': (0, 1), 'left': (-1, 0)}


def name(output):
    return KEYS.get(output, output)


def expected(controller, state, faces=False):
    """Every word a person should read, by control and by where on it. With two `faces` a pad has touching and pressing it
    each on its own, and says on each whether there is nothing to do."""
    words = {}
    for control, does in state['buttons'].items():
        lines = [name(does['tap'])] if 'tap' in does else []
        lines += [f"hold {name(does['hold'])}"] if 'hold' in does else ['full pull'] if does.get('full') else []
        # The Edge's small menu buttons have no room for all of the longest one.
        words[f'control:{control}'] = ['Menu Keys' if controller == 'dse' and line == 'hold Menu Keys' else line for line in lines]
    for source, does in state['sticks'].items():
        words[f'stick:{source}'] = {'up': name(does['whole'])} if 'whole' in does else {way: name(v) for way, v in does.items()}
    for source, does in state['pads'].items():
        touch = {way: name(does[f'swipe {way}']) for way in WAYS if f'swipe {way}' in does}
        press = {way: name(does[f'press {way}']) for way in (*WAYS, 'centre') if f'press {way}' in does}
        if len(press) == 5 and len(set(press.values())) == 1:
            press = {'centre': press['centre']}
        if faces:
            press = press or {'centre': 'nothing'}
            # Over the word for a double tap, what resting does is a little above the middle.
            touch['up' if 'circle' in does else 'centre'] = name(does['touch']) if 'touch' in does else 'swipe' if touch else 'nothing'
        # The keys stand in the middle, and then the word for a touch over them.
        elif 'touch' in does:
            touch['up' if press else 'centre'] = name(does['touch'])
        elif touch and not press:
            touch['centre'] = 'swipe'
        if 'circle' in does:
            touch['down'] = f"double tap and {name(does['circle'])}"
        # Touching and swiping are plain words on the pad, pressing is on keys.
        words[f'pad:{source}'] = touch if touch or press else {'centre': 'nothing'}
        words[f'map:{source}'] = press
    return words


def place(at):
    x, y = at
    if max(abs(x), abs(y)) < 0.15:
        return 'centre'
    return ('right' if x > 0 else 'left') if abs(x) > abs(y) else ('down' if y > 0 else 'up')


def read(controller, words):
    """The same shape, from the text on the screen, and what is written that belongs to no control."""
    found, strays, printed = {}, [], []
    for word in words:
        owner, text = word['owner'], word['text']
        if owner is None:
            strays.append(text)
            continue
        kind, source = owner.split(':')
        if kind == 'control':
            if text == PRINTED.get(source) and 'name' in word['kind']:
                printed.append(source)
                continue
            found.setdefault(owner, []).append((word['at'][1], text))
        else:
            spots = found.setdefault(owner, {})
            spot = place(word['at'])
            spots[spot] = f'{spots[spot]} and {text}' if spot in spots else text
    for owner, lines in found.items():
        if isinstance(lines, list):
            found[owner] = [text for _, text in sorted(lines)]
    return found, strays, printed


def compare(controller, state, words, held, faces=False):
    want = expected(controller, state, faces)
    got, strays, printed = read(controller, words)
    wrong = [f'"{text}" stands on no control' for text in strays]
    names = set(PRINTED) - (SHAPES if controller == 'dse' else {'switch/button_capture'})
    if sorted(printed) != sorted(names):
        wrong.append(f'names on the controller: {sorted(printed)}')
    for owner in sorted(set(want) | set(got)):
        control = owner.split(':')[1]
        if control in held:
            # It keeps the label it was pressed under, unless a layer that came since has it send something else.
            if control in state['sending'] and name(state['sending'][control]) not in got.get(owner, []):
                wrong.append(f"{owner}: says {got.get(owner)}, keeps {state['sending'][control]} down")
            continue
        if (want.get(owner) or None) != got.get(owner):
            wrong.append(f'{owner}: says {got.get(owner)}, does {want.get(owner)}')
    return wrong


VISIT = '''
  const [states, faces] = args, seen = [];
  // What the drawing says to click, and with two faces on the pads also what those say to touch.
  const settled = () => { for (const motion of document.getAnimations()) motion.finish(); };
  const words = async () => {
    settled();
    const said = demoPage.words(), on = kind => word => word.owner?.startsWith(kind);
    if (!faces) return said;
    await demoPage.mode('touch');
    settled();
    const touched = demoPage.words();
    await demoPage.mode('click');
    const both = [...said.filter(on('pad:')), ...touched.filter(on('map:'))].map(word => word.text);
    if (both.length) throw new Error(`A pad shows both its faces: ${both}`);
    return [...said, ...touched.filter(on('pad:'))];
  };
  demoClock.begin();
  try {
    for (const moves of states) {
      demoPage.find('#reset').click(); demoPage.speed(1);
      await demoPage.gesture(moves);
      await demoPage.settle(500);
      seen.push({words: await words(), engine: demoPage.engine().stack.length,
        held: [...document.querySelectorAll('[data-control][data-held]')].map(node => node.dataset.control)});
    }
  } finally { demoClock.end(); }
  return seen;
'''


def choose(browser, controller, variant):
    browser.js('''demoPage.find(`[data-controller="${arguments[0]}"]`).click();
                  demoPage.find(`[data-variant="${arguments[1]}"]`).click()''', controller, variant)
    browser.run('await demoPage.frames(3)')


PLANTED = {
    'an invented key on a bumper': """const [svg] = document.querySelectorAll('[data-control="switch/left_bumper"]'), more = svg.querySelector('.tap').cloneNode();
        more.textContent = 'O'; more.setAttribute('y', Number(more.getAttribute('y')) + 14); svg.append(more);""",
    'a wrong letter': "demoPage.find('control:button_diamond/button_y').querySelector('.tap').textContent = 'T';",
    'a missing label': "demoPage.find('control:dpad/dpad_west').querySelector('.tap').textContent = '';",
    'two directions swapped': """const ways = [...demoPage.find('stick:joystick').querySelectorAll('.way')].filter(n => n.textContent), [a, b] = ways;
        [a.textContent, b.textContent] = [b.textContent, a.textContent];""",
    'a word on nothing': "const word = document.querySelector('.name').cloneNode(); word.textContent = 'H'; document.querySelector('.controller').append(word);",
    'a swipe written as a press': "demoPage.find('map:left_trackpad').append([...demoPage.find('pad:left_trackpad').querySelectorAll(':scope > .way')].find(n => n.textContent));",
    'a missing key on a pad': "demoPage.find('map:right_trackpad').querySelector('[data-way]').remove();",
    'a stick click off its stick': "demoPage.find('control:right_joystick/click').querySelector('.tap').remove();",
}


def planted(browser):
    """The check has to notice what it is there for: each fault is put on the page, and must be reported."""
    layout = TRUTH[0]
    base = next(s for s in layout['states'] if s['state'] == 'Base')
    def clean():
        browser.request('POST', f'/session/{browser.session}/refresh', {})
        browser.wait(lambda: browser.js('return document.body.classList.contains("ready")'), 'the page is back')

    for what, script in PLANTED.items():
        clean()
        view = browser.run(VISIT, [base['gesture']])[0]
        assert not compare(layout['controller'], base, view['words'], view['held']), 'Base reads right before anything is planted'
        words = browser.js(script + ' return demoPage.words();')
        assert compare(layout['controller'], base, words, []), f'{what} went unnoticed'
    clean()
    print(f'PASS: the label check reports each of {len(PLANTED)} faults planted on the page', flush=True)


def tried(browser, on):
    """Put up the trackpads that are there to be tried, or the usual ones."""
    if (browser.js('return demoPage.find("#faces").getAttribute("aria-pressed")') == 'true') != on:
        browser.click('#faces')
    browser.wait(lambda: browser.js('return Boolean(document.querySelector(".surface.faces"))') == on, 'the other trackpads are up')


def truth(browser, faces=False):
    """Every state of every layout: all that is written, against all that happens."""
    planted(browser)
    tried(browser, faces)
    count, layouts = 0, TRUTH[::2] if faces else TRUTH
    for layout in layouts:
        controller, variant = layout['controller'], layout['variant']
        choose(browser, controller, variant)
        seen = browser.run(VISIT, [state['gesture'] for state in layout['states']], faces)
        for state, view in zip(layout['states'], seen):
            wrong = compare(controller, state, view['words'], view['held'], faces)
            assert not wrong, f"{controller} {variant}, {state['state']}:\n  " + '\n  '.join(wrong)
            count += sum(len(v) for v in expected(controller, state, faces).values())
    print(f'PASS: {count} labels in {sum(len(l["states"]) for l in layouts)} states of {len(layouts)} layouts{", with the new trackpads," * faces} say what the simulator did', flush=True)


PRESS = '''
  const [moves, places] = args, sent = [];
  demoClock.begin();
  try {
    for (const place of places) {
      demoPage.find('#reset').click(); demoPage.speed(1);
      await demoPage.gesture(moves);
      await demoPage.settle(500);
      const before = demoPage.engine().output.sequence;
      const since = () => demoPage.engine().output.events.filter(e => e.sequence > before && ['down', 'tap'].includes(e.kind)).map(e => e.detail);
      let held;
      if (place.swipe) {
        await demoPage.mode('touch');
        held = await demoPage.swipe(...place.swipe, since);
        await demoPage.mode('click');
      } else {
        demoPage.point('pointerdown', place);
        await demoPage.settle(60);
        held = since();
        demoPage.point('pointerup', place);
      }
      await demoPage.settle(900);
      sent.push([held, since()]);
    }
  } finally { demoClock.end(); }
  return sent;
'''
PRESSED = ('Base', 'Base + mod0', 'Base + mod2', 'Base + fn', 'Gamepad', 'Menu Keys')


def outputs(state, words, held):
    """Each word on the drawing with the output a press on it must send, or a swipe its way, where that sends one by itself."""
    for word in words:
        kind, _, source = (word['owner'] or '').partition(':')
        if source in held or not kind or 'name' in word['kind']:
            continue
        if kind == 'control':
            output, text = state['buttons'].get(source, {}).get('tap'), word['text']
        else:
            does = state[{'stick': 'sticks'}.get(kind, 'pads')].get(source, {})
            spot = place(word['at'])
            output, text = does.get({'stick': '', 'pad': 'swipe ', 'map': 'press '}[kind] + spot), word['text']
        if output and text == name(output) and not output.startswith(('mode ', 'trigger ', 'stick ', 'pointer')):
            yield word, output


def deed(word):
    """What a person does with a word: a swipe for one on a pad, a click for any other."""
    way = WAYS.get(place(word['at']))
    if word['owner'].startswith('pad:') and way:
        return {'swipe': [word['owner'], way]}
    x, y, wide, high = word['box']
    return [x + wide / 2, y + high / 2]


def presses(browser, faces=False):
    """A click on a word, or a swipe its way, sends what the word says."""
    tried(browser, faces)
    count = 0
    for layout in TRUTH[::2] if faces else TRUTH:
        controller, variant = layout['controller'], layout['variant']
        choose(browser, controller, variant)
        for state in layout['states']:
            if state['state'] not in PRESSED[:1 if variant == 'alternative' else None]:
                continue
            view = browser.run(VISIT, [state['gesture']], faces)[0]
            wanted = list(outputs(state, view['words'], view['held']))
            places = [deed(word) for word, _ in wanted]
            for (word, output), (held, sent) in zip(wanted, browser.run(PRESS, state['gesture'], places)):
                said = f"{controller} {variant}, {state['state']}: {word['owner']} \"{word['text']}\""
                assert output in sent, f'{said} sent {sent}, not {output}'
                # Letting go can send more: a pad pressed while L1 is held scrolls once, in the layout as here.
                assert set(held) <= {output}, f'{said} also sent {held}'
            count += len(wanted)
    print(f'PASS: a click on each of {count} words{", with the new trackpads," * faces} or a swipe for those on a pad, sent what the word says', flush=True)
