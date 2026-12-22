"""DSE 1.3: the Edge's arrow keys are Base's mode shift of the whole pad (R183, A80), on the working layouts.

The conversion step is `convert.arrow_shift`, with its small-layout tests in tests/unit/test_convert_arrow_shift.py;
the press sequences are scenarios dse 1.0 E2 to E4, rewritten for 1.3.

Fixture responsibility: contracts/dse. See docs/testing.md and tests/test-map.csv.
"""
from tests.support.fixtures.convert import *


class ArrowShiftContract(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.dse_layouts = {v: Layout(convert.readable(load_json(controllers.DSE.working_json(v))))
                           for v in controllers.VARIANTS}

    def test_the_arrow_keys_are_a_mode_shift_of_the_whole_pad(self):                    # R183, since DSE 1.3
        for variant in controllers.VARIANTS:
            layout = self.dse_layouts[variant]
            with self.subTest(variant):
                base = layout.presets["Base"]["group_source_bindings"]
                (gid,) = [gid for gid, state in base.items() if state == "center_trackpad inactive modeshift"]
                shift = layout.groups[gid]
                self.assertEqual(shift["mode"], "dpad")
                self.assertEqual(shift["settings"]["deadzone"], "23000", "a click in the centre gives nothing")
                self.assertEqual({name: list(actions(value["activators"]["Full_Press"]))
                                  for name, value in shift["inputs"].items()},
                                 {"dpad_north": ["key_press UP_ARROW, , "], "dpad_south": ["key_press DOWN_ARROW, , "],
                                  "dpad_east": ["key_press RIGHT_ARROW, , "], "dpad_west": ["key_press LEFT_ARROW, , "]})
                switch = layout.active("Base")["switch"]["inputs"]
                for name in convert.HALF_CLICKS:
                    self.assertEqual(switch[name]["activators"],
                                     act(f"mode_shift center_trackpad {gid}", haptic_intensity="3"), name)
                self.assertNotIn("click", layout.active("Base")["center_trackpad"].get("inputs", {}))
                named = {target for title in layout.presets for g in layout.active(title).values()
                         for _, _, entry in convert.activators(g) for _, target in layout.layer_ops(entry)}
                self.assertFalse(named & {convert.CLICK_ENTRY, convert.ARROWS_LAYER})


if __name__ == "__main__":
    unittest.main()
