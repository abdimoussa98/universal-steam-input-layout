"""Protect reference tuning and deliberate gyro inheritance exceptions.

These compare saved source settings, not Steam's runtime property resolution.
"""
import unittest

from steam_layout.controllers import without_gyro_style
from tests.support.neptune import CURSOR_PROFILE, owners, load_layouts
from tests.support.sources import ROOT, load_json


REFERENCE = ROOT / "findings/2026-07-11-layer-order-swap/MOST_RECENT_LAYOUT.post-fix.json"
# The right stick's sensitivity and vertical scale since 90.45 (author, 2026-10-10). Every other setting is the
# reference's. tests/test_steering_entry_quiet_drivers.py states the same three.
RIGHT_STICK_90_45 = {"Base": {"sensitivity": "150"},
                     "Turning Ramp Up 0": {"sensitivity": "200", "sensitivity_vert_scale": "75"},
                     "Turning Ramp Up 1": {"sensitivity": "250", "sensitivity_vert_scale": "60"}}
# What the author set in Base's gyro since the reference. Every other gyro setting is the reference's.
BASE_GYRO = {"gyro_speed_deadzone": "0", "gyro_precision_speed": "300",  # Ibex 1.4: 3 deg/s, in hundredths; 1.3 had 18, 54
             "gyro_natural_sensitivity": "466", "flickstick_rotation_sensitivity": "2479"}  # Ibex 1.6; was 300 x 3853


def active_sources(layout, title):
    return {state.removesuffix(" active"): layout["groups"][gid]
            for gid, state in layout["presets"][title]["group_source_bindings"].items()
            if state.endswith(" active")}


class NeptuneGyroTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.layouts = load_layouts()
        # The archived snapshot is already in title form. Only source settings
        # are needed here, so its duplicate DEPRECATED layer titles are irrelevant.
        cm = load_json(REFERENCE)["controller_mappings"]
        names = {key: value["title"] for key, value in {**cm["actions"], **cm["action_layers"]}.items()}
        cls.reference = {
            "groups": {group["id"]: group for group in cm["group"]},
            "presets": {names[preset["name"]]: preset for preset in cm["preset"]},
        }

    def test_base_and_ramp_tuning_match_reference_without_replacing_modifier_edges(self):
        reference_sources = (("Base", "gyro"), ("Base", "right_joystick"),
                             ("Turning Ramp Up 0", "right_joystick"),
                             ("Turning Ramp Up 1", "right_joystick"),
                             ("Gyro Off Ramp Up", "right_joystick"))
        for variant, layout in self.layouts.items():
            for title, source in reference_sources:
                with self.subTest(variant=variant, layer=title, source=source):
                    actual = active_sources(layout, title)[source]
                    reference = active_sources(self.reference, title)[source]
                    self.assertEqual(actual["mode"], reference["mode"])
                    changed = RIGHT_STICK_90_45.get(title, {}) if source == "right_joystick" else BASE_GYRO
                    # The gyro style is each controller's own since 90.75 (R179); test_controllers checks it.
                    self.assertEqual(without_gyro_style(actual["settings"]),
                                     without_gyro_style({**reference["settings"], **changed}))
            for _, _, owner, _, _ in owners(variant):
                for title in (owner, "Gyro | " + owner):
                    with self.subTest(variant=variant, layer=title):
                        sources = active_sources(layout, title)
                        # No outer ring radius since 90.31: 7209 and 4915 were below what the editor can set (R173).
                        # Half of Base's outside Gyro (author, 2026-12-26); from 90.79 to 90.82 neither stated one.
                        half = {} if title.startswith("Gyro | ") else {"sensitivity": "75"}
                        self.assertEqual(sources["right_joystick"]["settings"], {
                            "layer": "1", "edge_binding_invert": "0", **half})
                        self.assertEqual(sources["joystick"]["settings"], {
                            "layer": "1", "edge_binding_invert": "0"})

    def test_gyro_sources_only_override_owned_properties_or_explicitly_disable(self):
        # R142 since 90.79 (author, 2026-12-21: "only fn layers should do that"): the Fn layers and the layers after
        # them turn the gyro off; the Entry Points, the tap windows and their covers have no gyro group of their own.
        disabled = {"Gyro Off Ramp Up", "Transition Set 0", "Transition Set 1", "Transition Set 2", "Gamepad"}
        disabled |= {"Menu " + side + ": Fn Layer" for side in ("Left", "Right")}
        # The chorded menu chains (90.25) copy the window, the second-press layer and the cover, gyro included.
        # The second menu button's press brings the first one's Fn layer in under them: they keep the gyro off (R142).
        disabled |= {f"Menu {sides}: {part}" for sides, key in (("Left!Right", "Enter"), ("Right!Left", "Backspace"))
                     for part in ("Double Tap", key, "Double Tap Cover")}
        # The Stateful Entry Points (90.21) leave the gyro to the layer under them since 90.79, as the others do.
        # Their own Fn layers (90.28) are copies of the Fn layers, gyro included.
        disabled |= {f'Stateful | Menu {side}: Fn Layer' for side in ('Left', 'Right')}
        gyro_activation = {"layer": "1", "gyro_ratchet_button_mask": "211109453758464",
                           "gyro_ratchet_button_requireany_or_all": "0"}
        for variant, layout in self.layouts.items():
            # Base's deadzone, precision speed, RWS and dots are the author's; the rest is July's.
            expected = {"Base": ("gyro_to_mouse", {**active_sources(self.reference, "Base")["gyro"]["settings"],
                                                   **BASE_GYRO})}
            expected.update({title: ("disabled", {"layer": "1"}) for title in disabled})
            expected.update({title: ("gyro_to_mouse", gyro_activation)
                             for title in layout["presets"] if title == "Gyro" or title.startswith("Gyro | ")})
            for prefix, mask in (("LST", "70368744177664"), ("RST", "140737488355328")):
                expected[prefix + ": Temporary Gyro"] = (
                    "gyro_to_mouse", {"layer": "1", "gyro_ratchet_button_mask": mask})
            for button, *_ in owners(variant):
                expected[button + ": Temp Cursor Gyro"] = ("gyro_to_mouse", {"layer": "1", **CURSOR_PROFILE})
            # The stateful layer (90.21) states the same response and no gate: Gyro is always under it.
            expected["Cursor Gyro"] = ("gyro_to_mouse", {**CURSOR_PROFILE, "layer": "1"})

            actual = {title: sources["gyro"] for title in layout["presets"]
                      if "gyro" in (sources := active_sources(layout, title))}
            with self.subTest(variant=variant):
                self.assertEqual(set(actual), set(expected))
            for title, (mode, settings) in expected.items():
                with self.subTest(variant=variant, layer=title):
                    self.assertEqual(actual[title]["mode"], mode)
                    self.assertEqual(without_gyro_style(actual[title]["settings"]), without_gyro_style(settings))
                    self.assertFalse(actual[title].get("inputs"))


if __name__ == "__main__":
    unittest.main()
