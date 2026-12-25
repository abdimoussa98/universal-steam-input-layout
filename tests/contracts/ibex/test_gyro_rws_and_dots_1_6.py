"""Ibex 1.6 (Neptune 90.82, DSE 1.7): the gyro's RWS and dots, on every controller's working layouts.

The record is findings/2026-12-24-gyro-rws-and-dots/README.md. RWS (`gyro_natural_sensitivity`, in hundredths) is how many
degrees the game turns for one of the hand; dots (`flickstick_rotation_sensitivity`) are the mouse counts of a full turn.
Only Base states them, so one change there reaches every aiming and cursor layer. The web page's sensitivity section
writes the same settings, and rests on the places and proportions checked here.

Fixture responsibility: contracts/ibex. See docs/testing.md and tests/test-map.csv.
"""
import json
import unittest

from steam_layout import controllers
from steam_layout.model import Layout

OVERWATCH_DEGREES_A_COUNT = 0.0066  # at an in-game sensitivity of 1
RESPONSE = ('gyro_natural_sensitivity', 'flickstick_rotation_sensitivity', 'gyro_vertical_horizontal_ratio')
CURSOR = {'default': ('Cursor Gyro', 'L1: Temp Cursor Gyro', 'R1: Temp Cursor Gyro'),
          'alternative': ('Cursor Gyro', 'L2: Temp Cursor Gyro', 'R2: Temp Cursor Gyro')}


class GyroRwsAndDots(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.layouts = [(controller.name, variant, Layout(json.loads(controller.working_json(variant).read_text())))
                       for controller in controllers.CONTROLLERS for variant in controllers.VARIANTS]

    def test_base_states_the_authors_numbers_and_keeps_the_feel_of_1_5(self):
        for controller, variant, layout in self.layouts:
            with self.subTest(controller=controller, variant=variant):
                settings = layout.active('Base')['gyro']['settings']
                rws, dots, mixer = (int(settings[name]) for name in RESPONSE)
                self.assertEqual((rws, dots), (466, 2479))
                self.assertEqual(dots, round(360 / (OVERWATCH_DEGREES_A_COUNT * 22)))
                self.assertAlmostEqual(rws * dots / (300 * 3853), 1, delta=.001)
                # Steam's mixer runs from 0 to 800 and 400 is equal: below it the vertical is mixer / 400 (A83).
                self.assertEqual(mixer / 400, .5)

    def test_no_other_layer_states_them(self):
        for controller, variant, layout in self.layouts:
            for title in layout.presets:
                group = layout.active(title).get('gyro') or {}
                with self.subTest(controller=controller, variant=variant, layer=title):
                    self.assertEqual(set(RESPONSE) & set(group.get('settings') or {}),
                                     set(RESPONSE) if title == 'Base' else set())

    def test_the_cursor_keeps_its_own_zone_and_steps(self):
        for controller, variant, layout in self.layouts:
            for title in CURSOR[variant]:
                with self.subTest(controller=controller, variant=variant, layer=title):
                    settings = layout.active(title)['gyro']['settings']
                    self.assertEqual((settings['gyro_precision_speed'], settings['mouse_move_threshold']), ('750', '5'))

    def test_the_ramps_turn_faster_and_tilt_as_the_base_does(self):
        for controller, variant, layout in self.layouts:
            with self.subTest(controller=controller, variant=variant):
                base, *ramps = (layout.active(title)['right_joystick']['settings']
                                for title in ('Base', 'Turning Ramp Up 0', 'Turning Ramp Up 1'))
                self.assertEqual((base['sensitivity'], base.get('sensitivity_vert_scale')), ('150', None))
                self.assertEqual([(ramp['sensitivity'], ramp['sensitivity_vert_scale']) for ramp in ramps],
                                 [('200', '75'), ('250', '60')])
                for ramp in ramps:
                    self.assertEqual(int(ramp['sensitivity']) * int(ramp['sensitivity_vert_scale']) / 100, 150)


if __name__ == '__main__':
    unittest.main()
