"""DSE 1.5 conversion steps on small layouts: the arrow keys as Base's mode shift of the whole pad, and the swipes'
sensitivity (R183). The working layouts' check is tests/contracts/dse/test_arrow_shift.py.

Fixture responsibility: unit. See docs/testing.md and tests/test-map.csv.
"""
from tests.support.fixtures.convert import *

class ArrowShiftTests(unittest.TestCase):
    """Since DSE 1.3 the Edge's arrow keys are Base's mode shift of the whole pad, on both pad-half clicks (R183)."""

    def layout(self):
        arrows = {"dpad_north": "UP_ARROW", "dpad_south": "DOWN_ARROW", "dpad_east": "RIGHT_ARROW",
                  "dpad_west": "LEFT_ARROW"}
        data = toy({"Base": {"center_trackpad": ("2dscroll", {"click": act(add("CTP: Click Entry Point")),
                                                              "dpad_west": act(add("CTP: Escape"))}),
                             "switch": ("switches", {"button_a": act("key_press A, , ")})},
                    "CTP: Click Entry Point": {"center_trackpad": ("dpad", {"edge": act(add("CTP: Arrow Keys"))})},
                    "CTP: Arrow Keys": {"center_trackpad": ("dpad", {name: act(f"key_press {key}, , ")
                                                                     for name, key in arrows.items()},
                                                            {"layer": "1", "deadzone": "23000"})},
                    "CTP: Escape": {"center_trackpad": ("single_button", {
                        "touch": act("key_press ESCAPE, , "),
                        "click": act([remove("CTP: Escape"), add("CTP: Click Entry Point")])})}})
        cm = data["controller_mappings"]
        cm["group"].append({"id": "99", "mode": "absolute_mouse", "inputs": {}, "settings": {}})
        cm["preset"][0]["group_source_bindings"]["99"] = "center_trackpad inactive modeshift"
        return data

    def test_bases_slot_becomes_the_arrow_dpad_and_both_half_clicks_shift_to_it(self):
        data = self.layout()
        gid = convert.arrow_shift(data, convert.Report())
        self.assertEqual(gid, "99")
        shift = Layout(data).groups["99"]
        self.assertEqual((shift["mode"], shift["settings"]), ("dpad", {"layout": "0"}))
        self.assertEqual(data["controller_mappings"]["preset"][0]["group_source_bindings"]["99"],
                         "center_trackpad active modeshift")
        self.assertEqual(shift["inputs"]["dpad_west"]["activators"], act("key_press LEFT_ARROW, , "))
        switches = group(data, "Base", "switch")["inputs"]
        for half in convert.HALF_CLICKS:
            self.assertEqual(switches[half]["activators"], act("mode_shift center_trackpad 99", interruptable="0"))
        self.assertIn("button_a", switches)

    def test_every_add_of_the_click_entry_point_goes_and_the_rest_of_each_bind_stays(self):
        data = self.layout()
        convert.arrow_shift(data, convert.Report())
        self.assertNotIn("click", group(data, "Base", "center_trackpad")["inputs"])
        self.assertEqual(group(data, "CTP: Escape", "center_trackpad")["inputs"]["click"]["activators"],
                         act(remove("CTP: Escape")))
        named = " ".join(a for g in data["controller_mappings"]["group"] for _, _, e in convert.activators(g)
                         for a in actions(e))
        self.assertNotIn("CTP: Click Entry Point", named)

    def test_bases_swipe_states_the_sensitivity_and_the_layers_swipes_follow_it(self):    # R183, since DSE 1.5
        swipe = lambda: ("2dscroll", {}, {"sensitivity": "50", "scroll_friction": "0"})
        data = toy({"Base": {"center_trackpad": swipe()}, "Window": {"center_trackpad": swipe()},
                    "Pointer": {"center_trackpad": ("absolute_mouse", {}, {"sensitivity": "50"})}})
        self.assertEqual(convert.swipe_sensitivity(data, "550"), 1)
        self.assertEqual(group(data, "Base", "center_trackpad")["settings"]["sensitivity"], "550")
        self.assertEqual(group(data, "Window", "center_trackpad")["settings"], {"scroll_friction": "0"})
        self.assertEqual(group(data, "Pointer", "center_trackpad")["settings"], {"sensitivity": "50"})



if __name__ == "__main__":
    unittest.main()
