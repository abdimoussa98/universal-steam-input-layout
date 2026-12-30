"""The generic controller's layouts: the DualSense Edge's without a touchpad and a mute button (R192).

Fixture responsibility: contracts/generic. See docs/testing.md and tests/test-map.csv.
"""
from tests.support.fixtures.convert import *

PAD_KEYS = {"CTP: Escape", "CTP: Enter", "CTP: Tab", "CTP: Backspace"}
UPPER_BACK_BUTTONS = 1 << 22                       # without it Steam plays L4 and R4 as Y and B on another type
PAD_BITS = sum(1 << bit for bit in (17, 18, 19, 20, 27, 28))
TOUCH_BITS = 1 << 46 | 1 << 47


def binds(layout, title, skip=()):
    """What every input of a layer does, by source and input, with what a layer of the pad's own is left out."""
    found = {}
    for source, group in layout.active(title).items():
        if source.endswith("trackpad"):
            continue
        for name, kind, entry in convert.activators(group):
            if (source, name) in skip:
                continue
            listed = [a for a in actions(entry) if not any(pad in a for pad in PAD_KEYS)]
            settings = entry.get("settings") or {}
            if int(settings.get(convert.MASK, 0)) & PAD_BITS:
                continue
            found.setdefault((source, name), []).append((kind, listed, settings))
    return found


class GenericTests(unittest.TestCase):
    """Current generic layouts, both gyros and both variants, beside the Edge's made from the same Ibex release."""

    @classmethod
    def setUpClass(cls):
        cls.pairs = {}
        for path in controllers.GENERIC.working():
            gyro, variant = controllers.GENERIC.layout_of(path)
            edge = load_json(controllers.DSE.working_json(variant, gyro))
            cls.pairs[gyro, variant] = [Layout(convert.readable(data)) for data in (load_json(path), edge)]

    def test_there_are_four(self):                                                                    # R192
        self.assertEqual(set(self.pairs), {(g, v) for g in controllers.GYROS for v in controllers.VARIANTS})

    def test_steam_is_told_that_it_has_upper_back_buttons(self):                                      # R192
        self.assertEqual(controllers.GENERIC.controller_type, "controller_generic")
        self.assertTrue(int(controllers.GENERIC.controller_caps) & UPPER_BACK_BUTTONS)

    def test_nothing_is_left_of_a_touchpad_a_stick_touch_or_mute(self):                               # R178, R192
        for key, (made, _) in self.pairs.items():
            with self.subTest(key):
                self.assertFalse([t for t in made.presets if t.startswith(("LTP:", "RTP:", "CTP:", "LST:", "RST:"))])
                for title, preset in made.presets.items():
                    for gid, state in preset["group_source_bindings"].items():
                        source, group = state.split(" ")[0], made.groups[gid]
                        self.assertFalse(source.endswith("trackpad"), title)
                        self.assertFalse({"touch", "button_capture", "left_click", "right_click", "left_trackpad_touch",
                                          "right_trackpad_touch"} & set(group.get("inputs") or {}), title)
                        for name, _, entry in convert.activators(group):
                            settings = entry.get("settings") or {}
                            self.assertNotIn(settings.get("chord_button"), ("16", "17", "23", "24"), title)
                            self.assertFalse(int(settings.get(convert.MASK, 0)) & (PAD_BITS | TOUCH_BITS | 1 << 29), title)
                            for _, target in made.layer_ops(entry):
                                self.assertIn(target, made.presets, f"{title} {name} names a deleted layer")

    def test_everything_else_is_the_edges(self):                                                      # R192
        only_edge = {("switch", name) for name in ("button_capture", "left_click", "right_click", "left_trackpad_touch",
                                                   "right_trackpad_touch")}
        for key, (made, edge) in self.pairs.items():
            self.assertEqual([t for t in edge.presets if t not in PAD_KEYS], list(made.presets), key)
            for title in made.presets:
                with self.subTest(key, layer=title):
                    self.assertEqual(binds(made, title), binds(edge, title, only_edge))

    def test_the_back_buttons_type_the_modifiers_and_space(self):                                     # R181, R192
        for key, (made, _) in self.pairs.items():
            inputs = made.active("Base")["switch"]["inputs"]
            keys = {name: " ".join(actions(inputs[name]["activators"]["Full_Press"])) for name in
                    ("button_back_left", "button_back_right", "button_back_left_upper", "button_back_right_upper")}
            with self.subTest(key):
                for name, word in (("button_back_left", "SHIFT"), ("button_back_right", "SPACE"),
                                   ("button_back_left_upper", "CONTROL"), ("button_back_right_upper", "ALT")):
                    self.assertIn(word, keys[name])

    def test_the_gyro_needs_no_thumb(self):                                                           # R185, R190
        for (gyro, variant), (made, edge) in self.pairs.items():
            with self.subTest(gyro, variant=variant):
                settings = made.active("Gyro")["gyro"]["settings"]
                self.assertEqual(settings, edge.active("Gyro")["gyro"]["settings"])
                self.assertEqual(settings[convert.MASK] == "0", gyro == "always")


if __name__ == "__main__":
    unittest.main()
