"""Ibex 1.4: Base's gyro, from the Ibex 1.3 snapshot.

The author, 2026-12-22: the gyro's precision speed is 3 deg/s and its speed deadzone 0. The file counts hundredths of
a degree per second, so `gyro_precision_speed` 300 and `gyro_speed_deadzone` 0, where 1.3 had 54 and 18. Nothing
else changes; Neptune 90.80 and DSE 1.4 are its conversions.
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

BEFORE, AFTER = '1.3', '1.4'
BASE_GYRO_BEFORE = {'gyro_speed_deadzone': '18', 'gyro_precision_speed': '54'}
BASE_GYRO = {'gyro_speed_deadzone': '0', 'gyro_precision_speed': '300'}


def base_gyro(data):
    """Base's speed deadzone and precision speed; {setting: (before, after)}."""
    layout = Layout(data)
    group = layout.active(layout.base)['gyro']
    assert group['mode'] == 'gyro_to_mouse'
    settings = group['settings']
    assert {key: settings.get(key) for key in BASE_GYRO} == BASE_GYRO_BEFORE, settings
    changed = {key: (settings.get(key), value) for key, value in BASE_GYRO.items()}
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
