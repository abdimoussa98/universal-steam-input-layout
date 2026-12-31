"""The words on the drawn controller against what the layouts really do.

The truth is tests/fixtures/demo-labels.json, made by the Python simulator the rest of the repository trusts: every
control tapped and held in 69 to 77 states of each layout. The page is driven to each state with the pointer,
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
    'Modifier 0': 'Mod 0', 'Modifier 1': 'Mod 1', 'Modifier 2': 'Mod 2', 'Fn Layer': 'Fn', 'Menu': 'Menu',
    'mode Base': 'Base', 'mode Gyro': 'Gyro', 'mode Gyro Cursor': 'Cursor', 'mode Steering': 'Steering', 'mode Gamepad': 'Gamepad',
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
# A click on a pad that scrolls says so without an arrow.
SCROLLS = {'Scroll ↑': 'Scroll up', 'Scroll ↓': 'Scroll down'}
WAYS = {'up': (0, -1), 'right': (1, 0), 'down': (0, 1), 'left': (-1, 0)}


def name(output):
    return KEYS.get(output, output)


def swipe_name(output):
    return {'ESCAPE': 'Escape', 'BACKSPACE': 'Backspace'}.get(output, name(output))


def expected(controller, state):
    """Every word a person should read, by control and by where on it. A pad says on its edge what touching it does, and
    inside what pressing it does, all of it in words but the arrow keys. Only where neither does anything there is nothing."""
    words = {}
    for control, does in state['buttons'].items():
        lines = [name(does['tap'])] if 'tap' in does else []
        lines += [f"hold {name(does['hold'])}"] if 'hold' in does else ['full pull'] if does.get('full') else []
        # The Edge's small menu buttons have no room for all of the longest one.
        words[f'control:{control}'] = ['Menu' if controller == 'dse' and line == 'hold Menu' else line for line in lines]
    for source, does in state['sticks'].items():
        words[f'stick:{source}'] = {'up': name(does['whole'])} if 'whole' in does else {way: name(v) for way, v in does.items()}
    for source, does in state['pads'].items():
        touch = {way: swipe_name(does[f'swipe {way}']) for way in WAYS if f'swipe {way}' in does}
        press = {way: name(does[f'press {way}']) for way in (*WAYS, 'centre') if f'press {way}' in does}
        if len(press) == 5 and len(set(press.values())) == 1:
            press = {'centre': press['centre']}
        if source == 'center_trackpad':
            press = {way: SCROLLS.get(word, word) for way, word in press.items()}
        if 'touch' in does:
            touch['up'] = name(does['touch'])
        if 'circle' in does:
            touch['down'] = 'Double tap top or bottom'
        words[f'pad:{source}'] = touch
        words[f'map:{source}'] = press or ({} if touch else {'centre': 'nothing'})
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
        if kind == 'stick' and 'felt' in word['kind']:
            continue  # What touching a stick does is done and compared in browser_page.resting.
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


def compare(controller, state, words, held):
    want = expected(controller, state)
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


# What the drawing says. It is the same to click and to touch: only how bright each word is changes.
WORDS = '''
  const read = () => {
    for (const motion of document.getAnimations()) motion.finish();
    return demoPage.words();
  };
  const words = async () => {
    // A brighter word is a hair wider too.
    const said = read(), places = all => JSON.stringify(all.map(({owner, text, at}) => [owner, text, at?.map(n => n.toFixed(2))]));
    const same = (one, other) => one.owner === other?.owner && one.text === other.text && (one.at ?? []).every((n, i) => Math.abs(n - other.at[i]) < .15);
    await demoPage.mode('touch');
    const touched = read();
    await demoPage.mode('click');
    if (said.length !== touched.length || !said.every((one, i) => same(one, touched[i]))) throw new Error(`To touch, it says ${places(touched)}, not ${places(said)}`);
    return said;
  };
'''

VISIT = WORDS + '''
  const [states] = args, seen = [];
  demoClock.begin();
  try {
    for (const moves of states) {
      demoPage.find('#reset').click(); demoPage.speed(1);
      await demoPage.gesture(moves);
      await demoPage.frames(2);
      await demoPage.settle(500);
      // The layout clock doesn't advance the drawn return from a press or swipe.
      // Compare the two modes only once their labels have settled.
      const start = performance.now();
      while (document.querySelector('#stage [data-settling]')) {
        if (performance.now()-start > 2000) throw new Error('Controller labels did not settle');
        await demoPage.frames(1);
      }
      seen.push({words: await words(), engine: demoPage.engine().stack.length,
        held: [...document.querySelectorAll('[data-control][data-held]')].map(node => node.dataset.control)});
    }
  } finally { demoClock.end(); }
  return seen;
'''


def gyro_of(entry):
    """A fixture's entry says it only for hold gyro."""
    return entry.get('gyro', 'always')


# One layout of each controller, for what doesn't depend on the other two switches.
DEFAULTS = [entry for entry in TRUTH if entry['variant'] == 'default' and gyro_of(entry) == 'always']


def choose(browser, controller, variant, gyro='always'):
    """By the page's own switches. The one for the gyro is there only when a layout with hold gyro is."""
    browser.js('''demoPage.find(`[data-controller="${arguments[0]}"]`).click();
                  document.querySelector(`[data-gyro="${arguments[2]}"]`)?.click();
                  demoPage.find(`[data-variant="${arguments[1]}"]`).click()''', controller, variant, gyro)
    browser.run('await demoPage.frames(3)')


def shown(browser, *names):
    """Those of these controllers that the page has. A new one is there from its first release on."""
    have = browser.js('return [...document.querySelectorAll("#controllers [data-controller]")].map(node => node.dataset.controller)')
    return [name for name in names or have if name in have]


# Each fault, where the check has to report it, and how it is put there.
PLANTED = {
    'an invented key on a bumper': ('control:switch/left_bumper', """const [svg] = document.querySelectorAll('[data-control="switch/left_bumper"]'), more = svg.querySelector('.tap').cloneNode();
        more.textContent = 'O'; more.setAttribute('y', Number(more.getAttribute('y')) + 14); svg.append(more);"""),
    'a wrong letter': ('control:button_diamond/button_y', "demoPage.find('control:button_diamond/button_y').querySelector('.tap').textContent = 'T';"),
    'a missing label': ('control:dpad/dpad_west', "demoPage.find('control:dpad/dpad_west').querySelector('.tap').textContent = '';"),
    'two directions swapped': ('stick:joystick', """const ways = [...demoPage.find('stick:joystick').querySelectorAll('.way')].filter(n => n.textContent), [a, b] = ways;
        [a.textContent, b.textContent] = [b.textContent, a.textContent];"""),
    'a word on nothing': ('"H"', "const word = document.querySelector('.name').cloneNode(); word.textContent = 'H'; document.querySelector('.controller').append(word);"),
    'a swipe written as a press': ('map:left_trackpad', """const pad = demoPage.find('pad:left_trackpad');
        pad.querySelector('.pad-keys').append(pad.querySelector('.pad-caption text').cloneNode(true));"""),
    'a missing swipe': ('pad:left_trackpad', "demoPage.find('pad:left_trackpad').querySelector('.pad-caption text').remove();"),
    'a missing key on a pad': ('map:right_trackpad', "demoPage.find('pad:right_trackpad').querySelector('.pad-keys text').remove();"),
    'a stick click off its stick': ('control:right_joystick/click', "demoPage.find('control:right_joystick/click').querySelector('.tap').remove();"),
}


def planted(browser):
    """The check has to notice what it is there for: each fault is put on the page, and must be reported where it is, and
    nothing else with it."""
    layout = TRUTH[0]
    base = next(s for s in layout['states'] if s['state'] == 'Base')
    def reported(script=''):
        words = browser.run(script + WORDS + 'return words();')
        return compare(layout['controller'], base, words, [])

    for what, (where, script) in PLANTED.items():
        browser.reload()
        browser.run(VISIT, [base['gesture']])
        assert not (wrong := reported()), f'Base reads right before anything is planted: {wrong}'
        wrong = reported(script)
        assert len(wrong) == 1 and wrong[0].startswith(where), f'{what} is reported as {wrong}'
    browser.reload()
    print(f'PASS: the label check reports each of {len(PLANTED)} faults planted on the page, where it is', flush=True)


def truth(browser):
    """Every state of every layout: all that is written, against all that happens."""
    planted(browser)
    count = 0
    for layout in TRUTH:
        controller, variant = layout['controller'], layout['variant']
        choose(browser, controller, variant, gyro_of(layout))
        seen = browser.run(VISIT, [state['gesture'] for state in layout['states']])
        for state, view in zip(layout['states'], seen):
            wrong = compare(controller, state, view['words'], view['held'])
            assert not wrong, f"{controller} {variant}, {state['state']}:\n  " + '\n  '.join(wrong)
            count += sum(len(v) for v in expected(controller, state).values())
    print(f'PASS: {count} labels in {sum(len(l["states"]) for l in TRUTH)} states of {len(TRUTH)} layouts say what the simulator did', flush=True)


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
        const point = place.edge ? demoPage.at(place.edge[0], ...place.edge[1].map(n => n*.9)) : place;
        demoPage.point('pointerdown', point);
        await demoPage.settle(60);
        held = since();
        demoPage.point('pointerup', point);
      }
      await demoPage.settle(900);
      sent.push([held, since()]);
    }
  } finally { demoClock.end(); }
  return sent;
'''
PRESSED = ('Base', 'Base + mod0', 'Base + mod2', 'Base + fn', 'Gamepad', 'Menu')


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
            output, text = does.get({'stick': '', 'pad': 'swipe ', 'map': 'press '}[kind] + spot), {v: k for k, v in SCROLLS.items()}.get(word['text'], word['text'])
        if output and text == (swipe_name(output) if kind == 'pad' else name(output)) and not output.startswith(('mode ', 'trigger ', 'stick ', 'pointer')):
            yield word, output


def deed(word):
    """What a person does with a word: a swipe for one on a pad, a click for any other."""
    way = WAYS.get(place(word['at']))
    if word['owner'].startswith('pad:') and way:
        return {'swipe': [word['owner'], way]}
    if word['owner'].startswith('map:') and way and word['owner'] != 'map:center_trackpad':
        # The compact cross is a legend. The real edge starts beyond its labels.
        return {'edge': [word['owner'].replace('map:', 'pad:'), way]}
    x, y, wide, high = word['box']
    return [x + wide / 2, y + high / 2]


def presses(browser):
    """A click on a word, or a swipe its way, sends what the word says."""
    count = 0
    for layout in TRUTH:
        controller, variant = layout['controller'], layout['variant']
        choose(browser, controller, variant, gyro_of(layout))
        for state in layout['states']:
            if state['state'] not in PRESSED[:1 if variant == 'alternative' else None]:
                continue
            view = browser.run(VISIT, [state['gesture']])[0]
            wanted = list(outputs(state, view['words'], view['held']))
            places = [deed(word) for word, _ in wanted]
            for (word, output), (held, sent) in zip(wanted, browser.run(PRESS, state['gesture'], places)):
                said = f"{controller} {variant}, {state['state']}: {word['owner']} \"{word['text']}\""
                assert output in sent, f'{said} sent {sent}, not {output}'
                # Letting go can send more: a pad pressed while L1 is held scrolls once, in the layout as here.
                assert set(held) <= {output}, f'{said} also sent {held}'
            count += len(wanted)
    print(f'PASS: a click on each of {count} words, or a swipe for those on a pad, sent what the word says', flush=True)
