# Plan: six layout fixes (Ibex 1.3, Neptune 90.79, DSE 1.3)

**Status, 2026-12-22:** built and installed as Ibex 1.3, Neptune 90.79 and DSE
1.3, and tagged; the record is
[findings/2026-12-21-layout-fixes/](../findings/2026-12-21-layout-fixes/README.md).
Two things differ from the plan below: part 3 also moves each hold's reset to
350 ms (R121, delay plus 50: left at 250 it restarts the delay and the hold
never lands), and part 5 amends R142 instead of adding R186. Every decision is
settled (see [Decisions](#decisions)), and the two file values that were
unknown are found (parts 1 and 6). Read from the working layouts Ibex 1.2,
Neptune 90.78 and DSE 1.2.

The author's list, 2026-12-21:

> - in left trackpad swipe layers overrides, remove scroll effect
> - mod layers right stick sens should be default
> - raise mod layers 200ms delay to 300
> - dse should use wip gyro mask & arrow keys modeshift (remove unnecessary layer for old layer arrow keys)
> - menu buttons not overriding gyro off. only fn layers should do that
> - base gyro settings should set the deadzone to 0.18 degrees/second and have a precision zone of 0.54 degrees/second

Parts 1, 2, 3, 5 and 6 change Ibex, and Neptune and the Edge get them by
conversion (R177). Part 4 is for the Edge alone, so it is new conversion rules
in `steam_layout/convert.py` (R183 and R185 change), never an edit of `dse/`.

## Terms

- **Swipe override:** a layer's left pad group that copies Base's swipe group
  (Directional Swipe, `2dscroll`, sensitivity 50) but types Escape, Enter, Tab
  and Backspace directly instead of adding the key layers. It is R172's "known
  replacement". 22 layers a layout have one (part 1).
- **Momentum:** the Directional Swipe setting the Steam editor shows as
  **Scroll Wheel Mode**. On: "Swipes will have momentum and fire multiple
  times". Off: "Swipe commands will fire a single time". In the file it is
  `scroll_friction`, 0 for Off. This is the scroll effect.
- **Mod layers:** the four bumper modifiers `L1: Modifier 0`, `R1: Modifier 1`,
  `L1!R1: Modifier 2`, `R1!L1: Modifier 2`, and their four `Gyro | …` copies.
  In the alternative layout the same eight with L2 and R2.
- **Hold chord:** the mod layer's 200 ms chord on its own bumper (trigger in the
  alternative) that adds the Temp Cursor Gyro layer (Modifier 0 and 1) or
  `L1&R1: Tap Cover` (Modifier 2). Letting go before it fires is a tap.
- **Gyro off:** a layer's gyro group in mode `disabled`. While that layer is on
  top for the gyro, the gyro doesn't aim.

## Part 1: no momentum on the swipe overrides

The 22 swipe overrides, in both variants:

| Kind | Layers |
|---|---|
| Bumper windows | `L1: Double Tap`, `R1: Double Tap` |
| Stick and pad windows | `LST: Double Tap`, `RST: Double Tap`, `RTP: Double Tap` |
| Menu layers | both Entry Points, both Fn Layers, both Double Taps, `Menu Left!Right: Double Tap`, `Menu Left!Right: Enter`, `Menu Right!Left: Double Tap`, `Menu Right!Left: Backspace` |
| Steering | `Steering \| LS: Entry Guard`, `Steering \| LS Up: Double Tap`, `Steering \| LS Down: Double Tap` |
| Stateful | both `Stateful \|` Entry Points and both `Stateful \|` Fn Layers |

Each gets Momentum off. With it on, a quick swipe in one of these layers can
type its key more than once. Base's own swipe group is left alone: its swipes
add the key layers, and a second add of a layer that is already on does nothing.

**How the key was found (2026-12-21).** The Steam configurator's settings
table (`steamui/chunk~5ad53110ba.js`) gives Directional Swipe's settings by
number: Sensitivity is 30, **Scroll Wheel Mode (`Momentum2DScroll`) is 57**, and
its Friction (34) shows only when 57 is 1, 2 or 3. Its choices are Off = 0 and
three On values (both axes, X, Y). Setting 57 is also Scroll Wheel mode's
"Spin Friction", between `scroll_invert` (56) and the wrap setting, so its key
is **`scroll_friction`**. It is not `trackball`, which is 33. Downloaded community
layouts that set it on a Directional Swipe group write `"scroll_friction" "2"`.
So each override gets `"scroll_friction" "0"`. This comes from the client's
code, so a row records it (A79) until a swipe on the Deck types its key once.

## Part 2: the mod layers' right stick sensitivity

`L1: Modifier 0`, `R1: Modifier 1` and their two `Gyro |` copies set the right
stick's `sensitivity` to 75 (half of Base's 150). The two Modifier 2 layers set
none. The `sensitivity` key comes out of those four groups in both variants, so
the stick takes the sensitivity of the layer under it: Base's 150, or a turning
ramp's 200 or 250 if one is under. `edge_binding_invert` 0 stays.

Decided: the mod layer states no sensitivity (see [Decisions](#decisions)).

## Part 3: the hold chords at 300 ms

The hold chord's `delay_start` goes from 200 to 300 in the eight mod layers of
each variant. The tap paths don't change: a tap still opens the Tap Cover and
the 150 ms Double Tap window. A hold just needs 100 ms longer before the
cursor gyro or the Modifier 2 Tap Cover comes in.

Not changed:

- the menu Entry Points' and the stick guards' 200 ms, which bring in Fn and
  the menu Tap Cover;
- the 150 ms windows;
- the two Steering stick modifiers, `Steering | LS Up: Modifier 1` and
  `Steering | LS Down: Modifier 0`, whose Soft Press on the left stick's edge
  also waits 200 ms. They stay at 200 (see [Decisions](#decisions)).

Scenario tests that wait inside or past 200 ms for a mod layer move to 300.
Tests for the menu's 200 ms stay.

## Part 4: the Edge's gyro mask and arrow keys

The reference is the old Edge layouts in [`archived/dse/`](../archived/dse/)
(author, 2026-12-21: "the gyro mask from the old default and alternative"):
`universal-layout-default  hold-gyro  latest_0` and
`universal-layout-alternative  hold-gyro  latest_0`, titled
`universal-layout-<variant> :: hold-gyro :: latest`. Both have the same gyro
settings.

### The gyro mask

| | Mask | Inputs | Any/All |
|---|---|---|---|
| DSE 1.2, Base | `3221245952` | Start, Select, both stick deflections | All |
| DSE 1.2, `Gyro` and its four modifiers | none (R185) | — | — |
| Old layouts, Base | `20480` | Start, Select | not stated (Steam's default) |
| Old layouts, `Gyro` | `20480`, and `gyro_button` 4 | Start, Select | not stated |
| Old layouts, the modifiers and Temporary Gyro layers | `0` | none | — |

The change copies the old mask: Base's becomes `20480`, and its Any/All key
comes off so Steam's default applies, as in the old layouts. R185 changes to say
so. `Gyro` and its four modifiers keep no mask: the author decided on
2026-10-15 that the gyro is always on in `Gyro` ("the mask should just always
be on"), and left the choice to me on 2026-12-21 ("I don't know what makes the
most sense"). This interacts with part 5:
once the menu Entry Points stop turning the gyro off, what this mask does with a
menu button held is what the player gets during the menu button's first 200 ms.

### The arrow keys

The author, 2026-12-21: "get rid of all of those arrow pad layouts. And use a
mode shift for the arrow key. So on whole pad click or left right click … you
figure it out how you want to do it." Only the gyro mask comes from the old
layouts; they have no arrow-key mode shift (their arrows are a layer,
`LTP: Arrow Keys`).

On DSE 1.2 a click on the pad takes two layers: Base's whole-pad click adds
`CTP: Click Entry Point`, and a click at its ring (radius 23000) adds
`CTP: Arrow Keys`, a D-pad with the four arrows. On DSE 1.3:

- **Both layers go.** The Edge goes from 74 layers to 72. The layer list, the
  `Preset_` keys and every layer ID above them shift, and the conversion
  rebuilds them (R104). Every remove of the two layers elsewhere goes with
  them.
- **Base's switches bind `left_trackpad_click` and `right_trackpad_click`, each
  to `mode_shift center_trackpad <arrows>`.** On the Edge these are the clicks
  of the touchpad's two halves, so a click anywhere on the pad holds the shift.
  This copies the pattern Base already uses: its two pad-touch switches
  mode-shift the D-pad and the face buttons, and R183 keeps them for the same
  reason. Valve's own templates bind mode shifts on switches, never on a pad's
  own click. Steam names `center_trackpad_click` as a switch too, but the Edge
  has no whole-pad touch switch, so I don't rely on it.
- **`<arrows>` is Base's empty whole-pad mode-shift slot (group 246), made a
  D-pad.** It takes `CTP: Arrow Keys`'s pad settings (four-way, deadzone 23000,
  Outer Ring Binding Invert, haptic override 5) and its four arrows, without
  any layer command. A click in the centre is inside the 23000 deadzone and
  gives nothing, as R183 has it; a click at the ring gives that direction's
  arrow. Letting go of the click ends the shift, and the pad swipes again.
- **One High bump on the click**, as `CTP: Arrow Keys`'s click gave: the two
  mode-shift binds carry `haptic_intensity` 3. The arrows stay silent.
- **Base's whole-pad click bind goes**, since it only added
  `CTP: Click Entry Point`.

Two things are new to Steam behaviour here, so they are a new assumption row
(A80), checked on the Edge: a pad-half click switch mode-shifts the whole pad,
and the shift reads the thumb's position while the click is held. Also checked
there: a click inside a key layer (`CTP: Escape` and the others) and inside a
window, whose own whole-pad groups sit above Base's.

## Part 5: only the Fn layers turn the gyro off

Today 25 layers a layout have gyro off. Of those, these 10 are menu layers that
are not Fn layers. Their gyro group goes, so the gyro follows the layer under
them:

- `Menu Left: Entry Point`, `Menu Right: Entry Point`
- `Menu Left: Double Tap`, `Menu Right: Double Tap`
- `Menu Left: Escape`, `Menu Right: Tab`
- `Menu Left: Double Tap Cover`, `Menu Right: Double Tap Cover`
- `Stateful | Menu Left: Entry Point`, `Stateful | Menu Right: Entry Point`

These keep it: the four Fn layers (`Menu Left: Fn Layer`, `Menu Right: Fn Layer`
and the two `Stateful |` copies), `Gamepad` and `Gyro Off Ramp Up`. The stick
guards and the menu Tap Cover have no gyro group of their own; they take it from
the Entry Point under them, so they lose gyro off too.

So holding Select or Start keeps the gyro aiming until Fn comes in at 200 ms; a
tap of either keeps it aiming throughout.

These keep gyro off too, because they only come after Fn and the gyro would
otherwise come back for a moment between Fn and them:

- the six combo windows above Fn: `Menu Left!Right: Double Tap`, `Enter`,
  `Double Tap Cover`, and the three `Menu Right!Left:` ones;
- the three `Transition Set` layers that a stick click in Fn leads to.

## Part 6: Base's gyro deadzone and precision speed

Base's `gyro_to_mouse` group sets `gyro_speed_deadzone` 0 and
`gyro_precision_speed` 300. They become 0.18 °/s and 0.54 °/s. Neptune and the
Edge take them from Base by conversion. The cursor layers' precision speed of
750 (R143) is their own and stays.

**The file counts hundredths of a degree per second**, so the values are
**`gyro_speed_deadzone` 18 and `gyro_precision_speed` 54** (300 today is
3 °/s). Found on 2026-12-21:

- the configurator's sliders run 0 to 1 °/s for Gyro Speed Deadzone and 0 to
  15 °/s for Gyro Precision Speed;
- in the community layouts Steam has downloaded (283 with gyro settings), the
  largest stored values are 100 and 1500, the two sliders' ends, and 18 is the
  most common non-zero deadzone (29 layouts);
- none of them writes a `…_enabled` key, so setting the two values is enough.

## Decisions

Settled on 2026-12-21:

- **The Edge's arrow keys:** both `CTP:` click layers go, and a pad-half click
  mode-shifts the whole pad (part 4; the author left the shape to me).
- **The Edge's `Gyro`:** keeps no mask; only Base takes the old mask (part 4).
- **The layers after Fn** keep gyro off (part 5), my call under the author's
  "only fn layers should do that".
- **Mod layers' right stick "default":** the mod layer states no sensitivity,
  so the stick has the speed of the layer under it, Base's 150 or a ramp's
  (part 2; the author: "I like that").
- **The Steering stick modifiers** keep their 200 ms; only the bumper and
  trigger mod layers go to 300 (part 3; the author: "only change of
  modifiers").

## Records and tests

- **Rules:** R172 gains "with Momentum off" for the swipe override. R183 and
  R185 change (part 4); R101's self-hold exception and R120's pad reset no
  longer name a `CTP:` layer on the Edge. R142 (built: an amendment, where
  this plan first said a new R186): among the menu layers only the Fn layers
  and the layers after them have gyro off. R121: the modifiers' holds are 300
  ms with a 350 ms reset, over its 200 ms ceiling of 2026-10-04.
- **Assumptions:** A79 (Momentum's key is `scroll_friction`, part 1), checked
  on the Deck; A80 (a pad-half click switch
  mode-shifts the whole pad, part 4), checked on the Edge.
- **Tests:**
  - a contract test that every swipe override has Momentum off;
  - a contract test that no mod layer states a right stick sensitivity;
  - a contract test that every hold chord waits 300 ms;
  - a contract test for R142;
  - conversion tests for the Edge's mask and its arrow keys (C1 then holds
    `dse/` to the new rules).
- **Scenarios** in `tests/scenarios/ibex/test_scenarios_ibex_1_3.py`: a bumper
  held 250 ms and let go is a tap; held 350 ms it brings in the cursor gyro;
  Select held 150 ms in `Gyro` mode still aims and at 250 ms (Fn) doesn't.
  For the Edge: a click at the ring gives its arrow, a click in the centre
  gives nothing, letting go gives back the swipes, and no `CTP:` click layer
  is named anywhere.

## Build and release

1. A builder in `findings/2026-12-21-layout-fixes/` reads the Ibex 1.2
   snapshot, applies parts 1, 2, 3, 5 and 6, then the fix pipeline, and
   installs `ibex/` as **Ibex 1.3**.
2. Read the change report (R164), the description (R151), the build audit and
   the tests. Export the VDFs and run `python3 -m tools.release snapshot ibex`.
3. Add part 4's rules to `steam_layout/convert.py`, then run
   `python3 -m tools.convert neptune` (90.79) and `python3 -m tools.convert dse`
   (1.3). Export and snapshot both.
4. CHANGELOG sections for the three, `docs/building.md`'s chain, `todos.md`'s
   Deck and Edge checks. No commit, tag or push until you say.

## On the devices, after the build

- Deck, 90.79: a quick swipe in `L1: Double Tap` types its key once; a bumper
  held a quarter second is still a tap; the camera moves at full speed with a
  bumper held; with the gyro aiming, Select held aims until Fn and not after.
- Edge, DSE 1.3 (A80): a click at each side of the ring gives that arrow with
  one High bump, a click in the centre gives nothing, and letting go swipes
  again; the same click in `CTP: Escape` and in `L1: Double Tap`; let go of
  the click with the thumb still at the ring (the shift ends with the click,
  so the swipe under the thumb may answer, which the simulator shows as the
  swipe's key; the old click layers stayed until the thumb lifted); in Base,
  Start or Select held and the gyro, against the old layouts' feel; in `Gyro`,
  the gyro aims with nothing held.

## Not in this plan

- Base's own swipe group keeps Momentum as it is.
- The menu buttons' 200 ms to Fn, and every 150 ms window.
- The uncommitted edits to `docs/reading-guide.md` and
  `resources/Stateful Layer Transitions.md`, and the new
  `resources/Stateful Layer Diagrams.md`, are another piece of work and stay as
  they are.
