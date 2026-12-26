"""A layout with a visitor's sensitivity in it, as another reader of the format sees it."""
import json
from pathlib import Path
import subprocess
import sys
import unittest

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO))
from steam_layout import controllers
from tests.support import vdf

WRITE = """import {readFileSync} from 'node:fs';
import {written} from './overlay/web/sensitivity-file.js';
process.stdout.write(written(readFileSync(process.argv[1], 'utf8'), JSON.parse(process.argv[2])));"""
VALUES = dict(rws=350, dots=5455, zone=130, stick=[248, 331, 413], named=[['rws', '3.50'], ['dots', '5455']], inner=6553, outer=30000)


def differences(old, new, path=()):
    """Where two layouts differ, and what the second one has there."""
    if type(old) is not type(new):
        yield path, new
    elif isinstance(old, dict):
        assert list(old) == list(new), path
        for key in old:
            yield from differences(old[key], new[key], (*path, key))
    elif isinstance(old, list):
        assert len(old) == len(new), path
        for index, pair in enumerate(zip(old, new)):
            yield from differences(*pair, (*path, index))
    elif old != new:
        yield path, new


class SensitivityFiles(unittest.TestCase):
    def test_each_layout_reads_back_with_only_the_chosen_values(self):
        for controller in controllers.CONTROLLERS:
            for variant in controllers.VARIANTS:
                with self.subTest(controller=controller.name, variant=variant):
                    source = REPO / controller.name / f'{controller.stem(variant)}_latest.vdf'
                    ran = subprocess.run(['node', '--input-type=module', '-e', WRITE, str(source), json.dumps(VALUES)],
                                         cwd=REPO, check=True, capture_output=True, text=True, encoding='utf-8')
                    before, after = vdf.read(source.read_text(encoding='utf-8')), vdf.read(ran.stdout)
                    changed = {path[-1]: [] for path, _ in differences(before, after)}
                    for path, value in differences(before, after):
                        changed[path[-1]].append(value)
                    changed['sensitivity'].sort(key=int)   # the file has the held modifiers between Base and the ramps
                    title = before['controller_mappings']['title']
                    self.assertEqual(changed, {'title': [f'{title} :: rws 3.50 :: dots 5455'], 'gyro_natural_sensitivity': ['350'],
                                               'flickstick_rotation_sensitivity': ['5455'], 'gyro_precision_speed': ['130'], 'deadzone_inner_radius': ['6553'], 'deadzone_outer_radius': ['30000'],
                                               'sensitivity': ['124', '124', '248', '331', '413']})


if __name__ == '__main__':
    unittest.main()
