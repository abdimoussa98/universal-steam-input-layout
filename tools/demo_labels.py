"""What every control really does in every layer, for checking what the playground draws on it.

    python3 -m tools.demo_labels                    # web-app/tests/fixtures/demo-labels.json
    python3 -m tools.demo_labels --table ibex       # print one controller's map to read

No binding is read here. A *state* is a gesture that ends with some buttons still held (L1 held is `Mod 0`), and for
each control the reviewed simulator then really taps it and really holds it. The fixture keeps what came of it as raw
output names: `F`, `mouse_button LEFT`, `Modifier 0`. The Rust labels and the text on the rendered page are both
compared with it, so a label that is missing, misplaced or invented fails.

`sending` is what the buttons held in that state keep down by then, which is their label for as long as they are held.

A label is one of:
  an output      the key, mouse button, wheel step or gamepad button it sends
  a layer        what holding it opens: `Modifier 0`, `Fn Layer`
  `mode X`       it types nothing, and the layout is in mode X once everything is let go
  `pointer`, `stick N`, `trigger N`    what moves the pointer, a gamepad stick or a gamepad trigger
"""
import argparse
import copy
import json
from pathlib import Path

from steam_layout.flow_model import resolve
from steam_layout.simulator import Simulator
from tools.demo_fuzz import layouts

ROOT = Path(__file__).resolve().parents[1]
FIXTURE = ROOT / 'web-app/tests/fixtures/demo-labels.json'
SELECT, START = 'switch/button_menu', 'switch/button_escape'
L3, R3 = 'joystick/click', 'right_joystick/click'
BUMPERS = ('switch/left_bumper', 'switch/right_bumper')
TRIGGERS = ('left_trigger/edge', 'right_trigger/edge')
DIRECTIONS = {'up': 'dpad_north', 'right': 'dpad_east', 'down': 'dpad_south', 'left': 'dpad_west'}
BUTTONS = (
    *('button_diamond/button_' + c for c in 'abxy'), *('dpad/' + d for d in DIRECTIONS.values()), *BUMPERS, *TRIGGERS,
    SELECT, START, L3, R3, 'switch/button_back_left_upper', 'switch/button_back_left',
    'switch/button_back_right_upper', 'switch/button_back_right', 'switch/button_capture')
MODES = ('Gyro', 'Steering', 'Cursor Gyro', 'Menu Keys', 'Gamepad')
TAP = 60
# Longer than any chain of delays in the layouts, so a hold has reached its end and a tap's windows have closed.
SETTLE = 900


def menu_click(menu, stick):
    """Hold a menu button, click a stick, let go of the stick and then the menu button."""
    return [(0, menu, True), (260, stick, True), (70, stick, False), (120, menu, False), (400, '', False)]


def states(variant):
    """Each state's name and the gesture that reaches it, as (wait before, control, down)."""
    left, right = TRIGGERS if variant == 'alternative' else BUMPERS
    held = {
        '': [],
        'mod0': [(0, left, True)],
        'mod1': [(0, right, True)],
        'mod2': [(0, left, True), (400, right, True)],
        'mod2 reversed': [(0, right, True), (400, left, True)],
        'fn': [(0, SELECT, True)],
        'fn start': [(0, START, True)],
        # Tapped, and then held: on Base the wheel repeats.
        'mod0 again': [(0, left, True), (60, left, False), (60, left, True)],
        'mod1 again': [(0, right, True), (60, right, False), (60, right, True)],
    }
    modes = {
        'Base': [],
        'Gyro': [(0, left, True), (60, right, True), (60, right, False), (60, left, False), (400, '', False)],
        'Steering': menu_click(START, L3),
        'Cursor Gyro': menu_click(SELECT, R3),
        'Gamepad': menu_click(START, R3),
        'Menu Keys': [(0, SELECT, True), (40, START, True), (320, START, False), (30, SELECT, False), (300, '', False)],
    }
    for mode, enter in modes.items():
        for name, buttons in held.items():
            yield f'{mode} + {name}' if name else mode, enter + buttons
    # Any other button held: every one of them on Base, and in each mode a trigger and a face button.
    for mode, enter in modes.items():
        for control in BUTTONS if mode == 'Base' else ('left_trigger/edge', 'button_diamond/button_a'):
            if control not in (left, right, SELECT, START):
                yield f'{mode} + {control}', enter + [(0, control, True)]
    # A button that was held before the layer came, and may send that layer's key now.
    for control in ('left_trigger/edge', 'right_trigger/edge', 'button_diamond/button_a', 'dpad/dpad_north', BUMPERS[1]):
        if control not in (left, right):
            yield f'Base + {control}, mod0', [(0, control, True), (300, left, True)]
            yield f'Base + {control}, fn', [(0, control, True), (300, SELECT, True)]


class Watched(Simulator):
    """The simulator, keeping beside its log which control's binding wrote each line."""
    def __init__(self, layout):
        self.cause, self.causes = None, []
        super().__init__(layout)

    def _note(self, what, detail):
        super()._note(what, detail)
        self.causes.append(self.cause)

    def _run(self, entry, **how):
        self.cause = '/'.join(entry.control)
        super()._run(entry, **how)

    def _fire(self, key, act):
        self.cause = '/'.join(act.entry.control)
        super()._fire(key, act)


def play(sim, events, full=True):
    for wait, control, down in events:
        sim.wait(wait)
        parts = [tuple(control.split('/'))] if control else []
        if control in TRIGGERS and full:                  # a pull all the way presses the edge and then the click
            parts.insert(len(parts) if down else 0, (parts[0][0], 'click'))
        for part in parts:
            (sim.press if down else sim.release)(part)
    return sim


def fork(sim):
    # What was read from the layout never changes, and is most of the simulator's weight.
    return copy.deepcopy(sim, {id(fixed): fixed for fixed in (sim.layout, sim._cache, sim._shifts, sim._inverted)})


def mode(sim):
    return next((title for title in reversed(sim.stack) if title in MODES), 'Base')


def outcome(before, events, settle=SETTLE, full=True):
    """What a gesture sends from here, else the layer it opens, else the mode it leaves the layout in.

    Opening a layer can make a button that was held already send something else, such as F12 from a trigger under Fn.
    That is the trigger's doing, and no reason to write F12 on the menu button. The other way round, a control still
    does its own output while another one holds the same key down.
    """
    sim = fork(before)
    others = {'/'.join(control) for control in before.held} - {control for _, control, _ in events}
    start = len(sim.log)
    play(sim, events, full).wait(settle)
    log = list(zip(sim.log, sim.causes))[start:]
    typed = list(dict.fromkeys(line[2] for line, cause in log if line[1] in ('down', 'tap') and cause not in others))
    if typed:
        return ' + '.join(typed)
    opened = [title.split(': ')[-1] for title in sim.stack if title not in before.stack]
    opened = [title for title in opened if title.startswith('Modifier ') or title in ('Fn Layer', 'Menu Keys')]
    if opened and any(down and tuple(control.split('/')) in sim.held for _, control, down in events):
        return opened[-1]
    for control in sorted(sim.held):
        sim.release(control)
    sim.wait(400)
    return f'mode {mode(sim)}' if mode(sim) != mode(before) else None


def sending(sim):
    """What each held button keeps down at this moment. A layer that came up since can have given it another key."""
    found = {}
    for act in sim.acts.values():
        control = '/'.join(act.entry.control)
        control = control.replace('_trigger/click', '_trigger/edge')
        if act.down and control in BUTTONS:
            found.setdefault(control, set()).update(act.down)
    return {control: ' + '.join(sorted(outputs)) for control, outputs in sorted(found.items())}


def group(sim, source):
    """The mode and settings of what a stick, pad or trigger does by itself."""
    for title in reversed(sim.stack):
        own = sim.layout.active(title).get(source)
        if own is not None:
            shifted = sim._shifted(title, source)
            found = sim.layout.groups[shifted] if shifted else own
            return found['mode'], found.get('settings') or {}
    return None, {}


def button(sim, control):
    down = [(0, control, True)]
    tap, hold = outcome(sim, down + [(TAP, control, False)]), outcome(sim, down)
    result = dict(tap=tap)
    if hold != tap:
        result['hold'] = hold
    if control in TRIGGERS:
        kind, settings = group(sim, control.split('/')[0])
        if kind == 'trigger' and tap is None and settings.get('output_trigger', '0') != '0':
            result['tap'] = f"trigger {settings['output_trigger']}"
            result.pop('hold', None)
        elif tap and outcome(sim, down, full=False) is None:
            result['full'] = True
    return {name: value for name, value in result.items() if value}


def stick(sim, source):
    """What pushing a stick all the way in each direction sends, or what it steers."""
    result = {name: outcome(sim, [(0, f'{source}/{part}', True)], TAP) for name, part in DIRECTIONS.items()}
    kind, settings = group(sim, source)
    side = settings.get('output_joystick', '1' if source.startswith('right') else '0')     # unset: its own side
    result['whole'] = {'joystick_mouse': 'pointer', 'joystick_move': f'stick {side}'}.get(kind)
    return {name: value for name, value in result.items() if value}


def pad(sim, source):
    """The two layers of a pad: what a touch does, and what a press does at the centre and out on the ring."""
    whole = source == 'center_trackpad'
    half = 'switch/left_trackpad_touch' if whole else f"switch/{source.split('_')[0]}_trackpad_touch"
    touch = [(0, half, True), (0, f'{source}/touch', True)]
    lift = [(TAP, f'{source}/touch', False), (0, half, False)]
    click = ([(20, 'switch/left_click', True)] if whole else [(20, '', False)]) + [(0, f'{source}/click', True)]
    touched, clicked = group(play(fork(sim), touch), source)[0], group(play(fork(sim), touch + click), source)[0]
    result = {}
    if touched == 'absolute_mouse':
        result['touch'] = 'pointer'
        circle = play(fork(sim), touch + lift + [(50, half, True), (0, f'{source}/edge', True), (0, f'{source}/touch', True),
                                               (0, f'{source}/dpad_north', True)])
        if group(circle, source)[0] == 'scrollwheel':
            result['circle'] = 'scroll'
    for name, part in DIRECTIONS.items():
        if touched == '2dscroll':
            result[f'swipe {name}'] = outcome(sim, touch + [(20, f'{source}/{part}', True), (0, f'{source}/{part}', False)], TAP)
        ring = [(0, f'{source}/edge', True)] + touch + click
        # A thumb that stays put presses a direction only where the pad is a D-pad while it is down.
        direction = [(0, f'{source}/{part}', True)] if clicked == 'dpad' or group(play(fork(sim), ring), source)[0] == 'dpad' else []
        result[f'press {name}'] = outcome(sim, ring + direction, TAP)
    result['press centre'] = outcome(sim, touch + click, TAP)
    return {name: value for name, value in result.items() if value}


def survey(layout, variant):
    known = {f'{source}/{name}' for title in layout.presets for source, own in layout.active(title).items()
             for name in own.get('inputs', {})}
    pads = [s for s in ('left_trackpad', 'right_trackpad', 'center_trackpad') if any(c.startswith(s) for c in known)]
    for name, gesture in states(variant):
        if gesture and gesture[-1][1] and gesture[-1][1] not in known:
            continue
        sim = play(Watched(layout), gesture)
        sim.wait(600)
        yield dict(state=name, gesture=gesture, stack=list(sim.stack), mode=mode(sim), sending=sending(sim),
                   buttons={c: button(sim, c) for c in BUTTONS if c in known and tuple(c.split('/')) not in sim.held},
                   sticks={s: stick(sim, s) for s in ('joystick', 'right_joystick')}, pads={s: pad(sim, s) for s in pads})


def generate():
    return [dict(controller=controller, variant=variant, **({} if gyro == 'always' else dict(gyro=gyro)),
                 states=list(survey(layout, variant))) for controller, variant, gyro, layout in layouts()]


def table(surveys, controller, variant, gyro='always'):
    for entry in surveys:
        if (entry['controller'], entry['variant'], entry.get('gyro', 'always')) != (controller, variant, gyro):
            continue
        for state in entry['states']:
            print(f"\n=== {state['state']}  [{' > '.join(state['stack'])}]")
            for kind in ('buttons', 'sticks', 'pads'):
                for control, result in state[kind].items():
                    print(f'  {control:34} ' + ('; '.join(f'{name}: {value}' for name, value in result.items()) or '—'))


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('output', type=Path, nargs='?', default=FIXTURE)
    parser.add_argument('--table', metavar='CONTROLLER', help="Print this controller's map instead of writing the fixture")
    parser.add_argument('--variant', default='default')
    parser.add_argument('--gyro', default='always')
    args = parser.parse_args()
    surveys = generate()
    if args.table:
        return table(surveys, args.table, args.variant, args.gyro)
    args.output.write_text(json.dumps(surveys, separators=(',', ':')) + '\n')
    print(f'Wrote {args.output}')


if __name__ == '__main__':
    main()
