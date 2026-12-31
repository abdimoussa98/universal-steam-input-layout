"""What ends every layer the playground shows, for checking the exits it outlines.

    python3 -m tools.demo_exits                    # web-app/tests/fixtures/demo-exits.json
    python3 -m tools.demo_exits --table ibex       # print one controller's exits to read

For each layer a gesture brings it up, and the reviewed simulator then tries everything a hand could do from there. An
exit is what takes the layer off and leads back: not what goes on to another mode. Each is written as short as it can
be, so what a button does alone isn't told again with another one:

  let go C, press C, lift S    one control, or a thumb off a stick or pad
  sticks, modifiers            both sticks pushed out, a quick tap of both modifiers
  click MENU STICK             a stick clicked while a menu button is held
  lean STICK C                 a stick pushed out and a button with it
"""
import argparse
import json
from pathlib import Path

from tools.demo_fuzz import layouts
from tools.demo_labels import (BUMPERS, BUTTONS, L3, MODES, R3, SELECT, START, TRIGGERS, Watched, fork, menu_click,
                               play, states)

FIXTURE = Path(__file__).resolve().parents[1] / 'web-app/tests/fixtures/demo-exits.json'
STICKS = ('joystick', 'right_joystick')
PADS = ('left_trackpad', 'right_trackpad', 'center_trackpad')
# A press ends a layer at once. Letting go can leave a window behind, which closes first.
AT_ONCE, SETTLE = 40, 500


def named(title):
    return title.split(': ')[-1]


def gestures(variant):
    """Each layer and the gesture that brings it up and stays there."""
    left = (TRIGGERS if variant == 'alternative' else BUMPERS)[0]
    known = dict(states(variant))
    tap = [(0, left, True), (60, left, False), (80, left, True)]
    thumb = [(0, 'right_joystick/touch', True), (60, 'right_joystick/touch', False), (60, 'right_joystick/touch', True)]
    half, pad = 'switch/right_trackpad_touch', 'right_trackpad/touch'
    circle = [(0, half, True), (0, pad, True), (60, pad, False), (0, half, False), (60, half, True),
              (0, 'right_trackpad/edge', True), (0, pad, True), (0, 'right_trackpad/dpad_north', True)]
    yield from {
        'Modifier 0': known['Base + mod0'], 'Modifier 1': known['Base + mod1'], 'Modifier 2': known['Base + mod2'],
        'Fn Layer': known['Base + fn'], 'Held Gyro Cursor': known['Base + mod0'], 'Held Gyro': thumb,
        **{mode: known[mode] for mode in MODES}, 'Scroll Down': tap, 'Scroll Up': known['Base + mod1 again'],
        'Circular Scroll': circle}.items()


def alternate_entries(variant):
    """These routes leave different controls held when the same layer is active."""
    known = dict(states(variant))
    yield 'Fn Layer', known['Base + fn start']
    yield 'Held Gyro Cursor', known['Base + mod1']
    yield 'Held Gyro', [(0, 'joystick/touch', True), (60, 'joystick/touch', False), (60, 'joystick/touch', True)]


class Search:
    def __init__(self, layout, variant, layer, gesture):
        self.layer = layer
        self.known = {f'{source}/{name}' for title in layout.presets for source, own in layout.active(title).items()
                      for name in own.get('inputs', {})}
        self.modifiers = TRIGGERS if variant == 'alternative' else BUMPERS
        self.possible = all(control in self.known or control.startswith('switch/') for _, control, _ in gesture if control)
        if self.possible:
            self.before = play(Watched(layout), [*gesture, (SETTLE, '', False)])
            assert self.on(self.before), (layer, self.before.stack)
            self.held = {'/'.join(control) for control in self.before.held}

    def on(self, sim):
        return any(named(title) == self.layer for title in sim.stack)

    def ends(self, events, settle):
        sim = play(fork(self.before), [*events, (settle, '', False)])
        came = [named(title) for title in sim.stack if title not in self.before.stack]
        return not self.on(sim) and not any(name in MODES or name.startswith('Transition Set') for name in came)

    def move(self, controls, down):
        """Several inputs at once: those the controller has, that aren't so already."""
        return [(0, control, down) for control in controls if control in self.known and (control in self.held) != down]

    def out(self, stick):
        return self.move((f'{stick}/touch', f'{stick}/edge', f'{stick}/dpad_east'), True)

    def ways(self):
        buttons = [c for c in BUTTONS if c in self.known]
        free = [c for c in buttons if c not in self.held]
        found = [f'let go {c}' for c in buttons if c in self.held and self.ends([(0, c, False)], SETTLE)]
        for source in (*STICKS, *PADS):
            touching = [c for c in sorted(self.held) if c.startswith(f'{source}/') and not c.endswith('/click')]
            halves = [c for c in self.held if c == f"switch/{source.split('_')[0]}_trackpad_touch"] if source in PADS else []
            if touching and self.ends([(0, c, False) for c in (*touching, *halves)], SETTLE):
                found.append(f'lift {source}')
        presses = [c for c in free if self.ends([(0, c, True)], AT_ONCE)]
        found += [f'press {c}' for c in presses]
        free = [c for c in free if c not in presses]
        alone = [self.out(stick) for stick in STICKS]
        if self.ends(sum(alone, []), AT_ONCE) and not any(self.ends(steps, AT_ONCE) for steps in alone):
            found.append('sticks')
        left, right = self.modifiers
        if {left, right} <= {*free} and self.ends([(0, left, True), (40, right, True), (50, right, False), (30, left, False)], SETTLE):
            found.append('modifiers')
        found += [f'click {menu} {stick}' for menu in (SELECT, START) for stick in (L3, R3)
                  if {menu, stick} <= {*free} and self.ends(menu_click(menu, stick), SETTLE)]
        found += [f'lean {stick} {c}' for stick, steps in zip(STICKS, alone) for c in free
                  if self.ends([*steps, (40, c, True)], AT_ONCE)]
        return sorted(found)


def generate():
    found = []
    for controller, variant, gyro, layout in layouts():
        searches = {layer: Search(layout, variant, layer, gesture) for layer, gesture in gestures(variant)}
        layers = {layer: search.ways() for layer, search in searches.items() if search.possible}
        other = {layer: Search(layout, variant, layer, gesture) for layer, gesture in alternate_entries(variant)}
        alternate = {layer: search.ways() for layer, search in other.items() if search.possible}
        found.append(dict(controller=controller, variant=variant, **({} if gyro == 'always' else dict(gyro=gyro)),
                          layers=layers, alternate=alternate))
    return found


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('output', type=Path, nargs='?', default=FIXTURE)
    parser.add_argument('--table', metavar='CONTROLLER', help="Print this controller's exits instead of writing the fixture")
    args = parser.parse_args()
    found = generate()
    if args.table:
        for entry in found:
            if entry['controller'] == args.table:
                print(f"\n=== {entry['controller']} {entry.get('gyro', 'always')} gyro {entry['variant']}")
                for layer, ways in entry['layers'].items():
                    print(f'  {layer:18} ' + ('; '.join(ways) or '—'))
        return
    args.output.write_text(json.dumps(found, separators=(',', ':')) + '\n')
    print(f'Wrote {args.output}')


if __name__ == '__main__':
    main()
