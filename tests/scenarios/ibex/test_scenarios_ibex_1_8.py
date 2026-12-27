"""Scenarios for Ibex 1.8 (Neptune 90.84, DSE 1.9): the both-sticks exits, a second driver in Steering, and
the opener of `Menu Keys`.

The record is findings/2026-12-27-right-stick-ring-and-steering-order/README.md. A pushed stick here is one past its
ring, which the right one could not reach until 1.8 (A86), so these say what follows when it does. The gestures were
also played on a real Steam.
"""
import unittest

from tests.scenario import ScenarioCase, scenario

ENDS = {"Cursor Gyro": ("Base", "Gyro", "Cursor Gyro"), "Menu Keys": ("Base", "Menu Keys")}


class BothSticksOut(ScenarioCase):
    @scenario("ibex 1.8 B1", rules=("R186",), rests=("A50", "A86"))
    def test_both_sticks_out_end_the_layer_whichever_goes_last(self):
        for layer, stack in ENDS.items():
            for first, last in (("LS", "RS"), ("RS", "LS")):
                for pad in self.each(start=stack):
                    pad.push(first).wait(300)
                    self.assertTrue(pad.has(layer), (layer, first, "alone ends nothing"))
                    pad.push(last).wait(200)
                    self.assertFalse(pad.has(layer), (layer, first, last))
                    self.assertEqual(pad.names()[:len(stack) - 1], stack[:-1], (layer, first, last, "nothing else goes"))

    @scenario("ibex 1.8 B2", rules=("R186",), rests=("A50", "A86"))
    def test_both_sticks_out_end_the_cursor_of_a_held_modifier(self):
        for button in ("L1", "R1"):
            for first, last in (("LS", "RS"), ("RS", "LS")):
                for pad in self.each():
                    pad.hold(button).wait(450)
                    self.assertTrue(pad.has(f"{button}: Temp Cursor Gyro"), button)
                    pad.push(first).wait(200).push(last).wait(200)
                    self.assertFalse(pad.has(f"{button}: Temp Cursor Gyro"), (button, first, last))


class SecondDriver(ScenarioCase):
    @scenario("ibex 1.8 D1", rules=("R174", "R187"), rests=("A4", "A7"))
    def test_a_second_driver_after_a_flick_lands_over_the_first_and_leaves_it_there(self):
        for held, other in (("R1", "L1"), ("L1", "R1")):
            drivers = {"R1": "Steering | R1: W Key", "L1": "Steering | L1: S Key"}
            for way in ("up", "down"):
                for gap in (20, 100, 300):
                    for pad in self.each(start="steering"):
                        case = (held, other, way, gap)
                        pad.hold(held).wait(300).flick("LS", way).wait(gap).hold(other).wait(300)
                        self.assertEqual(pad.names()[-3:], (drivers[held], drivers[other], f"Steering | {held}!{other}: Modifier 2"), case)
                        pad.let_go(other).wait(300)
                        self.assertEqual(pad.names()[:3], ("Base", "Steering", drivers[held]), case)
                        self.assertNotIn(f"Steering | {held}!{other}: Modifier 2", pad.names(), case)
                        pad.let_go(held).wait(500)
                        self.assertEqual((pad.names()[:2], pad.down()), (("Base", "Steering"), []), case)


class OpeningMenuKeys(ScenarioCase):
    @scenario("ibex 1.8 O1", rules=("R188",), rests=("A52", "A87"))
    def test_both_menu_buttons_held_open_it_however_far_apart(self):
        for first, second in (("Select", "Start"), ("Start", "Select")):
            for gap in (20, 60, 120, 190, 300):
                for pad in self.each():
                    pad.hold(first).wait(gap).hold(second).wait(300)
                    self.assertTrue(pad.has("Menu Keys"), (first, gap))
                    pad.let_go(second).wait(30).let_go(first).wait(500)
                    self.assertEqual((pad.names(), pad.down()), (("Base", "Menu Keys"), []), (first, gap))

    @scenario("ibex 1.8 O2", rules=("R188",), rests=("A52", "A87"))
    def test_letting_go_of_either_early_does_not_open_it(self):
        for first, second in (("Select", "Start"), ("Start", "Select")):
            for early, late in ((first, second), (second, first)):
                for ms in (30, 120, 170):
                    for pad in self.each():
                        pad.hold(first).wait(100).hold(second).wait(ms).let_go(early).wait(400)
                        self.assertFalse(pad.has("Menu Keys"), (first, early, ms))
                        pad.let_go(late).wait(500)
                        self.assertEqual((pad.names(), pad.down()), (("Base",), []), (first, early, ms))

    @scenario("ibex 1.8 O3", rules=("R188",), rests=("A52", "A87"))
    def test_quick_taps_of_the_second_button_all_arrive_and_open_nothing(self):
        for first, second, key in (("Select", "Start", "RETURN"), ("Start", "Select", "BACKSPACE")):
            for pad in self.each():
                pad.hold(first).wait(250).mark()
                for tap in range(3):
                    pad.tap(second).wait(300)
                    self.assertFalse(pad.has("Menu Keys"), (first, tap))
                pad.let_go(first).wait(500)
                self.assertEqual((pad.typed(), pad.names(), pad.down()), ([key] * 3, ("Base",), []), first)


if __name__ == "__main__":
    unittest.main()
