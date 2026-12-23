# Gyro precision zone: Ibex 1.4, Neptune 90.80, DSE 1.4

The author, 2026-12-22: "update the precision zone to 3 degrees/second and make
the deadzone zero."

Built by [build_candidate.py](build_candidate.py) from the Ibex 1.3 snapshot.
Base's gyro-to-mouse group gets the two values below. The other gyro layers
(`Gyro` and its modifiers, the temporary gyros) keep their own settings.


| Setting | 1.3 | 1.4 |
|---|---|---|
| `gyro_precision_speed` (hundredths of °/s) | 54 | 300 |
| `gyro_speed_deadzone` (hundredths of °/s) | 18 | 0 |

These are the values Neptune had before 1.3. The fix pipeline changed
nothing; Neptune 90.80 and DSE 1.4 are `tools.convert`'s conversions and carry
the same two values. The change reports here (`*-changes.txt`, each against the
version before) show one change per layout: Base's gyro settings.

No binding, layer or transition changes, so no new scenario or assumption.
Not yet checked on a device.
