# Ibex 1.3, Neptune 90.79, DSE 1.3: six layout fixes

**Built 2026-12-21 and 2026-12-22** on the author's word ("go ahead and build
it"; [plan](../../plans/2026-12-21-layout-fixes.md)). From the Ibex 1.2
snapshot; Neptune and the Edge are converted from Ibex 1.3 (R177). Tagged
`ibex-v1.3`, `neptune-v90.79` and `dse-v1.3` on 2026-12-22; not yet checked on
a Deck or an Edge.

The author's list, 2026-12-21:

> - in left trackpad swipe layers overrides, remove scroll effect
> - mod layers right stick sens should be default
> - raise mod layers 200ms delay to 300
> - dse should use wip gyro mask & arrow keys modeshift (remove unnecessary layer for old layer arrow keys)
> - menu buttons not overriding gyro off. only fn layers should do that
> - base gyro settings should set the deadzone to 0.18 degrees/second and have a precision zone of 0.54 degrees/second

## What changed

| # | Change | Where | How many |
|---|---|---|---|
| 1 | Swipe overrides: Momentum off (`scroll_friction` 0); Base's swipe keeps it | Ibex builder; the `window_pads` fix keeps the key | 22 layers (19 on the Edge) |
| 2 | The bumper and trigger modifiers' right stick states no sensitivity (was 75), so it is the layer's below: Base's 150 | Ibex builder | 4 of the 8 modifier layers (the four Modifier 2 layers stated none) |
| 3 | The modifiers' hold waits 300 ms (was 200) and its reset repeats at 350 (was 250). Steering's stick modifiers stay at 200 | Ibex builder (R121) | 8 chords and 8 resets |
| 4 | The Edge's arrow keys are a mode shift; `CTP: Click Entry Point` and `CTP: Arrow Keys` are gone | DSE conversion, `convert.arrow_shift` (R183) | 72 layers, 2 fewer |
| 4 | The Edge's Base gyro mask is the old Edge layouts' 20480 (Start or Select, Steam's default Any/All) | DSE conversion, `convert.base_gyro` (R185) | 1 group |
| 5 | The ten menu layers before Fn have no gyro group, so they no longer turn the gyro off | Ibex builder (R142) | 10 layers |
| 6 | Base's gyro: speed deadzone 18 (0.18 °/s, was 0) and precision speed 54 (0.54 °/s, was 3 °/s) | Ibex builder | 1 group |

The ten menu layers in part 5: both Entry Points, both Double Taps, `Menu
Left: Escape`, `Menu Right: Tab`, both Double Tap Covers and both `Stateful |`
Entry Points. The Fn layers, the two-button menu windows, the Transition
Sets, `Gamepad` and `Gyro Off Ramp Up` keep theirs.

### How the two unknown values were found

The author said to "look online for examples". Neither value is in Valve's
documentation; both come from the Steam client and from community layouts
Steam had downloaded:

- **Momentum** is Momentum2DScroll in the configurator's settings table
  (`steamui/chunk~5ad53110ba.js`, key 57), stored as `scroll_friction`, with 0
  as Off. Its neighbours are `scroll_type` and `scroll_invert`. A79 records it
  until a swipe on the Deck shows it.
- **The gyro speeds** are stored in hundredths of °/s: the table shows
  GyroPrecisionSpeed from 0 to 15 °/s and GyroSpeedDeadzone from 0 to 1 °/s,
  and the community layouts store values like 300 for 3 °/s. So 0.18 is 18 and
  0.54 is 54.

### Part 3: the reset moves with the delay

The first build changed only the delay. Every hold has a reset beside it, a
repeating remove of the same layer at the delay plus 50 ms (R120, R121). Left
at 250 ms, the reset restarted the 300 ms delay before it ended, so the cursor
gyro never came: the simulator showed it, and the scenarios failed. The
builder now moves each reset to 350 ms and asserts that there is one for each
chord. R121's 200 ms ceiling (author, 2026-10-04) is amended for these eight.

A consequence of the longer hold: rocking the bumpers (both held, one let go
and pressed again) inside 300 ms is now two quick taps, which toggle the gyro
twice and scroll once. On 90.78 that happened inside 200 ms. The rocking
mechanism itself is unchanged; scenario 90.12 C5 now rocks at 300 ms.

### Part 4: the arrow-key mode shift

Base's whole-pad mode-shift slot becomes `CTP: Arrow Keys`'s arrow D-pad, the
same four arrow presses and a 23000 deadzone, so a click in the centre gives
nothing. Both pad-half click switches, `left_trackpad_click` and
`right_trackpad_click`, bind `mode_shift center_trackpad` to it with a High
bump (haptic 3). Every add of `CTP: Click Entry Point` is stripped, so both
click layers are unreachable, and R178 (f) deletes them with every command
naming them. That is why the Edge's change report also shows removes leaving
the ramp layers, `Menu Keys`, `Gamepad`, the Fn layers and the combo Entry
Points. The key layers' click still removes the key layer.

Three differences from the click layers, all for the Edge check below:

- **Letting go of the click with the thumb still on the ring.** The shift ends
  with the click, and the old click layers stayed until the thumb lifted. So a
  thumb still at the edge is under Base's swipe again, and the simulator fires
  it: the swipe's key types. Scenario E2 lets the direction go first, as
  `let_go_pad` always has.
- **A click inside a key layer.** If the pad's click arrives before the half's
  switch, the key layer's removal shows Base's swipe before the shift is held.
  The simulator can't press the two at once and loops. Scenario E4 presses the
  switch first. On the device the two come from one click.
- **A click during the turn assist.** The ramp layers bind the pad's click,
  which ends the ramp, and the right stick, still out, brings it straight back
  (R114). The direction then falls through the ramp layers, which bind only
  the click, to Base's shifted pad, and the arrow types (scenario ibex 1.3
  D4). On the device that rests on A81 as well as A80: whether Base's shift
  counts as a change of mode, which would block the direction (A2). The old
  click layers kept the ramp off until the thumb lifted.

### Parts 4 and 5 together on the Edge: Base's gyro and the menu buttons

The old Edge layouts' mask makes Start and Select Base's gyro buttons. Those
are the menu buttons, and since part 5 only the Fn layers and the layers after
them turn the gyro off. So in Base the gyro aims while a menu button is held
and no Fn layer is up. The simulator shows it:

- **A hold:** the Entry Point leaves the gyro on, and after 200 ms the Fn
  layer turns it off. The gyro aims for the first 200 ms.
- **A double tap and hold:** the second press's layer (`Menu Left: Escape`,
  `Menu Right: Tab`) brings no Fn layer, so the gyro aims for as long as the
  button is held (scenario ibex 1.3 D1). Until 1.2 that layer turned it off.
- **Both buttons:** the second one's press brings Fn in at once, and the gyro
  aims again when `Menu Keys` comes in, 200 ms later, while both are held.

In `Gyro` it is always on (R185), as before. The plan didn't name this; it is
the two decisions as built, for the author to confirm.

The simulator now models mode shifts in the action set (`_mode_shifts` no
longer skips Base). The only other ones, Base's pad-touch shifts of the D-pad
and face buttons, bind Base's own keys.

## Checks

- **Pre-flight and IDs:** layer order, preset blocks and IDs OK; no duplicate
  titles; 0 unresolved tokens in all six layouts. VDFs exported and verified.
- **Removes and adds** unchanged: default 2973 and 477, alternative 3031 and
  477. The fix pipeline changes nothing after the builder.
- **Change reports:** `*-changes.txt` here, each against the previous release
  (Ibex 1.2, Neptune 90.78, DSE 1.2). Each change is one listed above.
- **Build audit [R150]:** clean on all six layouts.
- **Scenario coverage (R165), against the previous release:** every layer
  that changed since Neptune 90.78 and DSE 1.2 is on the stack in a scenario
  on that controller. The Edge had nine that no Edge scenario reached (the
  menu windows and second-press layers, `R1: Double Tap`, `Menu Keys`,
  `Turning Ramp Up 1`); scenarios ibex 1.3 D1 to D4 were added for them in
  review. The runner's own check compares with the newest snapshot, which is
  1.3 itself once saved, so it couldn't see them.
- **Scenarios:** 470, all pass (25 expected failures);
  [unverified-assumptions.txt](unverified-assumptions.txt).
- **Full suite:** 1,500 tests, none failing (25 expected failures), with the
  runner's scenario evidence and R165 check validated.

## Records and tests

- **Rules:** R121 (the modifiers' 300/350), R142 (only the Fn layers and
  after turn the gyro off), R172 (Momentum off, rests on A79), R183 (the arrow
  keys are a mode shift, rests on A80 and A81; the whole pad's layers table marks the
  two click layers until DSE 1.2), R185 (Base's mask on the Edge).
- **Assumptions:** A79 (Momentum's key) and A80 (a pad-half click switch
  mode-shifts the whole pad), and A81 (Base's shift is no change of mode for
  inheritance: the arrow during the turn assist, D4), all unverified.
- **Tests:** `tests/contracts/ibex/test_layout_fixes_1_3.py` on all three
  controllers; `tests/contracts/dse/test_arrow_shift.py`;
  `tests/unit/test_convert_arrow_shift.py`; scenarios
  `tests/scenarios/ibex/test_scenarios_ibex_1_3.py` (H1, H2, G1, G2, and D1
  to D4 on the Edge) and the Edge's E2 to E4, rewritten for the mode shift; E2
  also runs from `Gyro`, `Steering` and `Cursor Gyro`. The scenarios that assumed
  the 200 ms modifier hold (90.12 C5, 90.26 H1 H2 H4 D1 D2, 90.30 T1, 90.47 H1,
  90.48 H1, TC1, TR11) take 300 ms, and 90.21 C7 expects the gyro on under the
  Entry Point. The contracts that held the old values follow: the cursor's
  300/350 timer (`test_neptune_cursor`), the rocking walk at 300 ms
  (`test_simulator`), and Base's gyro as July's but for the two new speeds
  (`test_neptune_gyro`, `test_menu_base_chords`).

## On the devices

- **Deck, 90.79:** tap L1 and swipe the left pad quickly inside `L1: Double
  Tap`: one Escape (A79). Let go of a bumper after a quarter of a second: a
  tap; hold it past a third of a second: the cursor gyro. With a bumper held
  the right stick turns at full speed. In `Gyro`, hold Select: the gyro aims
  until Fn comes in (200 ms) and stops after. Rock the bumpers slowly (each
  step past 300 ms): no scroll. Gyro feel at the new deadzone and precision
  speed.
- **Edge, DSE 1.3 (A80):** click each side of the ring: that arrow and one
  High bump; click in the centre: nothing; click the left half and the right
  half. Swipe left (Escape), then click: the key layer ends and Left Arrow
  types. Let go of a click with the thumb still at the ring: does the swipe's
  key type? Push the right stick to turn and click the pad at the left edge:
  Left Arrow, and the turn goes on (A81). In Base, hold Start or Select: the
  gyro aims until Fn comes in (200 ms), then stops; double tap and hold
  Select: the gyro aims while it is held. In `Gyro`, the gyro aims with
  nothing held.
