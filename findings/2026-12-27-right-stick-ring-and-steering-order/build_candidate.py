"""Ibex 1.8: both sticks out ends a layer in either order, Steering's second driver, and the opener of `Menu Keys`,
from the Ibex 1.7 snapshot.

The faults were found by playing the layout on a real Steam, and so were the changes checked (author, 2026-12-27; the
README of this folder has the numbers).

1. `ringed`: the right stick of `Cursor Gyro`, `Menu Keys` and the two Temp Cursor Gyro layers states an outer ring
   radius, the one that their left stick takes from Base. Without one it takes Base's 32767, which no stick reaches, so
   pushing both sticks out did not end the layer when the right one went last.
2. `adds_first`: in the W and S layers of `Steering`, the chord that brings in Modifier 2 stores its two adds last, so
   they run before its removes (A4). They ran after them, and a stick flicked just before could leave the wrong key down.
3. `opened_by_the_first`: the chord that opens `Menu Keys` moves, in the two layers that are on while both menu buttons
   are held, from the second button to the first. Its 200 ms outlived a tap of the second and landed on the next one
   (A87). `Menu Keys` goes on before the Fn layer goes off, or a key held on a stick is never let go. The layer
   takes the Fn layer's Release of the first button, so that letting go of it early still ends the opening.

Neptune 90.84 and DSE 1.9 are its conversions.
"""

import argparse
import copy
import json
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT))

from steam_layout import controllers, convert  # noqa: E402
from steam_layout.fixes import apply_all  # noqa: E402
from steam_layout.model import Layout  # noqa: E402

BEFORE, AFTER = '1.7', '1.8'
ENDED_BY_BOTH_STICKS = re.compile(r'Cursor Gyro|Menu Keys|[LR][12]: Temp Cursor Gyro')
# The layer that is on while both menu buttons are held, the second button and its chord number, the first, and its layers.
OPENERS = (('Menu Left!Right: Entry Point', 'button_escape', '14', 'button_menu', '15', 'Menu Left: Fn Layer'),
           ('Menu Right!Left: Entry Point', 'button_menu', '15', 'button_escape', '14', 'Menu Right: Fn Layer'))
DRIVER = re.compile(r'Steering \| [LR][12]: [WS] Key')


def ringed(data):
    """The four layers' right stick with the left one's outer ring radius; {layer: radius}."""
    layout = Layout(data)
    radius = layout.active(layout.base)['joystick']['settings']['edge_binding_radius']
    changed = {}
    for title in layout.presets:
        if ENDED_BY_BOTH_STICKS.fullmatch(title):
            left, right = (layout.active(title)[source]['settings'] for source in ('joystick', 'right_joystick'))
            assert 'edge_binding_radius' not in left and 'edge_binding_radius' not in right, title
            right['edge_binding_radius'] = changed[title] = radius
    assert len(changed) == 4, changed
    return changed


def adds_first(data):
    """The adds of the Modifier 2 chords stored last, so that they run first; {layer: the adds in stored order}."""
    layout = Layout(data)
    changed = {}
    for title in layout.presets:
        if not DRIVER.fullmatch(title):
            continue
        for group in layout.active(title).values():
            for value in group.get('inputs', {}).values():
                chords = value['activators'].get('chord', [])
                for chord in chords if isinstance(chords, list) else [chords]:
                    stored = chord['bindings']['binding']
                    if isinstance(stored, list) and any('add_layer' in b and ': Modifier 2' in b for b in stored):
                        adds = [b for b in stored if 'add_layer' in b]
                        assert title not in changed and stored[:2] == adds, (title, stored)
                        chord['bindings']['binding'] = stored[2:] + adds
                        changed[title] = adds
    assert len(changed) == 2, changed
    return changed


def opened_by_the_first(data):
    """The `Menu Keys` chords on the first menu button, `Menu Keys` on before the Fn layer goes; {layer: as it runs}."""
    layout = Layout(data)
    changed = {}
    for title, second, second_number, first, first_number, fn in OPENERS:
        inputs = layout.active(title)['switch']['inputs']
        chord = inputs[second]['activators'].pop('chord')
        assert isinstance(chord, dict) and chord['settings']['chord_button'] == first_number, title
        assert first not in inputs, title
        chord['settings']['chord_button'] = second_number
        ran = list(zip(layout.layer_ops(chord), reversed(chord['bindings']['binding'])))
        last = [('remove_layer', title), ('add_layer', 'Menu Keys'), ('remove_layer', fn)]
        order = [bind for op, bind in ran if op not in last] + [bind for want in last for op, bind in ran if op == want]
        assert len(order) == len(ran) == len(chord['bindings']['binding']), title
        chord['bindings']['binding'] = order[::-1]
        release = copy.deepcopy(layout.active(fn)['switch']['inputs'][first]['activators']['release'])
        inputs[first] = {'activators': {'chord': chord, 'release': release}, 'disabled_activators': {}}      # in this order (A52)
        changed[title] = [' '.join(op) for op, _ in ran if op not in last] + [' '.join(op) for op in last]
    return changed


def build(variant):
    source = controllers.IBEX.snapshot(variant, BEFORE)
    numeric = json.loads(source.read_text())
    assert numeric['controller_mappings']['title'].endswith(f' :: {BEFORE}')
    data = copy.deepcopy(convert.readable(numeric))
    cm = data['controller_mappings']
    cm['title'] = cm['title'].rsplit(' :: ', 1)[0] + f' :: {AFTER}'
    rings, adds, openers = ringed(data), adds_first(data), opened_by_the_first(data)
    by_hand = copy.deepcopy(data)
    fixes = apply_all(data)
    return convert.dumps(data), {'from': f'ibex {BEFORE}', 'version': AFTER, 'ringed': rings, 'adds first': adds,
                                 'opened by the first': openers,
                                 'fixes': fixes, 'pipeline changed the layout': data != by_hand}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--install', action='store_true')
    args = parser.parse_args()
    for variant in controllers.VARIANTS:
        text, report = build(variant)
        (HERE / f'{variant}-candidate.json').write_text(text)
        (HERE / f'{variant}-build-report.json').write_text(json.dumps(report, indent=2, default=str) + '\n')
        if args.install:
            controllers.IBEX.working_json(variant).write_text(text)
        print(variant, report['version'], report['ringed'], 'pipeline changed:', report['pipeline changed the layout'])


if __name__ == '__main__':
    main()
