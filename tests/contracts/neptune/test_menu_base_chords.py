"""Reference comparison and generated-layout contract for 90.37.

Fixture responsibility: contracts/neptune. See docs/testing.md and tests/test-map.csv.
"""
from steam_layout import controllers
from tests.support.fixtures.menu_base_chords import *

# What the author set in Base's gyro since July: Ibex 1.4's deadzone and precision speed, and 1.6's RWS and dots
BASE_GYRO = {'gyro_speed_deadzone': '0', 'gyro_precision_speed': '300',
             'gyro_natural_sensitivity': '466', 'flickstick_rotation_sensitivity': '2479'}


class MenuBaseChords(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.reference = Layout(json.loads(build.REFERENCE.read_text()))


    def test_gyro_and_all_four_modifiers_match_july_active_settings(self):
        names = ['Base', 'Gyro', 'L1: Modifier 0', 'R1: Modifier 1',
                 'L1!R1: Modifier 2', 'R1!L1: Modifier 2']
        for variant in ('default', 'alternative'):
            layout = Layout(json.loads(controllers.NEPTUNE.working_json(variant).read_text()))
            for name in names:
                old = name if name in ('Base', 'Gyro') else '*' + name
                new = name if name in ('Base', 'Gyro') else 'Gyro | ' + name
                if variant == 'alternative':
                    new = map_title(new, {'L1': 'L2', 'R1': 'R2'})
                with self.subTest(variant=variant, layer=new):
                    actual, reference = layout.active(new)['gyro'], self.reference.active(old)['gyro']
                    self.assertEqual(actual['mode'], reference['mode'])
                    # The gyro style is each controller's own since 90.75 (R179); test_controllers checks it.
                    wanted = {**reference['settings'], **(BASE_GYRO if name == 'Base' else {})}
                    self.assertEqual(without_gyro_style(actual['settings']), without_gyro_style(wanted))
                    self.assertEqual(actual.get('inputs', {}), reference.get('inputs', {}))


if __name__ == "__main__":
    unittest.main()
