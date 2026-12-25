"""Ibex 1.5 (Neptune 90.81, DSE 1.6): the menu buttons of the two scroll layers, on every controller's working layouts.

The record is findings/2026-12-24-scroll-layer-menu-buttons/README.md. Select types Escape and Start types Tab, as their
taps do in Base, where 1.4 had backtick and the middle mouse button. Both chords keep their settings, and backtick and
the middle mouse button are still on the right stick's click in the modifier layers.

Fixture responsibility: contracts/ibex. See docs/testing.md and tests/test-map.csv.
"""
import json
import unittest

from steam_layout import controllers
from steam_layout.model import Layout, entries

BUTTON = {'default': {'L1: Scroll Down': '1', 'R1: Scroll Up': '2'},
          'alternative': {'L2: Scroll Down': '7', 'R2: Scroll Up': '8'}}
KEYS = {'button_menu': 'key_press ESCAPE, , ', 'button_escape': 'key_press TAB, , '}


def outputs(slot):
    """Every command of an input, across its activators."""
    for _, entry in entries(slot.get('activators') or {}):
        binding = entry['bindings']['binding']
        yield from binding if isinstance(binding, list) else [binding]


class ScrollLayerMenuButtons(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.layouts = {(controller.name, variant): Layout(json.loads(controller.working_json(variant).read_text()))
                       for controller in controllers.CONTROLLERS for variant in controllers.VARIANTS}

    def test_select_is_escape_and_start_is_tab_with_the_bumper_held(self):
        for (controller, variant), layout in self.layouts.items():
            for title, held in BUTTON[variant].items():
                for button, key in KEYS.items():
                    with self.subTest(controller=controller, variant=variant, layer=title, button=button):
                        chord = layout.active(title)['switch']['inputs'][button]['activators']['chord']
                        self.assertEqual(chord['bindings']['binding'], key)
                        self.assertEqual((chord['settings']['chord_button'], chord['settings']['interruptable']), (held, '0'))

    def test_backtick_and_middle_mouse_are_still_on_the_right_stick(self):
        for (controller, variant), layout in self.layouts.items():
            one, other = [title.split(':')[0] for title in BUTTON[variant]]
            for title, key in ((f'{one}: Modifier 0', 'mouse_button MIDDLE, , '), (f'{one}!{other}: Modifier 2', 'key_press BACK_TICK, , '),
                               (f'{other}!{one}: Modifier 2', 'key_press BACK_TICK, , ')):
                with self.subTest(controller=controller, variant=variant, layer=title):
                    self.assertIn(key, list(outputs(layout.active(title)['right_joystick']['inputs']['click'])))


if __name__ == '__main__':
    unittest.main()
