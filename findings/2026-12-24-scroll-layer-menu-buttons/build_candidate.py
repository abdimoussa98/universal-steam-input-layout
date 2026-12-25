"""Ibex 1.5: Start and Select in the two scroll layers, from the Ibex 1.4 snapshot.

The author, 2026-12-24: with a bumper held for repeated scrolls, Start and Select should be Tab and Escape, not middle
mouse and backtick. Each keeps the key it taps in Base: Select (`button_menu`) Escape, Start (`button_escape`) Tab.
Only the key of the four chords changes; Neptune 90.81 and DSE 1.6 are its conversions.
"""

import argparse
import copy
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT))

from steam_layout import controllers, convert  # noqa: E402
from steam_layout.fixes import apply_all  # noqa: E402
from steam_layout.model import Layout  # noqa: E402

BEFORE, AFTER = '1.4', '1.5'
SCROLLS = {'default': ('L1: Scroll Down', 'R1: Scroll Up'), 'alternative': ('L2: Scroll Down', 'R2: Scroll Up')}
KEYS = {'button_menu': ('key_press BACK_TICK, , ', 'key_press ESCAPE, , '),
        'button_escape': ('mouse_button MIDDLE, , ', 'key_press TAB, , ')}


def menu_keys(data, variant):
    """Escape and Tab on the menu buttons' chords of both scroll layers; {layer: {input: (before, after)}}."""
    layout, changed = Layout(data), {}
    for title in SCROLLS[variant]:
        inputs = layout.active(title)['switch']['inputs']
        for button, (before, after) in KEYS.items():
            chord = inputs[button]['activators']['chord']
            assert chord['bindings']['binding'] == before, (title, button, chord)
            chord['bindings']['binding'] = after
            changed.setdefault(title, {})[button] = (before, after)
    return changed


def build(variant):
    source = controllers.IBEX.snapshot(variant, BEFORE)
    numeric = json.loads(source.read_text())
    assert numeric['controller_mappings']['title'].endswith(f' :: {BEFORE}')
    data = copy.deepcopy(convert.readable(numeric))
    cm = data['controller_mappings']
    cm['title'] = cm['title'].rsplit(' :: ', 1)[0] + f' :: {AFTER}'
    changed = menu_keys(data, variant)
    by_hand = copy.deepcopy(data)
    fixes = apply_all(data)
    return convert.dumps(data), {'from': f'ibex {BEFORE}', 'version': AFTER, 'menu buttons': changed,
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
        print(variant, report['version'], report['menu buttons'], 'pipeline changed:', report['pipeline changed the layout'])


if __name__ == '__main__':
    main()
