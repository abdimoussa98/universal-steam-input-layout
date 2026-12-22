"""DSE 1.3 conversion steps on small layouts: the arrow keys as Base's mode shift of the whole pad (R183) and Base's
gyro mask from the old Edge layouts (R185). The working layouts' check is tests/contracts/dse/test_arrow_shift.py.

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
        self.assertEqual((shift["mode"], shift["settings"]), ("dpad", {"deadzone": "23000"}))
        self.assertEqual(shift["inputs"]["dpad_west"]["activators"], act("key_press LEFT_ARROW, , "))
        switches = group(data, "Base", "switch")["inputs"]
        for half in convert.HALF_CLICKS:
            self.assertEqual(switches[half]["activators"], act("mode_shift center_trackpad 99", haptic_intensity="3"))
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

    def test_bases_gyro_takes_the_old_edge_mask_with_steams_default_any_or_all(self):    # R185, since DSE 1.3
        masked = {"gyro_ratchet_button_mask": "3221245952", "gyro_ratchet_button_requireany_or_all": "1",
                  "gyro_natural_sensitivity": "300"}
        data = toy({"Base": {"gyro": ("gyro_to_mouse", {}, masked)}})
        self.assertEqual(convert.base_gyro(data, "20480"), "3221245952")
        self.assertEqual(group(data, "Base", "gyro")["settings"],
                         {"gyro_ratchet_button_mask": "20480", "gyro_natural_sensitivity": "300"})



if __name__ == "__main__":
    unittest.main()
