"""The Edge's arrow keys, gyro masks and swipe are the author's own (R183, R185, A80, A82), on the working layouts.

The author made them in Steam in an Edge layout from DSE 1.2 and gave the file on 2026-12-24; DSE 1.5 is held to it
here. The conversion steps have their small-layout tests in tests/unit/test_convert_arrow_shift.py; the press
sequences are scenarios dse 1.0 E2 to E4 and E6.

Fixture responsibility: contracts/dse. See docs/testing.md and tests/test-map.csv.
"""
from tests.support.fixtures.convert import *
from tests.support.vdf import read

AUTHOR = controllers.ROOT / "findings/2026-12-24-dse-gyro-mask-and-arrow-shift/author-1.2.2.vdf"
MASK = ("gyro_ratchet_button_mask", "gyro_ratchet_button_requireany_or_all")


def shift(layout):
    """Base's half clicks and the slot they lead to: {switch: its press's settings}, the slot's state, its group."""
    slots = layout.presets["Base"]["group_source_bindings"]
    clicks, targets = {}, set()
    for name, value in layout.active("Base")["switch"]["inputs"].items():
        for _, entry in entries(value["activators"]):
            for action in actions(entry):
                if action.startswith("mode_shift center_trackpad "):
                    clicks[name] = entry.get("settings")
                    targets.add(action.split()[-1])
    (gid,) = targets
    group = layout.groups[gid]
    return clicks, slots[gid], (group["mode"], group["settings"], group["inputs"])


def masks(layout):
    return {t: tuple(layout.active(t)["gyro"]["settings"].get(key) for key in MASK) for t in layout.presets
            if layout.active(t).get("gyro", {}).get("mode") == "gyro_to_mouse"}


class AuthorsEdgeContract(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.dse_layouts = {v: Layout(convert.readable(load_json(controllers.DSE.working_json(v))))
                           for v in controllers.VARIANTS}
        cls.author = Layout(read(AUTHOR.read_text(encoding="utf-8")))

    def test_the_arrow_keys_are_the_authors_mode_shift(self):                           # R183
        wanted = shift(self.author)
        self.assertEqual((sorted(wanted[0]), wanted[1]), (["left_click", "right_click"], "center_trackpad active modeshift"))
        for variant, layout in self.dse_layouts.items():
            with self.subTest(variant):
                self.assertEqual(shift(layout), wanted)
                self.assertNotIn("click", layout.active("Base")["center_trackpad"].get("inputs", {}))
                named = {target for title in layout.presets for g in layout.active(title).values()
                         for _, _, entry in convert.activators(g) for _, target in layout.layer_ops(entry)}
                self.assertFalse(named & {convert.CLICK_ENTRY, convert.ARROWS_LAYER}, "the author's file still has them")

    def test_the_gyro_masks_are_the_authors(self):                                      # R185
        wanted = masks(self.author)
        self.assertEqual(wanted["Gyro"], ("0", None))
        self.assertEqual(masks(self.dse_layouts["default"]), wanted)
        self.assertEqual(list(masks(self.dse_layouts["alternative"]).values()), list(wanted.values()))

    def test_every_swipe_has_the_authors_sensitivity(self):                             # R183
        wanted = self.author.active("Base")["center_trackpad"]["settings"]["sensitivity"]
        for variant, layout in self.dse_layouts.items():
            self.assertEqual(layout.active("Base")["center_trackpad"]["settings"]["sensitivity"], wanted, variant)
            for title in layout.presets:
                group = layout.active(title).get("center_trackpad", {})
                if group.get("mode") == "2dscroll":
                    self.assertIn(group["settings"].get("sensitivity"), (None, wanted), (variant, title))


if __name__ == "__main__":
    unittest.main()
