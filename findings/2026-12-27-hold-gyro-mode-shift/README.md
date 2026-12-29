# What a gyro mode shift does on a real Steam (hold gyro trials)

Trials for a hold gyro variant (author, 2026-12-27): the gyro runs while any
bumper or trigger is held and a thumb rests on a stick or pushes one, with no new
layer. **Nothing here is in a layout.** They were throwaway copies of Ibex 1.8.
What they showed about Steam is A90 to A96 in
[Steam Behaviour Assumptions](../../resources/Steam%20Behaviour%20Assumptions.md).

How it was tested: a virtual Steam Controller 2 with a moving gyro, Steam for Linux
in a virtual machine, no game, and every mouse move and key that Steam sent
recorded. Neptune's copies were built and not played. No Edge was played.

## What Steam does

**A90: a normal gyro of None loses the shift.** `Gyro`'s triggers held the shift.

| What came on while L2 was held | Normal gyro waits | Normal gyro None |
|---|---|---|
| Nothing (thumb first, then L2) | on | on |
| The thumb, after L2 | on | **off** |
| A second thumb | on | **off** |
| A finger on the right pad | on | **off** |
| L1 tapped | on | **off** |
| Select tapped | on | **off** |
| L1 held (`Gyro`'s modifier has a gyro of its own) | on | on |

The columns were the same with the shifted gyro stored in Base or in `Gyro`. With
the normal gyro waiting it also made no difference to these which of the two held
the shift, but held by Base it ran with the gyro toggled off as well.

**A91: one release ends it for both.** With a thumb down, L2 held and then R2:

| | L2 let go | R2 let go |
|---|---|---|
| One shifted gyro, both triggers | off | off |
| The same, the calls repeating | flickers, about half the movement | the same |
| A `remove_layer` of a layer that isn't on, on each trigger's Release | on, no gap | on, no gap |

Pressing the second trigger never ended it. The author's earlier version had the
stick touches hold the shift, to a gyro that waits for a bumper or trigger. It was
built again and works, and either thumb can be lifted: a stick touch's Release
removes layers. It can't see a push that isn't sensed as a touch.

**A92: two shifted groups in one layer clash.** One group per trigger, both alike
and both in Base: no gyro with one trigger held, in 13 cases that work with one
group. In one test it came on when a second button was pressed.

**A93: the shift overrides the layers above.** With a trigger and a thumb the gyro
ran in `Gamepad` and while Select was held, where the layers set it to None. An
empty binding on both triggers in those layers stopped it.

**A94: a stick's edge can hold the shift.** So a push counts as a thumb with no layer added: a
Soft Press on the edge, on at 6000. On the left stick 0.3 of the way out gave nothing
and 0.45 did, which is where its D-pad deadzone ends.

**A95: another activator on the same input ends it.** `Gyro`'s left edge held the shift
beside Base's slot for a walk key, an inverted Soft Press that ends at 26610:

| Pushed out, with L2 | 0.45 | 0.6 | 0.75 | 0.85 | 1.0 |
|---|---|---|---|---|---|
| The walk slot beside the shift | on | on | on | **off** | **off** |
| The shift alone | on | on | on | on | on |

**A96: where the shifted gyro is stored matters to a held click.** Stored in Base, the
alternative layout's fire bumper let go early when a layer came on (5 of 5 builds).
Stored in `Gyro`, it held on.

## Also seen

- When a touched stick is pushed and springs back, the end of the push ends the shift that
  the touch still holds. A cleanup on the edge's Release, a second shifted gyro for the
  pushes and ten arrangements of the edge didn't change that. Covering the edge while the
  thumb is sensed does.
- An edge with an inverted Soft Press beside a Release never sent the Release.

## The design

The gyro runs while a stick is **touched** and any bumper or trigger is held. A push without a
sensed thumb doesn't count (author, 2026-12-28). No layer is added (90 before and after), no
layer command, and nothing on a stick's edge, a bumper or a trigger. Every cleanup is 1.8's.

| Where | What |
|---|---|
| `Gyro`, the stick touches | Hold the shift to a second gyro, stored in `Gyro` (A96), that waits for any bumper or trigger |
| `Gyro`, its own gyro | Waits for a stick touch. In `Gyro` a touch always brings the shift, so this only shows in a layer above that blocks the shift |
| The four `Gyro` modifiers | Their own gyro waits for a stick touch, not a touch or a push |
| 19 layers: `Cursor Gyro`, `Gamepad`, the temporary gyros and cursors, and those that turn the gyro off | Bind the two touches to nothing, so the shift doesn't reach over them (A93) |

`Cursor Gyro` keeps 1.8's gyro settings and names no thumb. With `Gyro` on it inherits the stick
touch from it; with `Gyro` toggled off it inherits Base's, which stays quiet.

### Designs that were dropped

- **The triggers hold the shift**, each with a `remove_layer` on its Release (A91). It puts layer
  commands under an Always On window, which R140 doesn't allow (author, 2026-12-27).
- **A push counts as a thumb** (A94), with the edges in `Gyro` holding the shift and the touch
  helpers taking their own stick's edge. Both sticks pushed unsensed and one returned ended the
  gyro, a left push counted from about where W starts, and a touch sensed for 80 ms left a gap of
  0.2 s (author, 2026-12-28).
- **`Cursor Gyro` names the thumb itself.** With `Gyro` toggled off inside it the gyro then ran,
  where 1.8 is quiet. The author saw it; the audits passed it.

### Against the rules

Budget, Window and Cleanup are clean on Ibex and Neptune, both layouts, with no exception. Flow
asks for one, which the author accepted (2026-12-28): R139 for the two stick touches on 51 layers,
which come from `Gyro` or from Base depending on the stack.

Nine tests of this repo's suite fail on it. One fails without it too on the machine used (its Node
version). One reads the exceptions register as stale and seven state 1.8's exact gyro settings,
bindings or conversions; they were read, not updated.

### On a real Steam

| Check | Result |
|---|---|
| Layers coming and going under a held trigger, the toggle changed under it, twice each | 29 of 29 |
| Random touches, pushes, pads and buttons, both layouts | 144 of 144 |
| `Cursor Gyro` with `Gyro` toggled off, both layouts | quiet in 16 of 16 |
| An unsensed push with each kind of button, in `Gyro` and `Cursor Gyro`, both layouts | no gyro in any |
| Temporary gyro, Temp Cursor and the right stick's ramp, against 1.8 | the same |
| A key or click held while layers come and go, against 1.8 (before the modifiers' change) | the same in each layout |
| Random play checked by the harness, 122 plays | one finding, the same on 1.8: a stick that jumps from untouched to its edge in one step, together with a menu button, gets past the menu stick guard. No thumb does that |

Neptune's copies were built and pass the audits. They were not played, and no Edge was: it has no
stick touch, so only its gyro's buttons would change.
