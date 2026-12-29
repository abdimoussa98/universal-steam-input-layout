# The right pad's touch can be interrupted (Ibex 1.10, Neptune 90.86)

2026-12-29. The author asked for always gyro and hold gyro to be as close as possible, with
hold gyro's right pad fix from Ibex 1.9 applied to always gyro. Testing that found that the 1.9
fix was incomplete, and what the real cause is.

## The fault

In hold gyro 1.9, in `Gyro` and `Cursor Gyro`: touch the right pad twice, the second time
quickly. Put a thumb on a stick and lift it. From then on a bumper or trigger alone turned the
gyro on. Two quick taps were enough, and a slow touch put it right again. It happened at every
try. 1.9's tests had played slow touches only.

## The cause

Base's right pad touch adds `RTP: Entry Point`. It had Hold to Repeat on and **Interruptable
off**. With both, Steam loses the mode shift that keeps hold gyro's gyro off (A100). Why isn't
known. It was found by cutting the layout down on a real Steam:

| Changed | Quick, quick | Slow, quick | Slow, slow |
|---|---|---|---|
| Nothing (1.9's hold gyro) | wrong | wrong | right |
| No double-tap window; or no stick binds in the pad's layers | wrong | wrong | right |
| The removal split, reordered, or done as the window ends | wrong | wrong | right |
| No 150 ms chord on `RTP: Entry Point` | wrong | wrong | wrong |
| The mode shift repeats | wrong | wrong | wrong |
| **Base's touch: Hold to Repeat off** | right | right | right |
| **Base's touch: Interruptable on** | right | right | right |
| Interruptable on, and 1.8's order of the pad's layers | right | right | right |
| 1.8's order alone | wrong | wrong | wrong |

## The change

Base's right pad touch loses `interruptable` 0, in both gyros. Nothing needed it: the setting
matters where one input has several activators, and this touch has one. Hold to Repeat stays,
so that a thumb already resting on the pad still gets its layers when another layer ends.

Hold gyro's pad layers go back to always gyro's order. In 1.9 `RTP: Tap Cover` replaced
`RTP: Entry Point` as it landed. That is no longer needed, and it had a cost: it let the right
stick's edge through to Base's ramp-up while a thumb rested on the pad, which
`RTP: Entry Point` blocks. The simulator showed this, and it wasn't played on a real Steam.

So hold gyro now differs from always gyro in `Gyro` alone (R190). No layer and no delay is added.

## Played on a real Steam

Steam for Linux with a virtual Steam Controller 2, one layout after another.

| Test | Result |
|---|---|
| Hold gyro's rule after quick and slow presses of every input, 107 cases | 0 wrong in each variant; of its 4 cases with the pad alone, 1.9 got 3 wrong |
| The same in `Cursor Gyro`, the 38 cases with the pad | 0 wrong |
| The rule after random presses | 1 of 512 differed: a tap and a push of the right stick, which is the double-tap temporary gyro and needs no button |
| 78 pad gestures against 1.9's always gyro, both gyros, both variants | All the same |
| 100 random pad gestures, the same way | 1 differed in the default, 2 in the alternative (below) |
| Flicks cut short, both variants (R191) | 253 of 768 (33%); 1.9's always gyro 185 of 576 (32%) |
| Every button in every mode, always gyro default | As on 1.9: only the Windows key, which Steam on Linux doesn't send |
| Ways in and out of Steering and Menu Keys, always gyro default | 278 of 280; the other two were right in 4 of 4 replays |
| 1,495 random gestures over the four layouts | 12 finds, each the same on 1.9, 4 of 4; none has the right pad in it |

What differs from 1.9 in the random pad gestures:

- **Caps Lock once, not twice** (alternative). L3 and L2 held, then a thumb on the right pad: 1.9
  sent Caps Lock again as the pad's layer landed, which turns it off again.
- **E where a swipe used to hide it.** Start held, Select, Start let go, then R3: R3 types E and
  `Cursor Gyro` doesn't come on. 1.9 does the same, 4 of 4, unless the right pad is swiped before
  R3. The cause wasn't looked into.

Not played: the Deck's layouts, and either controller in hand.
