# Controllers

What is true of the four controllers the layouts are made for: Steam's names
for them, their inputs, and the gyro setting each one uses. The rules that make
one layout from another are in the
[Layer Definition of Done §12](Layer%20Definition%20of%20Done.md#12-controllers-and-conversions);
the registry the tools read is [controllers.py](../steam_layout/controllers.py).

## The four

| Directory | Controller | `controller_type` | `controller_caps` | Gyro style |
|---|---|---|---|---|
| `ibex/` | Steam Controller 2, the base layout (R177) | `controller_triton` | `1096859647` | Player Space (4) |
| `neptune/` | Steam Deck | `controller_neptune` | `23117823` | Yaw + Roll (2) |
| `dse/` | DualSense Edge | `controller_ps5_edge` | `852975615` | Player Space (4) |
| `generic/` | Any other controller | `controller_generic` | `6448500735` | Player Space (4) |

`controller_triton` and `controller_ps5_edge` are Steam's internal names, read
from the Steam client on this Mac on 2026-10-15; the author named the Steam
Controller 2's directory Ibex. Each `controller_caps` is the value Steam wrote
in its own export for that controller: the Deck's in the working layouts, the
Steam Controller 2's in the exploratory layout of
[2026-07-11](../findings/2026-07-11-layer-order-swap/FINDINGS.md), the Edge's in
the old Edge layouts in [archived/dse/](../archived/dse/).

## Inputs

The Deck layout binds ten sources: both sticks (click, edge, touch), both
trackpads (click, touch, D-pad directions), the right trackpad's scroll, both
triggers, the D-pad, the face buttons, the gyro, and in `switch` the four grips,
`button_escape`, `button_menu`, the bumpers and both trackpad touches.

| Input | Steam Controller 2 | Steam Deck | DualSense Edge |
|---|---|---|---|
| Two trackpads, click and touch | Expected yes (A72): Valve's `chord_triton.vdf` has both pads as sources | Yes | One touchpad. The whole pad is `center_trackpad`, its touch `center_trackpad_touch` (A76). Valve's PS5 templates and the old Edge layouts bind `center_trackpad` |
| Stick touch | Expected yes (A72): the exploratory layout binds it | Yes | **No** (author, 2026-10-15: touching a stick never did anything with the old Edge layouts) |
| Four grips | Expected on the back (A72) | On the back | Steam's same four names, but L4 and R4 are on the front and L5 and R5 on the back (author, 2026-10-15) |
| Mute button | — | — | `button_capture` (A75) |
| Chords | `chord_button`, as the Deck (A73) | `chord_button` for one button, a mask for several | As the Deck; a mask where there is no `chord_button` ID |

The grips' Steam names: L4 `button_back_left_upper`, L5 `button_back_left`,
R4 `button_back_right_upper`, R5 `button_back_right`.

### Generic controllers

Measured on a real Steam (Linux, offline) on 2026-12-29, with virtual pads made
after SDL's own source, not with one in hand:

- Steam's type for a Flydigi Apex 5 is `controller_generic`, and it plays no
  layout until **Enable Steam Input for generic controllers** is on. An 8BitDo
  Ultimate 2 is `controller_8bitdo`, and needs no setting.
- On both the gyro works, and so do four back buttons, under the four names above.
  Not every pad has them. No pad has a touchpad, a stick touch or a mute button.
- `controller_caps` is the Apex 5's. **Bit 22, the upper back buttons, has to be
  set:** without it, on a pad of another type, L4 and R4 do what Y and B do.
- A generic layout loaded by its name plays on the 8BitDo and on an Xbox One pad,
  which has no gyro and no back buttons. On a Switch Pro Controller A and B, and
  X and Y, trade places.
- Steam's code offers a generic layout for 8BitDo and Xbox pads in its own list,
  and not for Switch, PlayStation, Steam Deck or Steam Controller 2. Read, not tried.

### Mask bits beyond the Deck's

The [Deck's chord IDs and mask bits](Neptune%20Chorded%20Button%20Ids.md)
come from the same table in the Steam client. Three more bits matter to the
Edge; none has a `chord_button` ID:

| Mask bit | Button |
|---|---|
| 27 | Centre pad touch: the whole touchpad (A76) |
| 28 | Centre pad click |
| 29 | Mute; labelled capture only for Switch controllers (A75) |

## Gyro conversion style

A gyro group's `gyro_to_2d_conversion_style`, "3DOF to 2D Conversion Style" in
Steam's editor, says how turning the controller becomes mouse movement. The
values, read from the Steam client on this Mac on 2026-10-15:

| Value | Style | Steam's description, shortened |
|---|---|---|
| 0 | Yaw | Turn the controller around its own vertical axis |
| 1 | Roll | Lean it around its forward axis |
| 2 | Yaw + Roll | The lean and the turn added together; tilting up and down moves the mouse vertically |
| 3 | Local Space | (advanced) |
| 4 | Player Space | Yaw + Roll around the gravity axis for horizontal output, local pitch for vertical |
| 5 | World Space | All rotation around the gravity axis |
| 6 | Laser Pointer | Like a laser pointer |

The Deck is held in both hands, so turning and leaning it both aim: Yaw + Roll
(author, 2026-10-15). The other controllers use Player Space. Every layout
states its style in all eleven gyro-to-mouse groups: until Neptune 90.74 only
Base's did (4, since 90.4), and Steam's default for an unset style is not in the
client's code.
