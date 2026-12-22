# DualSense Edge

The converted layouts keep the default bumper and alternative trigger
modifier patterns. The shared [Hold / Tap, then hold vocabulary](../resources/Layout%20Vocabulary.md#timed-gestures)
describes their timed paths; conversion-specific omissions below still apply.

A conversion of the Ibex layout ([ibex/](../ibex/README.md)), made by
`python3 -m tools.convert dse` and never edited by hand (R177). The rules are
R178 and R180 to R185 in the
[Layer Definition of Done §12](../resources/Layer%20Definition%20of%20Done.md#12-controllers-and-conversions).

| | |
|---|---|
| Steam's `controller_type` | `controller_ps5_edge` |
| Working layouts | `dse_single-set-default_hold-gyro_latest` and `dse_single-set-alternative_hold-gyro_latest`, JSON and VDF. Generated |
| Snapshots | `versions/dse/<version>/`, one per release |
| Version | Its own line from 1.0 |
| Gyro | Player Space. Always on in Gyro mode, where the gyro off layer still turns it off; in Base, Start or Select enables it (since 1.3) |

What the conversion changes from Ibex:

- **No stick touch.** Everything bound to a stick touch goes, and so do the
  eight stick-touch layers (`LST:` and `RST:`).
- **The grips swap.** L4 and R4 are on the front of the Edge, L5 and R5 on the
  back, so Shift and Space go on the back paddles and Ctrl and Alt on the
  front buttons.
- **One touchpad.** Both trackpads and their layers go. The whole touchpad
  takes the left pad's gestures with four `CTP:` layers: swipes into Escape,
  Enter, Tab and Backspace. A click on either half is a mode shift to the
  arrow keys while it is held (since 1.3, where 1.0 to 1.2 had two click
  layers), with nothing in the centre: no middle click or Caps Lock. Every
  click on it is a Regular Press.
- **Mute is the middle mouse button.**
- **Gyro mode has no enable button:** in `Gyro` and its modifiers the gyro is
  always on. Base takes the old Edge layouts' enable buttons, Start or Select
  (since 1.3); they are the menu buttons, so Base's gyro aims until their Fn
  layer comes in, after 200 ms, or all through a double tap and hold.

The registry entry is in [controllers.py](../steam_layout/controllers.py).
