"""Ibex 1.3 (Neptune 90.79, DSE 1.3): the layout fixes of 2026-12-21, on every controller's working layouts.

The record is findings/2026-12-21-layout-fixes/README.md; the plan is plans/2026-12-21-layout-fixes.md.

- The left pad's swipe overrides have Momentum off, `scroll_friction` 0 (R172, A79); Base's swipe keeps it.
- The bumper and trigger modifier layers state no right stick sensitivity, but for Modifier 0 and 1 outside `Gyro`, which
  Ibex 1.7 halved again (test_modifier_stick_half_1_7).
- Their hold waits 300 ms, and the reset beside it repeats at 350 ms (R121); the Steering stick modifiers keep
  200 ms and 250.
- Only the Fn layers and the layers after them turn the gyro off (R142).
- Base's gyro: deadzone 0.18 deg/s and precision speed 0.54 deg/s, stored in hundredths (18 and 54).

Fixture responsibility: contracts/ibex. See docs/testing.md and tests/test-map.csv.
"""
import json
import re
import unittest

from steam_layout import controllers
from steam_layout.model import Layout, entries

MOD_LAYER = re.compile(r'^(Gyro \| )?(L1|R1|L2|R2)(!(L1|R1|L2|R2))?: Modifier [012]$')
STEERING_MOD = re.compile(r'^Steering \| LS (Up|Down): Modifier [01]$')
SWIPE_PAD = {'ibex': 'left_trackpad', 'neptune': 'left_trackpad', 'dse': 'center_trackpad'}
SWIPE_OVERRIDES = {'ibex': 22, 'neptune': 22, 'dse': 19}   # the Edge's other three were in its deleted pad layers
SWIPE_KEYS = {'ESCAPE', 'RETURN', 'TAB', 'BACKSPACE'}
GYRO_ON_UNDER = ('Menu Left: Entry Point', 'Menu Right: Entry Point', 'Menu Left: Double Tap', 'Menu Right: Double Tap',
                 'Menu Left: Escape', 'Menu Right: Tab', 'Menu Left: Double Tap Cover', 'Menu Right: Double Tap Cover',
                 'Stateful | Menu Left: Entry Point', 'Stateful | Menu Right: Entry Point')
GYRO_OFF_IN = ('Menu Left: Fn Layer', 'Menu Right: Fn Layer', 'Stateful | Menu Left: Fn Layer',
               'Stateful | Menu Right: Fn Layer')


def types_a_swipe_key(layout, group):
    """True if the group's D-pad directions type the swipe keys directly: a swipe override (R172)."""
    found = set()
    for name, slot in (group.get('inputs') or {}).items():
        for _, entry in entries(slot.get('activators') or {}):
            binding = entry['bindings']['binding']
            for action in binding if isinstance(binding, list) else [binding]:
                found |= {key for key in SWIPE_KEYS if action.startswith(f'key_press {key},')}
    return bool(found)


def holds(layout, title):
    """[(input, delay, reset rate)]: each delayed add in `title` with its reset, a repeating remove of that target."""
    found = []
    for source, group in layout.active(title).items():
        for name, slot in (group.get('inputs') or {}).items():
            each = [(entry.get('settings') or {}, layout.layer_ops(entry))
                    for _, entry in entries(slot.get('activators') or {})]
            for settings, ops in each:
                if not settings.get('delay_start'):
                    continue
                for target in [layer for op, layer in ops if op == 'add_layer']:
                    for reset, removed in each:
                        if reset.get('hold_repeats') == '1' and removed == [('remove_layer', target)]:
                            found.append((f'{source}/{name}', int(settings['delay_start']), int(reset['repeat_rate'])))
    return found


class LayoutFixes(unittest.TestCase):
    def each(self):
        for controller in (controllers.IBEX, controllers.NEPTUNE, controllers.DSE):
            for variant in controllers.VARIANTS:
                with self.subTest(controller=controller.name, variant=variant):
                    data = json.loads(controller.working_json(variant).read_text(encoding='utf-8'))
                    yield controller.name, Layout(data)

    def test_the_swipe_overrides_have_momentum_off_and_bases_swipe_keeps_it(self):        # R172, A79
        for name, layout in self.each():
            pad = SWIPE_PAD[name]
            overrides = [title for title in layout.presets if title != 'Base'
                         and (layout.active(title).get(pad) or {}).get('mode') == '2dscroll'
                         and types_a_swipe_key(layout, layout.active(title)[pad])]
            self.assertEqual(len(overrides), SWIPE_OVERRIDES[name])
            for title in overrides:
                self.assertEqual(layout.active(title)[pad]['settings'].get('scroll_friction'), '0', title)
            self.assertNotIn('scroll_friction', layout.active('Base')[pad].get('settings') or {})

    def test_only_modifier_0_and_1_outside_gyro_state_a_right_stick_sensitivity(self):
        for name, layout in self.each():
            mods = [title for title in layout.presets if MOD_LAYER.match(title)]
            self.assertEqual(len(mods), 8)
            for title in mods:
                stick = layout.active(title).get('right_joystick')
                self.assertIsNotNone(stick, title)
                self.assertEqual('sensitivity' in (stick.get('settings') or {}),
                                 bool(re.fullmatch(r'[LR][12]: Modifier [01]', title)), title)

    def test_the_modifier_holds_wait_300_ms_and_the_steering_ones_200(self):              # R121
        for name, layout in self.each():
            pairs = [(title, *hold) for title in layout.presets if MOD_LAYER.match(title) for hold in holds(layout, title)]
            self.assertEqual(len(pairs), 8)
            for title, where, delay, rate in pairs:
                self.assertEqual((delay, rate), (300, 350), (title, where))
            # The Steering stick modifiers' timer is a Soft Press on the left stick's edge, its reset on the
            # stick's direction (R120): left as it was, 200 and 250.
            steering = [(title, int(entry['settings']['delay_start'])) for title in layout.presets
                        if STEERING_MOD.match(title)
                        for _, entry in entries(layout.active(title)['joystick']['inputs']['edge']['activators'])
                        if (entry.get('settings') or {}).get('delay_start')]
            self.assertEqual(len(steering), 2)
            self.assertEqual({delay for _, delay in steering}, {200}, steering)
            resets = [int(entry['settings']['repeat_rate']) for title in layout.presets if STEERING_MOD.match(title)
                      for slot in layout.active(title)['joystick']['inputs'].values()
                      for _, entry in entries(slot.get('activators') or {})
                      if (entry.get('settings') or {}).get('hold_repeats') == '1'
                      and layout.layer_ops(entry) == [('remove_layer', 'Steering | LS: Tap Cover')]]
            self.assertEqual(resets, [250, 250])

    def test_only_the_fn_layers_and_after_turn_the_gyro_off(self):                        # R142
        for name, layout in self.each():
            for title in GYRO_ON_UNDER:
                self.assertNotIn('gyro', layout.active(title), title)
            for title in GYRO_OFF_IN:
                self.assertEqual(layout.active(title)['gyro']['mode'], 'disabled', title)

    def test_bases_gyro_has_the_new_deadzone_and_precision_speed(self):
        for name, layout in self.each():
            settings = layout.active('Base')['gyro']['settings']
            # 1.3 set 18 and 54; Ibex 1.4 (author, 2026-12-22) sets 0 and 300: 3 deg/s, no deadzone.
            self.assertEqual((settings['gyro_speed_deadzone'], settings['gyro_precision_speed']), ('0', '300'))


if __name__ == '__main__':
    unittest.main()
