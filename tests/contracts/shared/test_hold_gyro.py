"""Hold gyro (steam_layout/hold_gyro.py): always gyro plus a change to `Gyro`, and to the right pad's touch (R190).

Current layouts of all three controllers, both variants, read only. What a real Steam does with them is in
findings/2026-12-28-hold-gyro-and-names/; the simulator doesn't know which gyro a mode shift gives.

Fixture responsibility: contracts/shared. See docs/testing.md.
"""
import copy
import json
import unittest

from steam_layout import changes, controllers, convert, hold_gyro
from steam_layout.model import Layout, actions

MASK = {"gyro_ratchet_button_mask": str(hold_gyro.ANY_BUTTON), "gyro_ratchet_button_requireany_or_all": "0"}


def load(path):
    return json.loads(path.read_text(encoding="utf-8"))


def bare(data):
    data = copy.deepcopy(data)
    for key in ("title", "description", "url"):
        del data["controller_mappings"][key]
    return data


class HoldGyroTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.data = {(c.name, g, v): load(c.working_json(v, g)) for c in controllers.CONTROLLERS
                    for g in controllers.GYROS for v in controllers.VARIANTS}

    def pairs(self):
        for controller in controllers.CONTROLLERS:
            for variant in controllers.VARIANTS:
                with self.subTest(controller.name, variant=variant):
                    yield controller, *(self.data[controller.name, g, variant] for g in controllers.GYROS)

    def test_the_mask_is_the_bumpers_and_the_triggers(self):
        named = {convert.BIT_INPUTS[bit] for bit in range(64) if hold_gyro.ANY_BUTTON >> bit & 1}
        self.assertEqual(named, {("switch", "left_bumper"), ("switch", "right_bumper"),
                                 *((f"{side}_trigger", part) for side in ("left", "right") for part in ("click", "edge"))})

    def test_hold_differs_from_always_only_in_gyro_and_one_pad_command(self):
        for controller, always, hold in self.pairs():
            report = changes.diff(always, hold)
            pad = [] if controller.always_gyro else [hold_gyro.ENTRY, hold_gyro.COVER]                # the Edge has no pad
            self.assertEqual((report["added"], report["removed"], sorted(report["layers"])), ([], [], ["Gyro", *pad]))
            for title in pad:
                self.assertEqual([(r["source"], r["input"], r["what"]) for r in report["layers"][title]],
                                 [("right_trackpad", "touch", "binding")])
            rows = {(r["source"], r["input"], r["what"]) for r in report["layers"]["Gyro"]}
            shift = {("switch", touch, "input added") for touch in hold_gyro.TOUCHES} | {
                ("gyro mode shift", None, "source added")}
            self.assertEqual(rows, {("gyro", None, "settings")} | (set() if controller.always_gyro else shift))

    def test_the_tap_cover_replaces_the_entry_point(self):                                                  # A100
        for controller, always, hold in self.pairs():
            if controller.always_gyro:
                continue
            found = []
            for data in (always, hold):
                layout = Layout(data)
                touch = [layout.active(title)["right_trackpad"]["inputs"]["touch"]["activators"]
                         for title in (hold_gyro.ENTRY, hold_gyro.COVER)]
                found.append([[(words[1], layout.resolve(words[2])) for words in map(str.split, actions(entry))]
                              for entry in (touch[0]["chord"], touch[1]["release"])])
            add, entry, cover = (("add_layer", hold_gyro.COVER), ("remove_layer", hold_gyro.ENTRY), ("remove_layer", hold_gyro.COVER))
            self.assertEqual(found, [[[add], [entry, cover]], [[add, entry], [cover]]])

    def test_gyro_waits_for_a_bumper_or_a_trigger(self):
        for _, _, hold in self.pairs():
            settings = Layout(hold).active("Gyro")["gyro"]["settings"]
            self.assertEqual({key: settings.get(key) for key in MASK}, MASK)

    def test_no_thumb_on_either_stick_turns_the_gyro_off(self):
        for controller, _, hold in self.pairs():
            if controller.always_gyro:
                continue                                        # the Edge has no thumb to sense
            layout = Layout(hold)
            shifted = [gid for gid, state in layout.presets["Gyro"]["group_source_bindings"].items()
                       if state == "gyro active modeshift"]
            self.assertEqual([layout.groups[gid]["mode"] for gid in shifted], ["disabled"])
            for touch, other in hold_gyro.TOUCHES.items():      # both, or a right thumb finds a Temp Cursor's gyro off
                self.assertEqual(layout.active("Gyro")["switch"]["inputs"][touch]["activators"], {"chord": {
                    "bindings": {"binding": f"mode_shift gyro {shifted[0]}, , "},
                    "settings": {"chord_button": other, "edge_binding_invert": "1", "interruptable": "0"}}})

    def test_ibex_hold_is_made_from_ibex_always(self):
        for variant in controllers.VARIANTS:
            made = convert.readable(self.data["ibex", "always", variant])
            hold_gyro.apply(made)
            self.assertEqual(bare(json.loads(convert.dumps(made))), bare(self.data["ibex", "hold", variant]))
            with self.assertRaises(ValueError):
                hold_gyro.apply(made)                           # once only

    def test_the_first_release_with_the_new_names_changed_nothing_in_always_gyro(self):                  # R189
        for controller in controllers.CONTROLLERS:
            first = controllers.next_version(controller.last_single_set)
            for variant in controllers.VARIANTS:
                with self.subTest(controller.name, variant=variant):
                    self.assertEqual(bare(load(controller.snapshot(variant, first))),
                                     bare(load(controller.snapshot(variant, controller.last_single_set))))


if __name__ == "__main__":
    unittest.main()
