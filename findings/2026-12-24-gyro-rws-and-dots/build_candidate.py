"""Ibex 1.6: Base's gyro stated as RWS 4.66 and 2479 dots, from the Ibex 1.5 snapshot.

The author, 2026-12-24: the gyro's RWS is 4.66, for Overwatch at 22, and the layout should show the right dots and RWS.
1.5 stored the same feel as 3.00 x 3853. The file counts hundredths of the RWS, so `gyro_natural_sensitivity` 466 and
`flickstick_rotation_sensitivity` 2479. The output, their product, moves by 0.06%. Nothing else changes: the ratio of 200
already makes the vertical half the horizontal. Neptune 90.82 and DSE 1.7 are its conversions.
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

BEFORE, AFTER = '1.5', '1.6'
BASE_GYRO_BEFORE = {'gyro_natural_sensitivity': '300', 'flickstick_rotation_sensitivity': '3853'}
BASE_GYRO = {'gyro_natural_sensitivity': '466', 'flickstick_rotation_sensitivity': '2479'}


def base_gyro(data):
    """Base's RWS and dots per 360 degrees; {setting: (before, after)}."""
    layout = Layout(data)
    group = layout.active(layout.base)['gyro']
    assert group['mode'] == 'gyro_to_mouse'
    settings = group['settings']
    assert {key: settings.get(key) for key in BASE_GYRO} == BASE_GYRO_BEFORE, settings
    changed = {key: (settings[key], value) for key, value in BASE_GYRO.items()}
    settings.update(BASE_GYRO)
    return changed


def build(variant):
    source = controllers.IBEX.snapshot(variant, BEFORE)
    numeric = json.loads(source.read_text())
    assert numeric['controller_mappings']['title'].endswith(f' :: {BEFORE}')
    data = copy.deepcopy(convert.readable(numeric))
    cm = data['controller_mappings']
    cm['title'] = cm['title'].rsplit(' :: ', 1)[0] + f' :: {AFTER}'
    changed = base_gyro(data)
    by_hand = copy.deepcopy(data)
    fixes = apply_all(data)
    return convert.dumps(data), {'from': f'ibex {BEFORE}', 'version': AFTER, 'base gyro': changed,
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
        print(variant, report['version'], report['base gyro'], 'pipeline changed:', report['pipeline changed the layout'])


if __name__ == '__main__':
    main()
