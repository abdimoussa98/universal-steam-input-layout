"""Random physical input through the reviewed simulator, for checking the browser engine beyond authored gestures.

    python3 -m tools.demo_fuzz out/fuzz.json                 # 8 sessions per layout, seed 1
    python3 -m tools.demo_fuzz out/fuzz.json --sessions 400 --seed 7
    DEMO_FUZZ_TRACES=$PWD/out/fuzz.json cargo test --manifest-path web-app/Cargo.toml fuzz

Each session is a list of presses, releases and waits that a hand could make on that controller. The Rust test
replays it and compares the stack, the held outputs and everything typed after every step. The same seed always
gives the same sessions, and a small set is committed (web-app/tests/fixtures/demo-fuzz.json) so CI runs it.
"""
import argparse
import collections
import json
from pathlib import Path
import random

from steam_layout.model import Layout
from steam_layout.simulator import Simulator

ROOT = Path(__file__).resolve().parents[1]
CATALOG = ROOT / 'web-app/profiles/demo-layouts.json'
FIXTURE = ROOT / 'web-app/tests/fixtures/demo-fuzz.json'
WAITS = (0, 1, 5, 20, 40, 60, 100, 149, 150, 151, 199, 200, 201, 250, 299, 300, 301, 350, 500, 700)
DIRECTIONS = ('dpad_north', 'dpad_east', 'dpad_south', 'dpad_west')
OPPOSITE = {'dpad_north': 'dpad_south', 'dpad_south': 'dpad_north', 'dpad_east': 'dpad_west', 'dpad_west': 'dpad_east'}
MENUS = ('switch/button_menu', 'switch/button_escape')


def controls(layout):
    """Every input the layout binds anywhere, without the ones no hand presses."""
    found = {f'{source}/{name}' for title in layout.presets for source, group in layout.active(title).items()
             for name in group.get('inputs', {})}
    return sorted(c for c in found if not c.endswith('/always_on_action') and '/scroll_' not in c
                  and not c.startswith('center_trackpad/dpad'))


class Hand:
    """What is held, and which next moves are physically possible."""

    def __init__(self, rng, names):
        self.rng, self.names, self.held = rng, set(names), []

    def _toggle(self, control, down):
        if control not in self.names or (control in self.held) == down:
            return []
        self.held.append(control) if down else self.held.remove(control)
        return [(control, down)]

    def _stick(self, source, direction, out):
        """A thumb pushes a stick out (it touches, then the direction, then the rim) or lets it come back."""
        events = []
        if out:
            events += self._toggle(f'{source}/touch', True)
            if f'{source}/{OPPOSITE[direction]}' not in self.held:
                events += self._toggle(f'{source}/{direction}', True)
            if self.rng.random() < .7:
                events += self._toggle(f'{source}/edge', True)
        else:
            events += self._toggle(f'{source}/edge', False)
            for name in DIRECTIONS:
                events += self._toggle(f'{source}/{name}', False)
            if self.rng.random() < .6:
                events += self._toggle(f'{source}/touch', False)
        return events

    def _pad(self, source, control):
        """A thumb on a pad: a click holds, a direction holds while the pad is clicked, and is a swipe otherwise.

        A swipe is a pulse. Holding one down is something no pad reports, and Base's swipes and the layers they
        add would chase each other for as long as it lasted.
        """
        events = self._toggle(f'{source}/touch', True)
        if control.endswith(('/click', '/edge')) or f'{source}/click' in self.held:
            return events + self._toggle(control, True)
        return events + self._toggle(control, True) + self._toggle(control, False)

    def _lift(self, source, name):
        """Directions let go before the click, and everything on the pad before the touch."""
        events, parts = [], [*DIRECTIONS, 'edge'] + (['click'] if name == 'touch' else [])
        for part in parts if name in ('click', 'touch') else ():
            events += self._toggle(f'{source}/{part}', False)
        return events + self._toggle(f'{source}/{name}', False)

    def move(self):
        rng = self.rng
        if self.held and rng.random() < .52:
            control = rng.choice(self.held)
            source, name = control.split('/')
            if source.endswith('joystick') and name in (*DIRECTIONS, 'edge', 'touch'):
                return self._stick(source, name, False)
            if source.endswith('trackpad'):
                return self._lift(source, name)
            return self._toggle(control, False)
        if rng.random() < .3:
            return self._stick(rng.choice(('joystick', 'right_joystick')), rng.choice(DIRECTIONS), True)
        if rng.random() < .25:
            return self._toggle(rng.choice(MENUS), True)
        control = rng.choice(sorted(self.names))
        source, name = control.split('/')
        if source.endswith('joystick') and name in (*DIRECTIONS, 'edge'):
            return self._stick(source, rng.choice(DIRECTIONS), True)
        if name in OPPOSITE and f'{source}/{OPPOSITE[name]}' in self.held:
            return []
        if source.endswith('trackpad') and name != 'touch':
            return self._pad(source, control)
        if len(self.held) > 6:
            return []
        return self._toggle(control, True)


def presses(log):
    """What a keyboard would see: every output that went from up to down, and every tick, in order.

    Like the simulator's own `typed`, a key handed to another binding in the same instant carries on (A37). Two
    bindings can also hold one key at once; the second finds it down already, which is no new press.
    """
    found, held, handed = [], collections.Counter(), {}
    for ms, what, detail in log:
        if what == 'tap':
            found.append(detail)
        elif what == 'down':
            held[detail] += 1
            if held[detail] == 1 and handed.pop(detail, None) != ms:
                found.append(detail)
        elif what in ('up', 'handover') and held[detail]:
            held[detail] -= 1
            if what == 'handover' and not held[detail]:
                handed[detail] = ms
    return found


def session(layout, rng, length):
    sim, hand, steps = Simulator(layout), Hand(rng, controls(layout)), []

    def step(control, down):
        if control:
            (sim.press if down else sim.release)(tuple(control.split('/')))
        steps.append(dict(at=sim.now, control=control, down=down, stack=list(sim.stack), outputs=sim.down(),
                          typed=presses(sim.log)))
    for _ in range(length):
        sim.wait(rng.choice(WAITS))
        for control, down in hand.move():
            step(control, down)
    while hand.held:                                    # let go of everything, then leave time for every window
        sim.wait(rng.choice(WAITS))
        control = hand.held[-1]
        source, name = control.split('/')
        for control, down in hand._lift(source, name) if source.endswith('trackpad') else hand._toggle(control, False):
            step(control, down)
    sim.wait(1500)
    step('', False)
    return steps


def compact(steps):
    """Only what changed since the step before: a stack or key list that stays the same is left out."""
    result, stack, outputs, typed = [], None, None, []
    for step in steps:
        row = dict(at=step['at'], control=step['control'], down=step['down'])
        if step['stack'] != stack:
            row['stack'] = stack = step['stack']
        if step['outputs'] != outputs:
            row['outputs'] = outputs = step['outputs']
        if step['typed'] != typed:
            row['typed'] = step['typed'][len(typed):]
            typed = step['typed']
        result.append(row)
    return result


def layouts():
    """The tagged releases the browser catalog was compiled from."""
    import subprocess
    from steam_layout import controllers
    for entry in json.loads(CATALOG.read_text()):
        name, version, variant = entry['controller'], entry['version'], entry['variant']
        gyro = entry.get('gyro', 'always')
        path = f'versions/{name}/{version}/{controllers.get(name).stem(variant, gyro, version)}_{version}.json'
        raw = subprocess.run(['git', 'show', f"{entry['tag']}:{path}"], cwd=ROOT, check=True, capture_output=True).stdout
        yield name, variant, gyro, Layout.from_release(json.loads(raw))


def generate(sessions, seed, length):
    traces = []
    for controller, variant, gyro, layout in layouts():
        hold = {} if gyro == 'always' else dict(gyro=gyro)
        for number in range(sessions):
            name = f'fuzz {seed}/{number}'
            rng = random.Random(' '.join((name, controller, variant, *hold.values())))
            traces.append(dict(controller=controller, variant=variant, **hold, name=name,
                               steps=compact(session(layout, rng, length))))
    return json.dumps(traces, separators=(',', ':')) + '\n'


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('output', type=Path, nargs='?', default=FIXTURE)
    parser.add_argument('--sessions', type=int, default=8)
    parser.add_argument('--seed', type=int, default=1)
    parser.add_argument('--length', type=int, default=24)
    args = parser.parse_args()
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(generate(args.sessions, args.seed, args.length))
    print(f'Wrote {args.output}')


if __name__ == '__main__':
    main()
