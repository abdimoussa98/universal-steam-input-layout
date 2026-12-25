# Start and Select while scrolling: Ibex 1.5, Neptune 90.81, DSE 1.6

The author, 2026-12-24, on the menu buttons with a modifier held for repeated
scrolls: "Why is it like the backtick and middle mouse? It would make more
sense for those overrides to be tab and escape, right?"

Built by [build_candidate.py](build_candidate.py) from the Ibex 1.4 snapshot.
Four chords change their key, on `L1: Scroll Down` and `R1: Scroll Up` (L2 and
R2 in the alternative layout):

| Button | 1.4 | 1.5 |
|---|---|---|
| Select (`button_menu`) | backtick | Escape |
| Start (`button_escape`) | middle mouse | Tab |

- **Which key goes where** follows Base, where a tap of Select is Escape and a
  tap of Start is Tab. The two Steering double tap layers had them this way too.
- **What it replaces is still there.** Backtick is the right stick's click with
  both modifiers held. The middle mouse button is its click with L1 held, the
  middle of the right trackpad, and the Edge's mute button.
- The chords keep their settings, and the cleanup beside each is untouched, so
  no layer comes or goes differently. The fix pipeline changed nothing.

Neptune 90.81 and DSE 1.6 are `tools.convert`'s conversions. The change reports
here (`*-changes.txt`, each against the version before) show these four changes
a layout and no other. The build audit is clean.

- **On the simulator:** `ibex 1.5 S1` to `S3`, and `D1` to `D3` on the Edge
  ([scenarios](../../tests/scenarios/ibex/test_scenarios_ibex_1_5.py)): the key
  is typed once and the wheel goes on; held past the bumper the button becomes
  Fn and types nothing more; after a missed release it types the same key from
  Base. `90.24 K4` now expects that Tab.
- **On the web page:** its word check (`tools/demo_labels.py`) left these layers
  out. It now visits both, on top of each mode, in all six layouts.
- **On a device:** not yet checked. No new assumption.
