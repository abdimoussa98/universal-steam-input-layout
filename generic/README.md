# Generic controllers

For controllers without a layout of their own here: 8BitDo, Flydigi, Xbox and
others. A conversion of the Ibex layout ([ibex/](../ibex/README.md)), made by
`python3 -m tools.convert generic` and never edited by hand (R177). The rule is
R192 in the [Layer Definition of Done §12](../resources/Layer%20Definition%20of%20Done.md#12-controllers-and-conversions).

**First, in Steam: Settings > Controller > Enable Steam Input for generic
controllers.** Until it is on, Steam plays no layout on a generic controller.

| | |
|---|---|
| Steam's `controller_type` | `controller_generic` |
| Working layouts | `generic_universal-layout_<always or hold>-gyro_<default or alternative>_latest`, JSON and VDF. Generated |
| Snapshots | `versions/generic/<version>/`, one per release |
| Version | Its own line from 1.0 |
| Gyro | Player Space. Always on in Gyro mode, or while a bumper or trigger is held in hold gyro; off in Base |

It is the [DualSense Edge's layout](../dse/README.md) with two differences:

- **No touchpad.** Escape and Tab are on Select and Start, Enter and Backspace on
  the two together, and the arrow keys in Menu Keys.
- **No mute button.** The middle click is R3 with L1 held (default) or L2 held
  (alternative).

What your controller lacks, it lacks here:

| Without | You miss |
|---|---|
| Back buttons | Space, Shift, Ctrl, Alt and the Windows key |
| Only two back buttons | Ctrl and Alt: the two are Shift and Space |
| A gyro | Aiming by turning the controller. The right stick still turns |

| Controller | |
|---|---|
| Flydigi Apex 5, 8BitDo Ultimate 2 | Gyro and four back buttons |
| Xbox One | Every button. It has no gyro and no back buttons |
| Switch Pro Controller | Not supported: A and B, and X and Y, trade places |

Tested on a real Steam on Linux with virtual controllers, not yet with one in
hand ([facts](../resources/Controllers.md#generic-controllers)).
