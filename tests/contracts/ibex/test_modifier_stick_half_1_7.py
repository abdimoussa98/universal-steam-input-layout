"""Ibex 1.7 (Neptune 90.83, DSE 1.8): the right stick with a modifier held, on every controller's working layouts.

The record is findings/2026-12-26-modifier-stick-half/README.md. Modifier 0 and 1 have half of Base's right stick, and in
`Gyro` it stays whole. The speed in a press is that of the top layer on the stack that states one, so the presses are
walked on the simulator and the settings read off its stack. The web page scales the same settings with Base's.

Fixture responsibility: contracts/ibex. See docs/testing.md and tests/test-map.csv.
"""
import json
import re
import unittest

from steam_layout import controllers
from steam_layout.model import Layout
from tests.scenario import Pad

BUTTONS = ('L1', 'R1')          # the simulator presses L2 and R2 for these in the alternative


def stick(pad):
    """The right stick's sensitivity where the pad is now."""
    stated = (((pad.layout.active(title).get('right_joystick') or {}).get('settings') or {}).get('sensitivity')
              for title in reversed(pad.stack))
    return next(int(value) for value in stated if value)


class ModifierStickHalf(unittest.TestCase):
    def pads(self, start=None):
        for controller in controllers.CONTROLLERS:
            for variant in controllers.VARIANTS:
                data = json.loads(controller.working_json(variant).read_text())
                for button in BUTTONS:
                    yield Pad(variant, start=start, data=data), button, f'{controller.name} {variant} {button}'

    def test_only_modifier_0_and_1_state_half_of_base(self):
        for controller in controllers.CONTROLLERS:
            for variant in controllers.VARIANTS:
                layout = Layout(json.loads(controller.working_json(variant).read_text()))
                stated = {title: group['settings']['sensitivity'] for title in layout.presets
                          if (group := layout.active(title).get('right_joystick')) and 'sensitivity' in (group.get('settings') or {})}
                base = int(stated.pop('Base'))
                half = {title: value for title, value in stated.items() if not title.startswith('Turning Ramp Up')}
                with self.subTest(controller=controller.name, variant=variant):
                    self.assertEqual(len(half), 2)
                    for title, value in half.items():
                        self.assertTrue(re.fullmatch(r'[LR][12]: Modifier [01]', title), title)
                        self.assertEqual(int(value) * 2, base)

    def test_a_held_modifier_halves_it_and_letting_go_brings_it_back(self):
        for pad, button, where in self.pads():
            whole = stick(pad)
            pad.hold(button).wait(100)
            self.assertEqual(stick(pad) * 2, whole, where)
            pad.wait(400)
            self.assertEqual(stick(pad) * 2, whole, f'{where}: also once the hold has its cursor gyro on')
            pad.let_go(button).wait(500)
            self.assertEqual(stick(pad), whole, where)

    def test_in_gyro_it_stays_whole(self):
        for pad, button, where in self.pads(start=('Base', 'Gyro')):
            whole = stick(pad)
            pad.hold(button)
            for ms in (100, 400):
                pad.wait(ms)
                self.assertEqual(stick(pad), whole, where)

    def test_a_modifier_ends_a_turning_ramp(self):
        for pad, button, where in self.pads():
            whole = stick(pad)
            pad.push('RS').wait(500)
            self.assertGreater(stick(pad), whole, where)
            pad.hold(button)
            if pad.variant == 'alternative':        # a ramp leaves a trigger's soft pull empty and ends on the full one
                pad.hold({'L1': 'LT full', 'R1': 'RT full'}[button])
            pad.wait(100)
            self.assertEqual(stick(pad) * 2, whole, where)


if __name__ == '__main__':
    unittest.main()
