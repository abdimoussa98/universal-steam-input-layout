"""Scenarios for Ibex 1.3 (Neptune 90.79, DSE 1.3): the layout fixes of 2026-12-21.

The record is findings/2026-12-21-layout-fixes/README.md; the plan is plans/2026-12-21-layout-fixes.md.

- A bumper or trigger modifier held past 300 ms brings its cursor gyro; at 250 ms it hasn't yet, and its tap
  still scrolls (R121). Until 1.3 the hold was 200 ms.
- Only the Fn layers turn the gyro off: a menu button held for less than Fn's 200 ms, or tapped, leaves the gyro
  to the layer under it (R142).
- On the Edge (D1 to D4, `controller="dse"`): the layers that changed since DSE 1.2 and that no Edge scenario put
  on the stack (R165). In Base a menu button is the gyro's button since DSE 1.3, so a double tap and hold aims it
  while held; a swipe in a bumper's Double Tap types its key; `Menu Keys`' clear still works without the deleted
  click layers; a pad click during the turn assist gives the arrow, and the ramp comes back.

Momentum, the right stick's sensitivity and Base's gyro speeds are settings the simulator doesn't model; the
contract tests hold them (tests/contracts/ibex/test_layout_fixes_1_3.py).
"""
import unittest

from tests.scenario import DIRECTIONS, ScenarioCase, scenario
from tests.scenarios.dse.test_scenarios_dse_1_0 import click, gyro_aims, let_go, swipe

MODIFIERS = {"L1": ("L1: Modifier 0", "L1: Temp Cursor Gyro"), "R1": ("R1: Modifier 1", "R1: Temp Cursor Gyro")}
MENU = {"Select": "Menu Left", "Start": "Menu Right"}
CP = "center_trackpad"
# a menu button: its tap's window, the second press's layer and cover, and the key the second press types
SECOND_PRESS = {"Select": ("Menu Left: Double Tap", "Menu Left: Escape", "Menu Left: Double Tap Cover", "ESCAPE"),
                "Start": ("Menu Right: Double Tap", "Menu Right: Tab", "Menu Right: Double Tap Cover", "TAB")}
WHEEL = {"L1": "mouse_wheel SCROLL_DOWN", "R1": "mouse_wheel SCROLL_UP"}      # a bumper tap's own wheel step


class ModifierHold(ScenarioCase):
    @scenario("ibex 1.3 H1", rules=("R121",), rests=("A12",))
    def test_the_cursor_gyro_comes_after_300_ms_of_hold(self):
        for button, (modifier, cursor) in MODIFIERS.items():
            for start, below in ((None, modifier), (("Base", "Gyro"), f"Gyro | {modifier}")):
                for pad in self.each(start=start):
                    pad.hold(button).wait(250)
                    self.assertEqual(pad.top, below, (button, start, "not yet at 250 ms"))
                    pad.wait(100)
                    self.assertEqual(pad.top, cursor, (button, start))
                    pad.let_go(button).wait(400)
                    self.assertEqual(pad.names(), start or ("Base",))

    @scenario("ibex 1.3 H2", rules=("R121",), rests=("A12",))
    def test_a_bumper_let_go_at_250_ms_still_scrolls(self):
        for button, (modifier, cursor) in MODIFIERS.items():
            for pad in self.each():
                pad.hold(button).wait(250).mark()
                pad.let_go(button).wait(100)
                self.assertTrue(pad.lacks(cursor), button)
                self.assertEqual(len(pad.typed()), 1, "one scroll tick, as a tap")
                pad.wait(400)
                self.assertEqual(pad.names(), ("Base",))


class GyroUnderTheMenus(ScenarioCase):
    @scenario("ibex 1.3 G1", rules=("R142",))
    def test_a_menu_button_turns_the_gyro_off_only_once_fn_is_up(self):
        for button, side in MENU.items():
            for start in (None, ("Base", "Gyro")):
                for pad in self.each(start=start):
                    before = pad.gyro_off()
                    pad.hold(button).wait(100)
                    self.assertEqual(pad.top, f"{side}: Entry Point")
                    self.assertEqual(pad.gyro_off(), before, (button, start, "the Entry Point leaves the gyro"))
                    pad.wait(200)
                    self.assertEqual(pad.top, f"{side}: Fn Layer")
                    self.assertTrue(pad.gyro_off(), (button, start))
                    pad.let_go(button).wait(400)
                    self.assertEqual(pad.gyro_off(), before)

    @scenario("ibex 1.3 G2", rules=("R142",))
    def test_a_menu_tap_and_its_double_tap_leave_the_gyro_on(self):
        for button, side in MENU.items():
            for pad in self.each(start=("Base", "Gyro")):
                pad.tap(button).wait(50)
                self.assertEqual(pad.top, f"{side}: Double Tap")
                self.assertFalse(pad.gyro_off(), button)
                pad.wait(500)
                self.assertFalse(pad.gyro_off(), button)


class OnTheEdge(ScenarioCase):
    @scenario("ibex 1.3 D1", rules=("R142", "R185"), controller="dse")
    def test_on_the_edge_a_menu_double_tap_leaves_the_gyro_and_in_base_the_held_button_aims_it(self):
        """In `Gyro` the gyro aims all through a menu tap and a double tap and hold (R142). In Base, Start or Select
        is the gyro's button since DSE 1.3 (R185): the tap's window has nothing held, and the second press, which
        brings no Fn layer, aims it for as long as it is held. Until 1.2 both layers turned the gyro off."""
        for button, (window, second, cover, key) in SECOND_PRESS.items():
            for start in (None, ("Base", "Gyro")):
                for pad in self.each(start=start, controller="dse"):
                    pad.tap(button).wait(30)
                    self.assertEqual(pad.top, window)
                    self.assertEqual(gyro_aims(pad), start is not None, (button, start, "the window"))
                    pad.hold(button).wait(400)
                    self.assertTrue(pad.has(second, cover), button)
                    self.assertTrue(gyro_aims(pad), (button, start, "the second press"))
                    pad.let_go(button).wait(400)
                    self.assertEqual(pad.names(), start or ("Base",))
                    self.assertEqual(pad.typed(), [key])
                    self.assertEqual(gyro_aims(pad), start is not None, (button, start))

    @scenario("ibex 1.3 D2", rules=("R172",), rests=("A79",), controller="dse")
    def test_on_the_edge_a_swipe_in_a_bumpers_double_tap_types_its_key(self):
        """The window's own swipe types the key, with no key layer (R172). That it types once rests on Momentum
        being off (A79), a setting the simulator doesn't model."""
        for button, wheel in WHEEL.items():
            for pad in self.each(controller="dse"):
                pad.tap(button).wait(30)
                self.assertEqual(pad.top, f"{button}: Double Tap")
                swipe(pad, DIRECTIONS["left"])
                self.assertEqual(pad.typed(), [wheel, "ESCAPE"], button)
                self.assertTrue(pad.lacks("CTP: Escape"), "the window types the key itself")
                pad.sim.release((CP, DIRECTIONS["left"]))
                pad.sim.release((CP, "edge"))
                pad.lift("CP").wait(400)
                self.assertEqual(pad.names(), ("Base",))

    @scenario("ibex 1.3 D3", rules=("R158", "R178"), rests=("A27",), controller="dse")
    def test_on_the_edge_a_menu_button_and_a_stick_click_clear_menu_keys(self):
        """`Menu Keys`' stick-click chords no longer remove the deleted click layers (R178 f); the clear is that of
        90.25 K6."""
        for menu in ("Start", "Select"):
            for stick, key in (("LS", "Q"), ("RS", "E")):
                for pad in self.each(start=("Base", "Menu Keys"), controller="dse"):
                    pad.hold(menu).wait(50).mark().click(stick)
                    self.assertEqual((pad.top, pad.typed()), ("Transition Set 2", []), (menu, stick))
                    pad.let_go(menu)
                    self.assertTrue(pad.lacks("Menu Keys", "Transition Set 2"))
                    pad.mark().lift(stick).wait(300).click(stick)
                    self.assertEqual(pad.typed(), [key])                     # Base again

    @scenario("ibex 1.3 D4", rules=("R114", "R183"), rests=("A80", "A81"), controller="dse")
    def test_on_the_edge_a_pad_click_during_the_turn_assist_gives_the_arrow(self):
        """The ramp layers' pad groups bind only the click, which ends the ramp, and the stick, still out, brings it
        back at once (R114). The direction falls through them to Base's shifted pad (A80, A81): on the Edge, a check.
        Until 1.2 the click layers kept the ramp off until the thumb lifted."""
        for wait, stage in ((5, "Turning Ramp Up 0"), (255, "Turning Ramp Up 1")):
            for pad in self.each(controller="dse"):
                pad.push("RS").wait(wait)
                self.assertEqual(pad.top, stage)
                click(pad, "left_trackpad_click")
                pad.sim.press((CP, "edge"))
                pad.sim.press((CP, DIRECTIONS["left"]))
                pad.wait(150)
                self.assertEqual(pad.typed(), ["LEFT_ARROW"], stage)
                self.assertTrue(pad.has("Gyro Off Ramp Up", "Turning Ramp Up 0"), "the ramp is back")
                pad.sim.release((CP, DIRECTIONS["left"]))
                pad.sim.release((CP, "edge"))
                let_go(pad, "left_trackpad_click")
                pad.recentre("RS").wait(100)
                self.assertEqual(pad.names(), ("Base",))
                self.assertEqual(pad.typed(), ["LEFT_ARROW"])


if __name__ == "__main__":
    unittest.main()
