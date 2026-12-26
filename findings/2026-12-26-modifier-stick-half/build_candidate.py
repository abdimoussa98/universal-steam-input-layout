"""Ibex 1.7: the right stick at half of Base's speed in Modifier 0 and Modifier 1, from the Ibex 1.6 snapshot.

The author, 2026-12-26: "mod 0 and 1, the non-gyro layers should have ... the stick sense halved ... But when you're in
gyro, it should not be halved." So the two bumper layers (triggers in the alternative) state `sensitivity` 75, half of
Base's 150, as they did until Ibex 1.2. Their `Gyro |` counterparts, which had 75 as well then, go on stating none, so
the stick keeps its full speed there. Neptune 90.83 and DSE 1.8 are its conversions.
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

BEFORE, AFTER = '1.6', '1.7'
MODIFIER = re.compile(r'[LR][12]: Modifier [01]')


def halved(data):
    """Modifier 0 and 1 at half of Base's right stick; {layer: sensitivity}."""
    layout = Layout(data)
    base = int(layout.active(layout.base)['right_joystick']['settings']['sensitivity'])
    half = str(base // 2)
    assert int(half) * 2 == base
    changed = {}
    for title in layout.presets:
        if MODIFIER.fullmatch(title):
            group = layout.active(title)['right_joystick']
            assert group['mode'] == 'joystick_mouse' and 'sensitivity' not in group['settings'], title
            group['settings']['sensitivity'] = changed[title] = half
    assert len(changed) == 2, changed
    return changed


def build(variant):
    source = controllers.IBEX.snapshot(variant, BEFORE)
    numeric = json.loads(source.read_text())
    assert numeric['controller_mappings']['title'].endswith(f' :: {BEFORE}')
    data = copy.deepcopy(convert.readable(numeric))
    cm = data['controller_mappings']
    cm['title'] = cm['title'].rsplit(' :: ', 1)[0] + f' :: {AFTER}'
    changed = halved(data)
    by_hand = copy.deepcopy(data)
    fixes = apply_all(data)
    return convert.dumps(data), {'from': f'ibex {BEFORE}', 'version': AFTER, 'halved': changed,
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
        print(variant, report['version'], report['halved'], 'pipeline changed:', report['pipeline changed the layout'])


if __name__ == '__main__':
    main()
