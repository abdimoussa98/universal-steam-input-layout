"""Hold gyro, made from an always gyro Ibex layout (R190).

In hold gyro the gyro aims while a thumb is on a stick and any bumper or trigger is held. Steam's enable mask asks for
any of its buttons or for all of them, so it can't say that by itself. Two parts of `Gyro` say it together:

1. Its enable mask is any bumper or trigger.
2. While neither stick is touched its gyro is off. Each stick's touch has a chord on the other stick's touch, with
   Invert Activation: it runs while its own stick is let go and the other one is too, and mode-shifts the gyro to a
   disabled group. Both sticks have one, or a right thumb that lands during a Temp Cursor layer finds the gyro off.

A gyro mode shift overrides the layers above it (A93), and this one only ever turns the gyro off, where no thumb is down
to aim with.

One command moves outside `Gyro`, on the right pad's touch. `RTP: Tap Cover` replaces `RTP: Entry Point` as it lands,
instead of removing both as the thumb lifts. With both on until the lift, Steam lost the mode shift after two touches of
the pad, and a bumper or trigger alone turned the gyro on (A100).

Nothing else changes, and no layer is added.

    hold_gyro.apply(data)            # in place; the readable or the numeric form

Played on a real Steam: findings/2026-12-28-hold-gyro-and-names/. The DualSense Edge can't sense a thumb, so its hold
gyro is the mask alone (steam_layout/convert.py, `gyro_enable`).
"""
import re

from .model import Layout, actions

LAYER = "Gyro"
ANY_BUTTON = 1 << 0 | 1 << 1 | 1 << 2 | 1 << 3 | 1 << 24 | 1 << 25       # both bumpers, both triggers' click and edge
TOUCHES = {"left_stick_touch": "24", "right_stick_touch": "23"}          # each stick's touch -> the other's chord_button
OFF = "gyro active modeshift"
COMMAND = re.compile(r"controller_action (\w+_layer) (\{\{.+?\}\}|\d+) ")
ENTRY, COVER = "RTP: Entry Point", "RTP: Tap Cover"


def apply(data):
    """Turn an always gyro Ibex layout into the hold gyro one, in place. Returns the new group's ID."""
    cm, layout = data["controller_mappings"], Layout(data)
    live = layout.active(LAYER)
    if OFF in layout.presets[LAYER]["group_source_bindings"].values() or set(TOUCHES) & set(live["switch"]["inputs"]):
        raise ValueError(f"{LAYER} already has a gyro mode shift or binds a stick touch")
    live["gyro"]["settings"].update(gyro_ratchet_button_mask=str(ANY_BUTTON), gyro_ratchet_button_requireany_or_all="0")
    group = str(max(int(g["id"]) for g in cm["group"]) + 1)
    cm["group"].append({"id": group, "mode": "disabled", "name": "", "description": "", "inputs": {}, "settings": {"layer": "1"}})
    layout.presets[LAYER]["group_source_bindings"][group] = OFF
    for touch, other in TOUCHES.items():
        live["switch"]["inputs"][touch] = {"activators": {"chord": {
            "bindings": {"binding": f"mode_shift gyro {group}, , "},
            "settings": {"chord_button": other, "edge_binding_invert": "1", "interruptable": "0"}}},
            "disabled_activators": {}}
    _cover_replaces_entry(layout)
    return group


def _cover_replaces_entry(layout):
    """Move the removal of the Entry Point from the Tap Cover's touch Release to the chord that adds the Tap Cover."""
    adds = layout.active(ENTRY)["right_trackpad"]["inputs"]["touch"]["activators"]["chord"]
    ends = layout.active(COVER)["right_trackpad"]["inputs"]["touch"]["activators"]["release"]

    def commands(entry):
        return [(m[1], layout.resolve(m[2])) if (m := COMMAND.match(line)) else line for line in actions(entry)]
    if commands(adds) != [("add_layer", COVER)] or sorted(commands(ends)) != [("remove_layer", ENTRY), ("remove_layer", COVER)]:
        raise ValueError(f"{ENTRY} and {COVER} aren't added and removed as expected")
    at = commands(ends).index(("remove_layer", ENTRY))
    removal = actions(ends)[at]
    adds["bindings"]["binding"] = [*actions(adds), removal]
    ends["bindings"]["binding"] = actions(ends)[1 - at]
