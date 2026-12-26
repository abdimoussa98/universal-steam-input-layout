# The right stick at half speed with a modifier held: Ibex 1.7, Neptune 90.83, DSE 1.8

The author, 2026-12-26: "the mod layers, mod 0 and 1, the non-gyro layers should
have ... the stick sense halved, and that's the ratio. But when you're in gyro,
it should not be halved."

Built by [build_candidate.py](build_candidate.py) from the Ibex 1.6 snapshot:

| Layer | Right stick until 1.2 | 1.3 to 1.6 | 1.7 |
|---|---|---|---|
| Base | 150 | 150 | 150 |
| `L1: Modifier 0`, `R1: Modifier 1` (L2, R2 in the alternative) | 75 | none stated: 150 | **75** |
| `Gyro \| L1: Modifier 0`, `Gyro \| R1: Modifier 1` | 75 | none stated: 150 | none stated: 150 |

This partly takes back the second fix of
[2026-12-21](../2026-12-21-layout-fixes/README.md) ("mod layers right stick sens
should be default"), and leaves it in place in `Gyro`.

## What a press has, on the simulator

- L1 or R1 at Base: 75 at once, and still 75 after 300 ms, when the temporary
  cursor gyro comes on top: that layer states none, so it takes the modifier's.
- Both bumpers: 75, since Modifier 2 states none and lies over Modifier 0 or 1.
- In `Cursor Gyro` the plain modifiers are used, so there it is 75 too.
- In `Gyro`: 150 throughout. In `Steering`: 150, since it has modifiers of its own.
- A modifier pressed during a turning ramp ends the ramp, and the stick goes from
  250 to 75. In the alternative that takes a full pull, as in 1.6: a ramp leaves
  L2 and R2's soft pull empty. A ramp can't start while a modifier is held.

"In gyro" is read as the stateful layer `Gyro`. The temporary cursor gyro stays
halved, or every hold over 300 ms would end the halving.

The web page's Sensitivity writes these two with Base's, at the same share.

The fix pipeline changed nothing; Neptune 90.83 and DSE 1.8 are `tools.convert`'s
conversions. No binding, layer or transition changes, so no new scenario.
[The tests](../../tests/contracts/ibex/test_modifier_stick_half_1_7.py) hold the
values and walk a held modifier at Base, in `Gyro` and during a ramp. Not yet checked on a device.
