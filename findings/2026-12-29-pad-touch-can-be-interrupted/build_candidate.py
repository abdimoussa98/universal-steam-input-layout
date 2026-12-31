"""Ibex 1.10: Base's right pad touch can be interrupted, in both gyros, and hold gyro differs from always in `Gyro` alone.

With Interruptable off on that touch, Steam lost hold gyro's mode shift after a second touch of the pad (A100). 1.9 moved a
layer command in hold gyro to work around it, which left out quick touches; that command is back where always gyro has it.

Neptune 90.86 is its conversion. The Edge has no right pad: DSE 1.10 stays. What a real Steam did is in README.md.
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
from steam_layout.model import Layout  # noqa: E402

BEFORE, AFTER = '1.9', '1.10'


def build(variant, gyro='always'):
    numeric = json.loads(controllers.IBEX.snapshot(variant, BEFORE).read_text(encoding='utf-8'))
    assert numeric['controller_mappings']['title'].endswith(f' :: {BEFORE}')
    # Resolve the 1.9 layer names before converting IDs to titles. The cleanup
    # rules use the current titles to find the layers to remove on release.
    numeric['controller_mappings'] = Layout.from_release(numeric).cm
    data = convert.readable(numeric)
    convert.header(data, controllers.IBEX, variant, AFTER, gyro)
    touch = Layout(data).active('Base')['right_trackpad']['inputs']['touch']['activators']
    assert list(touch) == ['Full_Press'] and touch['Full_Press']['settings'].pop('interruptable') == '0'
    if gyro == 'hold':
        hold_gyro.apply(data)
    by_hand = copy.deepcopy(data)
    fixes = apply_all(data)
    return convert.dumps(data), {'from': f'ibex {BEFORE} always gyro', 'version': AFTER, 'gyro': gyro, 'fixes': fixes,
                                 'pipeline changed the layout': data != by_hand}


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
