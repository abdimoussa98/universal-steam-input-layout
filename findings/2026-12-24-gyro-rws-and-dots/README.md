# The gyro's RWS and dots: Ibex 1.6, Neptune 90.82, DSE 1.7

The author, 2026-12-24: the gyro's RWS is 4.66, "calculated against Overwatch at
22 sens", and the layout should show the right dots and RWS.

- **RWS**: how many degrees the game turns for one degree of the hand. Steam's
  **Gyro ° Sensitivity**, `gyro_natural_sensitivity`, in hundredths.
- **Dots**: the mouse counts of a full turn in the game. Steam's **Dots Per
  360°**, `flickstick_rotation_sensitivity`.

Built by [build_candidate.py](build_candidate.py) from the Ibex 1.5 snapshot.
Base's gyro gets the two values below, and no other layer states either:

| Setting | 1.5 | 1.6 |
|---|---|---|
| Gyro ° Sensitivity | 3.00 | 4.66 |
| Dots Per 360° | 3853 | 2479 |

**Aiming stays as it was.** The output is the product of the two: 3.00 × 3853 =
11,559 and 4.66 × 2479 = 11,552, 0.06% apart. 2479 dots is a full turn in
Overwatch at 22, which turns 0.0066° a count at a sensitivity of 1. The field of
view doesn't enter into it. Steam's **Turn Camera 360°** action counts in dots,
so there it now turns exactly once.

The fix pipeline changed nothing; Neptune 90.82 and DSE 1.7 are `tools.convert`'s
conversions. The change reports here (`*-changes.txt`, each against the version
before) show this one change a layout. The build audit is clean.

## The vertical is half already

The author wants the horizontal double the vertical. The layout has it: the
stored ratio of 200 is **−50%** in Steam's **Vertical/Horizontal Output Mixer**.
Read from the Steam client on the author's Mac (2026-12-24), not seen on a device:

- the slider shows −100% to 100%, and its description says that left reduces the
  vertical, right the horizontal, and 0% is equal (`steamui/chunk~dbe53e4716.js`,
  `chunk~5ad53110ba.js`);
- the file's range is 0 to 800 and the default 400 (`CGyroTo2DMode` in
  `steamclient.dylib`), so 200 is −50%;
- the code multiplies the vertical by value ÷ 400 below the middle, and the
  horizontal by (800 − value) ÷ 400 above it.

The same reading gave the precision speed's curve: with a deadzone of 0 the
output is multiplied by hand speed ÷ precision speed, up to 1. Both are
assumptions now, A83 and A84.

No binding, layer or transition changes, so no new scenario.
[The tests](../../tests/contracts/ibex/test_gyro_rws_and_dots_1_6.py) hold the
values, that only Base states them, the cursor's own zone and steps, and the
stick's proportions. Not yet checked on a device.
