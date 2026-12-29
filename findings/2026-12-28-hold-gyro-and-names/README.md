# Hold gyro, and new names (Ibex 1.9, Neptune 90.85, DSE 1.10)

The author asked for a hold gyro layout beside always gyro on every controller, with no
new layer, and for better names than "single set" (2026-12-28). `build_candidate.py`
writes Ibex's four layouts from 1.8. The rules are R189 (names) and R190 (hold gyro).

## What hold gyro is

The gyro aims while a thumb is on a stick **and** any bumper or trigger is held. Steam's
enable mask asks for any of its buttons or for all of them, so `Gyro` says it in two parts:

| Change, all in `Gyro` | Count |
|---|---|
| Enable mask: any bumper or trigger | 1 |
| While neither stick is touched, a mode shift to a gyro that is off, held by each stick's touch | 2 bindings, 1 group |

One command on the right pad's touch moves too, because of what Steam does with the mode
shift ([below](#the-right-pads-two-layers)). The Edge can't sense a thumb and has the mask
alone. Everything else is always gyro's, and always gyro is 1.8 with a new title and
description.

## What was tried first, and why it isn't used

Up to 2026-12-28 the plan was the other way round: a thumb shifted the gyro *on*. A gyro
mode shift overrides the layers above it (A93), so that gyro ran in layers that turn it
off, and 19 layers got two empty bindings each to stop it. The author asked for a test
of whether they were needed.

| Layers | Without empty bindings |
|---|---|
| `Gamepad`, `Transition Set 0/1/2`, the four Fn layers (8) | the gyro ran, whichever came first |
| Menu double taps, their covers, `Enter`, `Backspace` (6) | the gyro ran when the thumb landed after the layer |
| `Cursor Gyro`, the Temp Cursors (3) | no difference seen in fast turns; slow ones weren't tried |
| The temporary gyros (2) | not tried |

So that design needed at least 14. The one in use shifts the gyro *off*, and only while
no thumb is down to aim with, so it does no harm where it reaches. It needs none.

With the chord on the left stick's touch alone, a right thumb that landed during a Temp
Cursor found the gyro off. Both sticks have it for that reason.

## What a real Steam did

A virtual Steam Controller 2 with a moving gyro, Steam for Linux in a virtual machine,
no game, every mouse move and key recorded. Both variants unless it says otherwise; the
outputs are in [played/](played/).

| Test | Result |
|---|---|
| 22 ways for thumbs and buttons to land and lift, default only (`two-inv`) | all as wanted |
| Every layer with a gyro of its own or none, four orders, either thumb, beside 1.8 (`two-need`) | the same as 1.8 in 84 rows of each variant |
| `Cursor Gyro` in slow and fast turns, `Gyro` on and off (`two-cursor`) | 1.8's feel, and only with a thumb and a button |
| Temp Cursors and temporary gyros, slow and fast (`two-feel`) | the same as 1.8 |
| 153 random sequences each (`two-fuzz`) | none wrong |
| Keys held while layers come and go (`two-held`) | the same as 1.8 |
| The right stick at its edge, default only (`two-rim`) | the same as 1.8 but for the button |

In `two-need` the two rows for the stateful Fn layers entered from `Gamepad` say nothing
about those layers: the key that marks a layer as on wasn't seen (`?`). The rows entered
from `Cursor Gyro` and `Steering` cover them. The builds there carried a marker key; the
gyro was the same.

**Not played:** Neptune's and the Edge's layouts, and anything with a controller in hand.

## The right pad's two layers

Random play found it late: touch the right pad twice, hold a bumper or trigger with no
thumb on a stick, and the gyro ran. Steam had lost the mode shift that keeps it off (A100).
It takes two touches of about 160 ms or longer, so that `RTP: Tap Cover` comes on over
`RTP: Entry Point` each time and its Release removes both.

| Build | Button sequences wrong, default | Alternative |
|---|---|---|
| Both removed as the thumb lifts, as in always gyro | 18 of 456 | 18 of 101 |
| **The Tap Cover replaces the Entry Point as it lands** | **0 of 101** | **0 of 101** |
| The same, and the late removal kept | 18 of 18 replayed | not tried |

The 101 are those of the 456 that touch a pad; all 18 are among them.

Nothing inside `Gyro` helped: another order of the removals, one Release for each, a chord
that can be interrupted, a disabled group per stick, the chord on one stick only.

With the command moved, 217 and 220 random sequences had none wrong, the pad's clicks,
swipes and circular scroll were the same as before, and the flick still glides
([record](../2026-12-28-trackball-glide/README.md)). Always gyro has no mode shift to lose
and keeps its order. The sweeps are in `played/pad-fix.txt` and `played/pad-before-default.txt`.

The tests above were played before this change, on layouts without it.

## Names

Files: `<controller>_universal-layout_<always|hold>-gyro_<default|alternative>_latest`.
In Steam: `Universal Layout :: Hold Gyro :: Default :: 1.9`. Released snapshots keep the
names they had; `steam_layout/controllers.py` knows both.
