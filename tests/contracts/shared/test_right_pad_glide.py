"""The right pad's trackball glide (R191): what the layouts must not do on the pad's touch.

Current Ibex and Neptune layouts, read only. That the cursor does glide is played on a real Steam:
findings/2026-12-28-trackball-glide/.

Fixture responsibility: contracts/shared. See docs/testing.md.
"""
import json
import unittest

from steam_layout import controllers
from steam_layout.model import Layout, actions, entries

KNOWN = {"Base": ["add_layer RTP: Entry Point"],                  # which takes the touch over as it lands
         "RTP: Click Entry Point": ["remove_layer RTP: Mouse Buttons"]}     # on only after a click


def repeating(layout):
    found = {}
    for title in layout.presets:
        touch = layout.active(title).get("right_trackpad", {}).get("inputs", {}).get("touch", {})
        for _, entry in entries(touch.get("activators", {})):
            if entry.get("settings", {}).get("hold_repeats") != "1":
                continue
            for binding in actions(entry):
                words = binding.split(",")[0].split()
                if words[0] == "controller_action" and words[1].endswith("_layer"):
                    found.setdefault(title, []).append(f"{words[1]} {layout.resolve(words[2])}")
    return found


def current():
    for name in ("ibex", "neptune"):                             # the Edge has no right pad
        for gyro in controllers.GYROS:
            for variant in controllers.VARIANTS:
                path = controllers.get(name).working_json(variant, gyro)
                yield path.name, json.loads(path.read_text(encoding="utf-8"))


class RightPadGlideTests(unittest.TestCase):
    def test_no_layer_command_repeats_under_a_resting_thumb(self):
        for name, data in current():
            with self.subTest(name):
                self.assertEqual(repeating(Layout(data)), KNOWN)

    def test_a_reset_on_the_entry_point_is_found(self):
        _, data = next(current())
        layout = Layout(data)
        cover = layout.order.index(next(key for key, title in layout.titles.items() if title == "RTP: Tap Cover")) + 1
        layout.active("RTP: Entry Point")["right_trackpad"]["inputs"]["touch"]["activators"]["Full_Press"] = {
            "bindings": {"binding": f"controller_action remove_layer {cover} 0 0, , "},
            "settings": {"hold_repeats": "1", "repeat_rate": "200", "interruptable": "0"}}
        self.assertEqual(repeating(layout)["RTP: Entry Point"], ["remove_layer RTP: Tap Cover"])


if __name__ == "__main__":
    unittest.main()
