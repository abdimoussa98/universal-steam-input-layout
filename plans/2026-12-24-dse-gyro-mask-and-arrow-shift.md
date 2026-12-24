# Plan: the Edge's gyro mask and arrow keys, from the author's 1.2.2 (DSE 1.5)

**Status, 2026-12-24:** built as DSE 1.5
([record](../findings/2026-12-24-dse-gyro-mask-and-arrow-shift/README.md)), the
first release through [the UI's own plan](2026-12-24-layout-releases-reach-the-ui.md).

The author, 2026-12-24: the gyro mask and the mode shift of DSE 1.3 were not
done correctly; base them on `single-set-default :: always-gyro :: 1.2.2`, an
Edge layout the author edited in Steam from DSE 1.2, and keep out the
unnecessary layers it still has.

**In short:** 1.4 has two faults, both from the Edge's conversion rules. The
arrow keys are bound to switch names no layout Steam has uses, and `Gyro` has
no mask of its own, so it takes Base's. DSE 1.5 copies 1.2.2's three edits,
gives Base its 1.2 mask back, and keeps everything else of 1.4.

Read from the default layout's snapshots 1.2 and 1.4 and the 1.2.2 file. No
Edge was used: "doesn't work" below is what the files say, for the author to
confirm.

## What the author changed in 1.2.2

Steam rewrites a layout when it saves it, so most of the raw difference from
1.2 is not an edit. With that taken out, three edits matter: the arrow keys,
`Gyro`'s mask and the swipe's sensitivity. Base's mask is in the table because
1.3 changed it and 1.2.2 didn't:

| | DSE 1.2 | The author's 1.2.2 | DSE 1.4 |
|---|---|---|---|
| Arrow keys: the switches | none (two layers) | `left_click`, `right_click` | `left_trackpad_click`, `right_trackpad_click` |
| Arrow keys: the pad's slot | empty | `active modeshift` | `inactive modeshift` |
| Arrow keys: the click | High bump | no bump, not interruptible | High bump, interruptible |
| Arrow keys: the D-pad | ring at 23000 | Steam's default deadzone | 23000 deadzone, ring inverted |
| `Gyro`'s mask | not stated | **0**: no button needed | not stated |
| Base's gyro mask | Start, Select and both sticks pushed, All | the same | **Start or Select** |
| Base's swipe sensitivity | 50 | **550** | 50 |

The layers to keep out: 1.2.2 still has `CTP: Click Entry Point`
and `CTP: Arrow Keys`. Base no longer adds them, but the three turn-assist
layers still do. 1.4 deleted both, and that stays.

## What is wrong in 1.4

**1. The arrow keys.** On this Mac, no layout file of Steam's has a
`left_trackpad_click` or `right_trackpad_click` switch. `left_click` and
`right_click` are the names, and every one found on an Edge holds a mode shift.
All 26 such clicks that shift the whole pad to a filled D-pad, in Steam's
DualSense and Edge files, target one marked `active modeshift`. So on 1.4 a click most likely
gives nothing, since Base's old click bind went too.

**2. `Gyro` is not always on.** R185 took the mask off, meaning "no button
needed". Steam reads a setting a layer doesn't state as the one below it. The
author's save shows it: of the settings our layers stated, Steam dropped all 78
that equal Base's and kept all 81 that differ, in groups of the same mode. So:

- on 1.2, `Gyro` needed Start, Select and both sticks at once: never on;
- on 1.4, `Gyro` needs Start or Select, and those bring in Fn after 200 ms,
  which turns the gyro off.

**3. Base's mask.** 1.3 changed it to Start or Select, so holding a menu button
in Base aims the gyro for a moment. 1.2.2 keeps the 1.2 mask, which in practice
never aims.

**Why the tests passed:** the scenarios' `gyro_aims` reads a missing mask as
"always on", and the simulator presses whatever switch name the layout uses.

## The changes

All in `steam_layout/convert.py` and `controllers.py`, for both variants.
Ibex and Neptune don't change: their `Gyro` states its mask.

1. **Arrow keys (R183).** `HALF_CLICKS` becomes `left_click` and
   `right_click`. Each binds the mode shift with `interruptable` 0 and no bump.
   The slot becomes `center_trackpad active modeshift`, a D-pad whose only
   setting is `layout` 0, with the same four arrows. A click near the centre
   can now give an arrow, as in 1.2.2; 1.4 meant it to give nothing.
2. **`Gyro` (R185).** Its mask is an explicit 0, and its Any/All goes. Its four
   modifiers and `Cursor Gyro` state none, as in 1.2.2: they sit on `Gyro` and
   take its 0.
3. **Base's gyro (R185).** `base_gyro_mask` and `base_gyro` go, so Base has the
   mask it had until 1.2.
4. **Swipes (R183).** Base's whole-pad swipe has sensitivity 550, and the 19
   window and menu swipes state none, so they follow it. Edge only.

**Kept from 1.4:** both click layers gone (72 layers), Momentum off in the
window swipes, the modifiers' 300 ms hold, the right stick's full speed under a
modifier, only Fn turning the gyro off, and Base's precision speed. No layer
command is added or removed (default: 1,722 removes and 376 adds before and
after).

## Tests and records

- **Against the author's file:** copy 1.2.2 to
  `findings/2026-12-24-dse-gyro-mask-and-arrow-shift/`. A contract test holds
  DSE 1.5's half clicks, arrow D-pad, slot state, gyro masks and swipe
  sensitivity to it, in both variants.
- **`gyro_aims`** takes a missing mask from the layer below, down to Base. Run
  it on 1.4 first: the `Gyro` scenario must fail there.
- **A check on switch names:** every switch input a layout binds is one Steam's
  own files use, so a name like `left_trackpad_click` fails the build.
- **Scenarios:** E2 to E4 and ibex 1.3 D4 take the new names. E3 (a click in
  the centre) still expects nothing, for a thumb at dead centre. D1 expects no
  gyro in Base with a menu button held.
- **Records:** R183 and R185 reworded; A80's switch names; a new assumption for
  "a layer's missing setting is the one below it"; the `active modeshift` row
  in `resources/Steam Input JSON Structure.md`; `dse/README.md`; and the 1.3
  "Confirm" item in `todos.md`, which this answers.
- **A mask of 0 means no button needed.** `chord_condition` in
  `steam_layout/flow_model.py` reads it as never met, and the UI follows it. Both
  change with this build, and the UI compiler's special case for a `Gyro` layer
  with no mask goes.
- **UI:** `overlay/src/demo/analog.rs` presses the two old switches by name, and
  `overlay/src/playground/names.rs` and `tools/demo_labels.py` name them.

## Build and release

1. Change the rules and tests, run `python3 -m tools.convert dse` (1.5, from
   Ibex 1.4), and read the change report against 1.4: only the changes above.
2. Build audit, scenarios and the full suite in parallel shards.
3. Export, snapshot, CHANGELOG section `## dse 1.5`, commit, tag `dse-v1.5`,
   push.

## On the Edge

1. Click each side of the pad, on both halves: that arrow. Click dead centre:
   nothing.
2. Turn `Gyro` on: it aims with nothing held, and still does with L1 or R1 held.
3. In Base, hold Start, then Select: no gyro.
4. Swipe in Base and in a window: the feel of 1.2.2.
5. Push the right stick to turn and click the pad's left side: Left Arrow
   (A81). 1.2.2 can't confirm this one: there the old layers answer.
