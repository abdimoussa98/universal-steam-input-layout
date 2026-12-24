"""Scenarios for DSE 1.0: the DualSense Edge's layout, converted from Ibex 1.0 (R180 to R185; C5).

The record is findings/2026-10-15-ibex-base/README.md; the plan is
plans/2026-10-15-controller-dirs-and-release-pipeline.md, part 4. Each runs on the Edge's working layouts
(`self.each(controller="dse")`); the layers they reach count for the Edge, not for Neptune.

- The whole pad, `CP`, has the left pad's gestures: a swipe adds a key layer whose touch types the key, a click on
  the ring gives that direction's arrow key, and a click in the centre gives nothing (R183). Since 1.3 the click
  is Base's mode shift of the whole pad to an arrow-key D-pad, on either half's click switch (A80); E2 to E4
  were rewritten for it, where they used the click layers 1.3 deleted.
- The mute button is the middle mouse button (R184).
- `Gyro` and its modifiers have no gyro enable button: there the gyro aims with both sticks centred, and
  `Gyro Off Ramp Up` turns it off. Base keeps its own (R185).
- The grips trade places: Shift on the left paddle (L5), Ctrl on the left front button (L4) (R181).
- With no stick touch, a release missed while the Steam menu was open clears at the next stick push to the edge,
  where Neptune clears it at the next stick touch (R170).
"""
import unittest

from steam_layout.flow_model import chord_condition
from tests.scenario import DIRECTIONS as ARROW_PARTS, ScenarioCase, scenario

CP = "center_trackpad"
SWIPES = {"CTP: Escape": ("left", "dpad_west", "ESCAPE"), "CTP: Enter": ("right", "dpad_east", "RETURN"),
          "CTP: Tab": ("up", "dpad_north", "TAB"), "CTP: Backspace": ("down", "dpad_south", "BACKSPACE")}
ARROWS = {"left": "LEFT_ARROW", "right": "RIGHT_ARROW", "up": "UP_ARROW", "down": "DOWN_ARROW"}
HALVES = ("left_click", "right_click")          # the pad-half switches, by Steam's names since DSE 1.5
HOMES = (None, ("Base", "Gyro"), ("Base", "Steering"), ("Base", "Cursor Gyro"))   # E2's start stacks


def swipe(pad, part):
    """The thumb lands on the whole pad and slides out to a direction, with no click: Base's swipe."""
    pad.touch("CP").wait(20)
    pad.sim.press((CP, "edge"))
    pad.sim.press((CP, part))
    return pad.wait(60)


def click(pad, half):
    """The thumb lands in the centre of the whole pad and clicks it, on one half: the half's switch and the
    pad's click."""
    pad.touch("CP").wait(20)
    pad.sim.press(("switch", half))
    pad.sim.press((CP, "click"))
    return pad.wait(30)


def let_go(pad, half):
    pad.sim.release((CP, "click"))
    pad.sim.release(("switch", half))
    return pad.lift("CP")


def gyro_aims(pad):
    """True if the topmost gyro group on the stack turns the gyro into mouse movement now: gyro to mouse, with
    its enable mask met by what is held. A group that states no mask takes the one of the next gyro group below,
    down to Base's (A82); until 1.5 this read it as always on, which hid that `Gyro` never was."""
    groups = [group for title in reversed(pad.stack) if (group := pad.layout.active(title).get("gyro"))]
    if not groups or groups[0]["mode"] != "gyro_to_mouse":
        return False
    masks = (group["settings"] for group in groups if "gyro_ratchet_button_mask" in (group.get("settings") or {}))
    settings = next(masks, None)
    return settings is None or chord_condition(settings).satisfied(pad.sim.held)


class WholePad(ScenarioCase):
    @scenario("dse 1.0 E1", rules=("R183",), rests=("A10", "A76"), controller="dse")
    def test_a_swipe_adds_its_key_layer_whose_touch_types_the_key(self):
        for layer, (_, part, key) in SWIPES.items():
            for pad in self.each(controller="dse"):
                swipe(pad, part)
                self.assertEqual(pad.top, layer)
                self.assertEqual(pad.typed(), [key])
                pad.sim.release((CP, part))
                pad.sim.release((CP, "edge"))
                pad.lift("CP").wait(100)
                self.assertEqual(pad.names(), ("Base",))

    @scenario("dse 1.0 E2", rules=("R183",), rests=("A10", "A76", "A80"), controller="dse")
    def test_a_click_on_the_ring_gives_that_directions_arrow_key(self):
        """Since 1.3 the click is Base's mode shift of the whole pad, on the half's switch (A80). The thumb leaves
        the ring before the click lets go: the shift ends with the click, and a direction still held then is
        Base's swipe again, which the simulator fires (the old click layers stayed until the thumb lifted; an
        Edge check in findings/2026-12-21-layout-fixes/). The shift is Base's, so it answers only where no layer
        above has a group of its own for the pad: in `Gyro`, `Steering` and `Cursor Gyro` as in Base, where the
        click layers of 1.0 to 1.2 gave the arrows too."""
        for start in HOMES:
            home = start or ("Base",)
            for half in HALVES:
                for where, arrow in ARROWS.items():
                    for pad in self.each(start=start, controller="dse"):
                        click(pad, half)
                        pad.sim.press((CP, "edge"))
                        pad.sim.press((CP, ARROW_PARTS[where]))
                        pad.wait(150)
                        self.assertEqual(pad.names(), home, "no layer: the arrows are a mode shift")
                        self.assertEqual(pad.typed(), [arrow], (start, half, where))
                        pad.sim.release((CP, ARROW_PARTS[where]))
                        pad.sim.release((CP, "edge"))
                        let_go(pad, half).wait(100)
                        self.assertEqual(pad.names(), home)
                        self.assertEqual(pad.typed(), [arrow], "the shift ends with the click")

    @scenario("dse 1.0 E3", rules=("R183",), rests=("A10", "A76", "A80"), controller="dse")
    def test_a_click_in_the_centre_gives_nothing(self):
        for half in HALVES:
            for pad in self.each(controller="dse"):
                click(pad, half).wait(200)
                self.assertEqual(pad.typed(), [], "no middle click and no Caps Lock")
                self.assertEqual(pad.names(), ("Base",))
                let_go(pad, half).wait(100)
                self.assertEqual(pad.names(), ("Base",))

    @scenario("dse 1.0 E4", rules=("R183",), rests=("A6", "A76", "A80"), either=("A9",), controller="dse")
    def test_a_click_in_a_key_layer_ends_it_and_goes_on_to_the_arrow_keys(self):
        """The half's switch goes down before the pad's click: the simulator can't press the two at once, and
        with the click first the key layer's removal shows Base's swipe again before the shift is held (the
        Edge check in findings/2026-12-21-layout-fixes/)."""
        for layer, (where, part, key) in SWIPES.items():
            for pad in self.each(controller="dse"):
                swipe(pad, part)
                pad.sim.press(("switch", HALVES[0]))
                pad.sim.press((CP, "click"))
                pad.wait(150)
                self.assertTrue(pad.lacks(layer), "the click removes the key layer")
                self.assertEqual(pad.typed(), [key, ARROWS[where]], "Base's shift answers the held direction")
                pad.sim.release((CP, part))
                pad.sim.release((CP, "edge"))
                let_go(pad, HALVES[0]).wait(150)
                self.assertEqual(pad.names(), ("Base",))


class TheRest(ScenarioCase):
    @scenario("dse 1.0 E5", rules=("R184",), rests=("A75",), controller="dse")
    def test_mute_is_the_middle_mouse_button_in_base_and_in_a_modifier_layer(self):
        for pad in self.each(controller="dse"):
            pad.tap("Mute")
            self.assertEqual(pad.typed(), ["mouse_button MIDDLE"])
            pad.hold("L1").wait(200).mark()
            self.assertTrue(pad.has("L1: Modifier 0"))
            pad.tap("Mute")
            self.assertEqual(pad.typed(), ["mouse_button MIDDLE"])
            pad.let_go("L1").wait(100)

    @scenario("dse 1.0 E6", rules=("R185",), rests=("A82",), controller="dse")
    def test_in_gyro_the_gyro_aims_with_the_sticks_centred_and_the_gyro_off_layer_stops_it(self):
        for pad in self.each(controller="dse", start=("Base", "Gyro")):
            self.assertTrue(gyro_aims(pad), "no stick touched and no button held")
            pad.hold("L1").wait(200)
            self.assertTrue(pad.has("Gyro | L1: Modifier 0") and gyro_aims(pad), "a modifier of Gyro takes its mask")
            pad.let_go("L1").wait(200)
            pad.push("RS", "right").wait(100)
            self.assertTrue(pad.has("Gyro Off Ramp Up") and not gyro_aims(pad))
            pad.recentre("RS").wait(200)
            self.assertTrue(gyro_aims(pad))
        for pad in self.each(controller="dse"):
            self.assertFalse(gyro_aims(pad), "Base keeps its enable mask (author: not Base)")

    @scenario("dse 1.0 E8", rules=("R170",), rests=("A25",), controller="dse")
    def test_a_missed_release_clears_on_the_next_stick_push(self):
        """Where Neptune clears a release missed while the Steam menu was open at the next stick touch, the Edge, with
        no stick touch, clears it at the next push of either stick to its edge: the edges' cleanup functions."""
        missed = {"menu": lambda pad: pad.hold("Select").wait(50).miss("Select"),
                  "modifier": lambda pad: pad.hold("L1").wait(300).miss("L1"),
                  "modifier 2": lambda pad: pad.hold("L1").wait(30).hold("R1").wait(300).miss("L1", "R1")}
        for what, gesture in missed.items():
            for stick in ("LS", "RS"):
                for pad in self.each(controller="dse"):
                    gesture(pad).wait(100)
                    self.assertNotEqual(pad.names(), ("Base",), what)
                    pad.flick(stick, "up").wait(300)
                    self.assertEqual(pad.names(), ("Base",), (what, stick))

    @scenario("dse 1.0 E7", rules=("R181",), controller="dse")
    def test_shift_is_on_the_left_paddle_and_ctrl_on_the_left_front_button(self):
        paddles = {("switch", "button_back_left"): "LEFT_SHIFT", ("switch", "button_back_right"): "SPACE",
                   ("switch", "button_back_left_upper"): "LEFT_CONTROL", ("switch", "button_back_right_upper"): "LEFT_ALT"}
        for control, key in paddles.items():
            for pad in self.each(controller="dse"):
                pad.sim.press(control)
                pad.wait(30)
                pad.sim.release(control)
                self.assertEqual(pad.typed(), [key], control)


if __name__ == "__main__":
    unittest.main()
