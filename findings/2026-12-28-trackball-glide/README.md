# Layer commands and the right pad's trackball glide

2026-12-28. The author: "if you remove a layer it interrupts the trackball effect of the
mouse mode so if you flick the trackpad the cursor should continue moving, and that works
in my current configuration. Idk why but it does work and we want to be able to preserve
that."

**Short answer:** any layer command stops a glide that is under way. A removal by the pad's
own touch Release, as the thumb lifts, mostly doesn't, and that is what the layout does. It
cuts about a third of the flicks short on this Steam, in Ibex 1.8 too. Repeated removals
while the pad is touched stop the glide every time.

## How it was played

A virtual Steam Controller 2 on Steam for Linux in a virtual machine, no game. A flick
crosses 70 % of the pad to each side of the middle in 120 ms and lifts at full speed. *Short*
starts moving at once; *long* rests for 300 ms first, so `RTP: Tap Cover` is on. The glide is
how long the mouse still moves after the lift. **Cut short** is under 200 ms. The test is
`on_steam/glide.py` in the end-to-end tests repository; every flick is in [played/](played/).

With the trackball off there was no glide in 8 of 8.

## Small layouts, one question each

| What happens | Median glide | Cut short |
|---|---|---|
| No layer command, short / long | 350 / 351 ms | 0 of 24 / 0 of 24 |
| A key 100 ms into the glide | 402 ms | 0 of 8 |
| One removal as the thumb lands | 368 ms | not counted; the shortest was 16 ms, 8 flicks |
| **A removal every 50 ms or 200 ms while touched** | **0** | **16 of 16** |
| **A removal or an addition 100 ms into the glide**, layer on or not | **98 to 99 ms** | **40 of 40**, all within 8 ms of the command |
| The touch Release removes the layer it is in, short / long | 325 / 326 ms | 8 of 24 / 7 of 24 |
| The same with a 50 ms start delay | 326 ms | 5 of 24 |

Whether the layer has a mouse pad of its own made no difference.

## Whole layouts

Ibex default. Three gestures: a short flick, a long one, and the second of two long ones.
Both runs together, 40 flicks of each gesture on each layout.

| Layout | Short | Long | Second | All |
|---|---|---|---|---|
| Ibex 1.8 | 8 | 19 | 13 | 40 of 120 |
| Hold gyro before the pad's change | 15 | 13 | 17 | 45 of 120 |
| Hold gyro 1.9, `RTP: Tap Cover` replacing `RTP: Entry Point` | 11 | 10 | 14 | 35 of 120 |

The differences between the three are within chance. The third row is what
Ibex 1.9 has, for the gyro after two touches of the pad
([record](../2026-12-28-hold-gyro-and-names/README.md#the-right-pads-two-layers)).

L1 or a left thumb 100 ms into the glide stops it at about 100 ms in all three, as each adds
a layer.

## What isn't known

- **Why the pad's own Release is different** from any other button's removal. A Release
  50 ms late didn't end the glide at 50 ms either.
- **What decides which third is cut short.** They end anywhere from 0 to 200 ms.
- **Whether a real pad shows the same share.** The author finds that the glide works with a
  controller in hand. A virtual flick has no friction and no haptics.
- The alternative layouts, always gyro 1.9 and Neptune weren't flicked. Their right pad has
  the same commands.
