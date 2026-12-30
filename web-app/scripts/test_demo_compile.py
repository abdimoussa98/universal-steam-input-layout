"""Unknown behavior and release identity are build errors, not missing labels."""
import itertools
import json
from pathlib import Path
import sys
import unittest

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT))
from steam_layout import controllers
from steam_layout.demo_compile import compile_layout
from tools.compile_demo import OUTPUT, compile_release
from demo_inheritance import generate, OUTPUT as INHERITANCE_OUTPUT


class DemoCompilerTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data = json.loads((ROOT / 'versions/ibex/1.2/ibex_single-set-default_hold-gyro_1.2.json').read_bytes())

    def compile(self, data):
        return compile_layout(json.dumps(data).encode(), controller='ibex', variant='default', version='1.2', tag='ibex-v1.2')

    def test_reproducible_catalog_and_source_digests(self):
        # The committed copy may be of an earlier release, without a controller that is new: every build compiles the latest ones afresh. It has to be
        # what the compiler makes of the releases it names.
        layouts = json.loads(OUTPUT.read_text())
        self.assertEqual([compile_release(l['controller'], l['variant'], l['version'], gyro=l.get('gyro', 'always')) for l in layouts], layouts)
        found = [(l['controller'], l.get('gyro', 'always'), l['variant']) for l in layouts]
        versions = {l['controller']: l['version'] for l in layouts}
        self.assertEqual(found, [(c.name, *pair) for c in controllers.CONTROLLERS if c.name in versions for pair in c.layouts(versions[c.name])])
        self.assertTrue(all(len(l['sha256']) == 64 for l in layouts))

    def test_all_layer_inheritance_expectations_match_the_released_sources(self):
        self.assertEqual(generate(), INHERITANCE_OUTPUT.read_text())

    def test_hold_gyro_says_so_and_keeps_its_mode_shift(self):
        # The working layouts, which no release may have yet. An entry without a gyro is always gyro.
        for controller in controllers.CONTROLLERS:
            for gyro, variant in itertools.product(controllers.GYROS, controllers.VARIANTS):
                raw = controller.working_json(variant, gyro).read_bytes()
                found = compile_layout(raw, controller=controller.name, variant=variant, version='1.0', tag='test', gyro=gyro)
                self.assertEqual(found.get('gyro', 'always'), gyro)
                shifts = [c for g in found['groups'] for name, entries in g['inputs'].items() for e in entries
                          for c in e['commands'] if c['op'] == 'mode_shift' and c['source'] == 'gyro']
                self.assertEqual(len(shifts), 2 if gyro == 'hold' and controller.name in ('ibex', 'neptune') else 0, (controller.name, gyro, variant))
                self.assertTrue(all(found['groups'][c['target']]['mode'] == 'disabled' for c in shifts))

    def test_unknown_command_and_settings_fail_closed(self):
        data = json.loads(json.dumps(self.data))
        group = next(g for g in data['controller_mappings']['group'] if g.get('inputs'))
        entry = next(iter(next(iter(group['inputs'].values()))['activators'].values()))
        entry = entry[0] if isinstance(entry, list) else entry
        entry['bindings']['binding'] = 'do_something_new SOME_KEY'
        with self.assertRaisesRegex(ValueError, 'Unknown demo command'):
            self.compile(data)
        data = json.loads(json.dumps(self.data))
        data['controller_mappings']['group'][0].setdefault('settings', {})['unreviewed_response'] = '1'
        with self.assertRaisesRegex(ValueError, 'Unreviewed group_setting'):
            self.compile(data)

    def test_disabled_sources_explicit_blocks_and_dormant_modes_are_preserved(self):
        result = self.compile(self.data)
        self.assertEqual(len(result['groups']), len(self.data['controller_mappings']['group']))
        self.assertTrue(any(g['mode'] == 'disabled' for g in result['groups']))
        self.assertTrue(any(c['op'] == 'empty' for g in result['groups'] for entries in g['inputs'].values() for e in entries for c in e['commands']))
        self.assertTrue(any(item['status'] == 'approximation' for item in result['coverage']))


if __name__ == '__main__':
    unittest.main()
