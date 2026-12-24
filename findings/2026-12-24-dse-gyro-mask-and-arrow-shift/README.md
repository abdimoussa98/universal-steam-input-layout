# DSE 1.5: the Edge's gyro mask and arrow keys, from the author's 1.2.2

The author, 2026-12-24: the gyro mask and the mode shift of DSE 1.3 were not
done correctly; base them on their own Edge layout, and keep out the
unnecessary layers it still has. The comparison and the reasons are in the
[plan](../../plans/2026-12-24-dse-gyro-mask-and-arrow-shift.md).

[author-1.2.2.vdf](author-1.2.2.vdf) is that file as Steam exported it: DSE 1.2
with the author's edits. `tests/contracts/dse/test_arrow_shift.py` holds DSE 1.5
to it.

DSE 1.5 is `tools.convert`'s conversion of Ibex 1.4, as 1.4 was. Only the Edge's
rules changed (R183 and R185); Ibex and Neptune keep their versions.

| | 1.4 | 1.5, as in the author's file |
|---|---|---|
| Arrow keys, the switches | `left_trackpad_click`, `right_trackpad_click`: names no layout has | `left_click`, `right_click` |
| Arrow keys, the slot | `center_trackpad inactive modeshift` | `center_trackpad active modeshift` |
| Arrow keys, the D-pad | `CTP: Arrow Keys`'s settings and a High bump on the click | `layout` 0 only, no bump |
| `Gyro`'s enable mask | none, so Base's (A82) | 0: no button needed |
| Base's enable mask | Start or Select | Start, Select and both sticks pushed, all at once |
| Swipe sensitivity | 50 | 550 |

Kept from 1.4, and not in the author's file: no `CTP: Click Entry Point` or
`CTP: Arrow Keys` (72 layers), Momentum off, the 300 ms modifiers, only Fn turns
the gyro off, and Base's gyro precision speed. No layer command changes: 1,722
removes and 376 adds before and after in the default layout. The change reports
(`*-changes.txt`, against 1.4) show nothing else.

## Why the tests missed it

- The simulator pressed the names that the layout used, so two names that no
  Steam layout uses passed. The release check now refuses an input name that isn't in
  the reviewed list (`steam_layout/demo_coverage.py`).
- `gyro_aims`, the scenarios' gyro check, read a missing mask as always on. It
  now takes the mask of the layer below (A82), and with that it fails on 1.4.

## On the Edge

Nothing here has been checked on an Edge yet. What rests on an unverified
assumption is in [unverified-assumptions.txt](unverified-assumptions.txt).

1. Click the touchpad at its left, right, top and bottom, on both halves: each
   gives that side's arrow key. A click in the dead centre gives nothing (A80).
2. In Gyro mode the gyro aims with nothing held, and with L1 or R1 held (A82).
3. In Base the gyro stays off, also while Start or Select is held.
4. The swipes for Escape, Enter, Tab and Backspace feel right.
5. Turn with the right stick and click the touchpad: the arrow still comes (A81).
