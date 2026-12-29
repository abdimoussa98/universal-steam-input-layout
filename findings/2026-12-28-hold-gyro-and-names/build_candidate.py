"""Ibex 1.9: always gyro and hold gyro, under their new names, from the Ibex 1.8 snapshot.

Always gyro is 1.8 with a new title and description (R189). Hold gyro is that same layout with the change that
`steam_layout/hold_gyro.py` makes to `Gyro` (R190). The README of this folder has what a real Steam did with it.

Neptune 90.85 and DSE 1.10 are its conversions.
"""

import argparse
import copy
import json
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT))

from steam_layout import controllers, convert, hold_gyro  # noqa: E402
from steam_layout.fixes import apply_all  # noqa: E402

BEFORE, AFTER = '1.8', '1.9'


def build(variant, gyro='always'):
    numeric = json.loads(controllers.IBEX.snapshot(variant, BEFORE).read_text(encoding='utf-8'))
    assert numeric['controller_mappings']['title'].endswith(f' :: {BEFORE}')
    data = convert.readable(numeric)
    convert.header(data, controllers.IBEX, variant, AFTER, gyro)
    group = hold_gyro.apply(data) if gyro == 'hold' else None
    by_hand = copy.deepcopy(data)
    fixes = apply_all(data)
    return convert.dumps(data), {'from': f'ibex {BEFORE}', 'version': AFTER, 'gyro': gyro, 'gyro off group': group,
                                 'fixes': fixes, 'pipeline changed the layout': data != by_hand}


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--install', action='store_true', help='write the working layouts too')
    args = parser.parse_args()
    for gyro, variant in controllers.IBEX.layouts(AFTER):
        text, report = build(variant, gyro)
        (HERE / f'{gyro}-{variant}-candidate.json').write_text(text, encoding='utf-8')
        (HERE / f'{gyro}-{variant}-build-report.json').write_text(json.dumps(report, indent=2, default=str) + '\n')
        if args.install:
            controllers.IBEX.working_json(variant, gyro).write_text(text, encoding='utf-8')
        print(gyro, variant, report['version'], 'pipeline changed:', report['pipeline changed the layout'])


if __name__ == '__main__':
    main()
