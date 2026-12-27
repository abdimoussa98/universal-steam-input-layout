"""Ibex 1.8 (Neptune 90.84, DSE 1.9): the right stick's ring in the both-sticks exits, the Steering chords' order, and
the opener of `Menu Keys`.

The record is findings/2026-12-27-right-stick-ring-and-steering-order/README.md. A real Steam showed the faults and
none shows on the simulator: it doesn't know how far a stick goes (A86), and it plays the stored orders alike. So these
hold what the layout states.

Fixture responsibility: contracts/ibex. See docs/testing.md and tests/test-map.csv.
"""
import json
import unittest

from steam_layout import controllers
from steam_layout.model import Layout, map_title
from tests.scenario import RENAME

BOTH_STICKS = {"Cursor Gyro", "Menu Keys", "L1: Temp Cursor Gyro", "R1: Temp Cursor Gyro"}
DEFLECTED = {"joystick": 1 << 31, "right_joystick": 1 << 30}        # the bit of the other stick's deflect
SECOND_DRIVER = {"Steering | R1: W Key": ("left_bumper", "left_trigger", ["Steering | L1: S Key", "Steering | R1!L1: Modifier 2"]),
                 "Steering | L1: S Key": ("right_bumper", "right_trigger", ["Steering | R1: W Key", "Steering | L1!R1: Modifier 2"])}
# The layer on while both menu buttons are held, the first of them, the second and its chord number, the first's Fn layer.
OPENERS = (("Menu Left!Right: Entry Point", "button_menu", "button_escape", "14", "Menu Left: Fn Layer"),
           ("Menu Right!Left: Entry Point", "button_escape", "button_menu", "15", "Menu Right: Fn Layer"))


def layouts():
    for controller in controllers.CONTROLLERS:
        for variant in controllers.VARIANTS:
            name = (lambda title: map_title(title, RENAME)) if variant == "alternative" else (lambda title: title)
            yield controller.name, variant, Layout(json.loads(controller.working_json(variant).read_text(encoding="utf-8"))), name


def chords(entry):
    found = (entry.get("activators") or {}).get("chord") or []
    return found if isinstance(found, list) else [found]


def radius(layout, title, source):
    group = layout.active(title).get(source) or {}
    return (group.get("settings") or {}).get("edge_binding_radius")


class RightRingAndSteeringOrder(unittest.TestCase):
    def test_both_sticks_end_a_layer_at_the_same_radius(self):                                             # R186
        for controller, variant, layout, name in layouts():
            exits = {source: {title for title in layout.presets
                              for chord in chords(((layout.active(title).get(source) or {}).get("inputs") or {}).get("edge") or {})
                              if int((chord.get("settings") or {}).get("gyro_ratchet_button_mask") or 0) & bit
                              and (title in {target for op, target in layout.layer_ops(chord) if op == "remove_layer"})}
                     for source, bit in DEFLECTED.items()}
            with self.subTest(controller=controller, variant=variant):
                self.assertEqual(exits["right_joystick"], {name(title) for title in BOTH_STICKS})
                self.assertEqual(exits["joystick"], exits["right_joystick"])
                for title in exits["right_joystick"]:
                    left = radius(layout, title, "joystick") or radius(layout, "Base", "joystick")       # A50
                    self.assertEqual((title, radius(layout, title, "right_joystick")), (title, left))

    def test_no_other_layer_and_not_base_changed_its_right_ring(self):
        for controller, variant, layout, name in layouts():
            with self.subTest(controller=controller, variant=variant):
                self.assertEqual(radius(layout, "Base", "right_joystick"), "32767")
                self.assertEqual({t for t in layout.presets if radius(layout, t, "right_joystick") == "21700"},
                                 {name(title) for title in BOTH_STICKS})

    def test_the_second_drivers_adds_are_stored_last(self):                                                # R187
        for controller, variant, layout, name in layouts():
            for title, (bumper, trigger, adds) in SECOND_DRIVER.items():
                source, control = (trigger, "edge") if variant == "alternative" else ("switch", bumper)
                [chord] = chords(layout.active(name(title))[source]["inputs"][control])
                ops = layout.layer_ops(chord)
                with self.subTest(controller=controller, variant=variant, layer=title):
                    self.assertEqual(ops[:2], [("add_layer", name(add)) for add in adds])       # as they run: the last first (A4)
                    self.assertEqual({op for op, _ in ops[2:]}, {"remove_layer"})

    def test_the_first_menu_button_opens_menu_keys(self):                                                  # R188
        for controller, variant, layout, name in layouts():
            for title, first, second, number, fn in OPENERS:
                inputs = layout.active(title)["switch"]["inputs"]
                held = inputs[first]["activators"]
                [chord] = chords(inputs[first])
                ops = layout.layer_ops(chord)
                with self.subTest(controller=controller, variant=variant, layer=title):
                    self.assertEqual(list(held), ["chord", "release"])       # the Release first and it doesn't open (A52)
                    self.assertEqual(chord["settings"], {"chord_button": number, "delay_start": "200", "haptic_intensity": "1"})
                    self.assertEqual(ops[-3:], [("remove_layer", title), ("add_layer", "Menu Keys"), ("remove_layer", fn)])
                    self.assertEqual(held["release"], layout.active(fn)["switch"]["inputs"][first]["activators"]["release"])
                    self.assertNotIn("chord", inputs[second]["activators"])


if __name__ == "__main__":
    unittest.main()
