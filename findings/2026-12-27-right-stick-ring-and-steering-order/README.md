# Both sticks out, a second driver after a flick, and opening Menu Keys: Ibex 1.8, Neptune 90.84, DSE 1.9

Three faults found by playing Ibex 1.7 on a real Steam, and fixed on the author's
word (2026-12-27). Built by [build_candidate.py](build_candidate.py) from the
Ibex 1.7 snapshot. This record also holds what that Steam did differently from
what the repo had assumed, and what became of the simulator.

How it was tested: a virtual Steam Controller 2, Steam for Linux running the
Ibex default layout in a virtual machine, no game, and every key, wheel step and
mouse move that Steam sent recorded. The tests are in a repo of their own.
Neptune, the Edge and the alternative layouts are conversions or the same change
in the builder; they were not played.

## What changed

| | Until 1.7 | 1.8 |
|---|---|---|
| **The right stick's ring** in `Cursor Gyro`, `Menu Keys`, `L1: Temp Cursor Gyro`, `R1: Temp Cursor Gyro` (L2, R2 in the alternative) | None stated, so Base's 32767 (A50) | 21700, the left stick's (R186) |
| **The second driver's chord** in `Steering \| R1: W Key` and `Steering \| L1: S Key` | Removes first, then its two adds | The two adds first, then the removes (R187) |
| **The chord that opens `Menu Keys`**, in `Menu Left!Right: Entry Point` and `Menu Right!Left: Entry Point` | On the second menu button; the Fn layer removed first, `Menu Keys` added last | On the first menu button; its last three commands remove its own layer, add `Menu Keys`, then remove the Fn layer (R188) |
| **The first menu button's Release** in those two layers | None, so the Fn layer's | The same as the Fn layer's, stated in the layer and stored after the chord |

Base, and the right stick in every other layer, are untouched (author: "I like
the layout as is").

**The ring.** These four layers end when both sticks are pushed out. An outer ring
counts from its radius plus a margin (A86), so 32767 lies past the end of the
stick, and the right stick's half of the exit never ran: with the right stick
last, nothing ended.

**The order.** With a driver held, a flick up or down and the other bumper 20 to
100 ms later left the wrong one of W and S down until a stick or bumper changed.
The simulator plays both orders alike, whatever its options, so only a real
Steam shows this one.

**The opener.** Both menu buttons held for 200 ms still open `Menu Keys`; no
delay was added. Two faults went with the move:

- *A key left down.* A stick pushed as `Menu Keys` opened pressed one of the Fn
  layer's keys, and that key was never let go when the Fn layer went before
  `Menu Keys` came. 1.8's new ring made this easier to reach, with both sticks out
  and both menu buttons held, because the exit is followed by a new opening.
- *A lost tap.* A start delay outlives its press (A87), so a tap of the second
  button left 200 ms running that landed on the next tap. On the first button,
  which stays down, it doesn't.

Two details are needed. Without the layer's own Release, letting go of the first
button early no longer stopped the opening. And with that Release stored *before*
the chord, `Menu Keys` didn't open when the second button came 60 to 200 ms after
the first, 0 of 48 tries against 48 of 48 (A52); no setting changed that.

## Checked for side effects, on the real Steam

| Check | 1.7 | 1.8 |
|---|---|---|
| Both sticks out, left last, in each of the four layers | ends | ends |
| Both sticks out, right last | **stays** | ends |
| One stick alone, however far | stays | stays |
| Right stick's turning speed at 60, 75, 90 and 100 %, in the four layers and Base | | the same, within 0.5 % |
| 18 button presses with the right stick at its rim, over the four layers | | the same |
| Steering: a flick, then the second bumper after 0, 20, 100 and 300 ms (16 gestures) | 8 wrong | 0 wrong |
| A stick pushed as `Menu Keys` opens (18 gestures) | 16 leave a key down | 0 |
| Both sticks out with both menu buttons held | a key left down when the left goes last | 0 of 11 |
| One menu button held, the other tapped three times | 1 to 3 taps arrive | 3 |
| Opening, the second button 20 to 300 ms after the first | opens | opens, 72 of 72 |
| Letting go of the first button early (54 gestures) | doesn't open | doesn't open |
| Opening with L1 or R1 held, or let go during the hold | never, or by 420 ms | the same |
| Two taps of the second button 120 to 180 ms apart (108 tries) | 8 merge into one | 7 |

"One stick alone" needs care: a ring asks only that the *other* stick is pushed at
all, which starts between 10 and 20 % of the way. So in `Cursor Gyro` the right
stick past its ring now ends the mode with the left at 20 %, as the left past its
ring already did with the right at 20 %. With neither past its ring, both at 60 %
or one at 30 % and the other at 65 to 70 %, nothing ends.

## Ways in and out of `Steering` and `Menu Keys`

Every route, quick and slow, from a fresh layout: 112 for `Steering` and 168 for
`Menu Keys`. All 280 ended where they should, on 1.8 as released.

Random gestures from inside each, played on the real Steam and on the simulator:

| Start | Played | Finds |
|---|---|---|
| `Steering`, before the opener was changed | 233 | 1 |
| `Menu Keys`, before | 102 | 4, two of them a key left down |
| `Menu Keys`, as released | 158 | 3 |
| Base and `Gyro`, as released | 130 | 2 |

No key stayed down on the released layout. The other finds are the same on 1.7
and were left alone:

- L3 or R3 already held: `Menu Keys` closes as it opens.
- In `Menu Keys`, one D-pad direction held, a stick out, then a second direction:
  the simulator says it ends, Steam stays.
- R3 held with Start, then X, or Start, L1 and R1 together: Steam and the
  simulator end in different layers.

## Fixes that were dropped

- **Two other ways to fix `Menu Keys`' opener.** In the Fn layer it cured both
  faults, but then `Menu Keys` didn't open when the second button came 60 to 190 ms
  after the first, which is how it is pressed. Changing only the order of its
  commands cured the key left down, but two quick taps then left `Menu Keys` on.
- **Two quick taps of L1 or R1, less than about 100 ms apart,** scroll once or not
  at all (A89). The author wants the press to keep its 50 ms wait, so that a
  scroll never holds its button for more than 100 ms, and the 150 ms window. A
  version that split the wait lost the wait's other use: lifting a stick just
  after L1 cancels the scroll.

## What a real Steam does

Each row of [Steam Behaviour Assumptions](../../resources/Steam%20Behaviour%20Assumptions.md)
that could be tested was, on a tiny layout that holds little else. Most held.
These did not, or are new:

| | What was written | What Steam did |
|---|---|---|
| A6 | A repeating layer command fires at once on a held button | One repeat interval later |
| A9 | A removal fires the layer command it uncovers | It doesn't. A key does fire |
| A12, A13, A63 | Removals disturb a running delay; an interrupted one can fail, or land at once | No removal or addition moved one. A delay outlives its press (A87), and lands on a later one |
| A32 | Two entries due together have no fixed order | The one stored last goes first |
| A38, A50 | A ring's inversion and radius are not taken from the group below | They are, like any setting that isn't stated (A82) |
| A39 | A Soft Press can hold back another | Both fire |
| A43 | A second press sends only the Double Press, however long | Held long enough, it sends the Long Press too |
| A47 | A pad in swipe mode gives no touch Release | It does, without a swipe |
| A61 | An inverted chord is on from the load | Only after its input was pressed and let go once |
| A85 | | No repeat is faster than once in 68 ms |
| A86 | | A ring counts from its radius plus 3 % (mouse) or 10 % (directional) of the travel |
| A87 | | Letting go doesn't cancel a start delay |
| A88 | | Two interruptible chords that are both on cancel each other |
| A89 | | A key landing as a waiting layer with the same key goes is not sent |

Not tested: what needs a DualSense Edge (A75, A76, A80), the Steam menu (A25) or
a hand on a stick (A74).

## The simulator

It gained two options, `delays_outlive_release` (A87) and `min_repeat_ms` (A85),
and `MEASURED`: the five options that make it play like the Steam above. Scored
on 1,924 recorded gestures, by the keys that Steam sent:

| Options | Right |
|---|---|
| The defaults | 1,369 |
| With the 68 ms floor (A85) | 1,427, and none lost |
| With uncovered commands not firing (A9) | 1,424, and 34 lost |
| With the first repeat an interval later (A6) | 1,397 |
| **`MEASURED`**: A85 and A9 as above, A13, A32 and A87 | **1,469**, and 43 lost |
| `MEASURED` with A6 as well | 1,446, and 101 lost |

- **A6 is left out** although it was measured: with the rest it makes the
  simulator worse, so something about it is not understood yet.
- **Most of what `MEASURED` loses** is Steering with a stick held: as a driver is
  let go, W or S does come back, which A9 as measured doesn't explain.
- **The defaults stay.** With `MEASURED` as the default 40 tests fail, nearly all
  of them scenarios of earlier releases, and the web playground's engine is
  compared with the defaults. Use `Simulator(layout, **MEASURED)` to ask what a
  real Steam would do.
- **Not modelled:** how far a stick goes (A86), the lost quick tap (A89), and the
  order fault that this release fixes.

## To check with a controller in hand

- In `Cursor Gyro` and `Menu Keys`, push both sticks out, the right one last: the
  mode ends, and not sooner than is comfortable.
- Open `Menu Keys` a few times, pressing the two buttons a little apart: it opens
  as before. Hold Select and tap Start three times: three Enters.
- In `Steering`, hold R1, flick the left stick up, and press L1 at once: S takes
  over, and nothing stays down after letting go.
