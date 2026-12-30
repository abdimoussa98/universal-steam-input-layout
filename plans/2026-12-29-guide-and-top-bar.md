# Plan: a calmer top bar, a Guide, the WASD modifier on the page, and no flicker

**Status, 2026-12-29: agreed, being built** ("let's get building"). Rows 4 and 5 are still the author's to fill in
([Decisions](#decisions)). The wireframes and draft wording are in
[2026-12-29-guide-and-top-bar.html](2026-12-29-guide-and-top-bar.html): open it in a browser.
They show what to build; this page says how.

**For whoever builds this.** Read [web-app/AGENTS.md](../web-app/AGENTS.md) and the
[Layer Definition of Done](../resources/Layer%20Definition%20of%20Done.md) first. Use Matt
Pocock's skills (`diagnosing-bugs`, `tdd`, `code-review`). Commit, push and release only on the
author's yes, each time. A push to `main` is also the installers' release.

## Decisions

| | Question | Proposed | Author |
|---|---|---|---|
| 1 | Top bar: one button for the whole layout, wireframe C | | **C** ("I like C the most") |
| 2 | Install: a large Copy button with the keys for each system, and no button that opens a terminal | Yes | Agreed |
| 3 | A Guide in place of the Sensitivity tab, with Sensitivity as a part of it | Yes | Agreed |
| 4 | Why the gyro turns off on a full push of the right stick, in the author's words | The guess in the wireframe | open |
| 5 | The screen the sensitivity was tuned on: 4K, and which scaling or mouse DPI | 4K, and leave out what isn't known | open |
| 6 | Touch mode: what a thumb presses does nothing, what a finger presses still works | Yes | Agreed |
| 7 | New descriptions in Steam | Yes | Agreed |
| 8 | The slot is called "WASD modifier" everywhere, not "walk key" | | **Decided** |
| 9 | The Guide explains that a quick flick skips the modifier, with the drawing. It describes the behavior and never says "Hip Fire" | | **Decided** |

## 1. The flicker

Replayed on the built page at full speed, one 70 ms tap in Touch mode, read every frame.

| Seen | Cause | Change |
|---|---|---|
| Any word that changes fades out, then pops back | `legend` in `web/dom.js` animates `[{opacity: 0}]`. One keyframe is the *end*, so it goes from 1 to 0 | Fade in: from 0 to 1 |
| A stick's "double tap / Gyro" goes blank for about 160 ms after a tap on a pad or stick | The window layer takes the stick's touch, and `paintFelt` in `web/paint.js` writes the empty words. It already keeps them during a swipe | Keep them during a double tap's window too |
| The line round the right pad runs twice | `paintState` shows every timer on the touch: first the time in which a touch is still a tap (1 to 0.52 as measured), then the window for the second tap, from 1 again | On a pad, show the window only (`timer.kind === 'window'`). The bar over the drawing still tells the first |
| The line starts beside the word | The pad's outline starts at its corner | Start it at the middle of the top edge, behind the word. Check the `stops` and dashes of the edge's words, which use the same path |
| The pad's other words dim and come back | `data-open` puts them at `--back` over 140 ms | Leave them. "double tap: Scroll" brightens |

Checks, red first: tap each pad and stick at full and 1/8 speed, read each frame. No word's
opacity falls and then jumps; no word goes empty and comes back; the line never grows. They
belong with the `page` part of the browser suite.

Then look for more of the same: every control, tapped, double tapped and held, in each layer, on
all four controllers. A timer on a bumper that runs down and starts again for its second tap has
to be judged the same way; ask the author if it isn't clear.

## 2. Touch mode follows the hands

Today every button presses in both modes. The rule: **in Touch the thumbs rest.**

| | Click | Touch |
|---|---|---|
| D-pad, face buttons, Start, Select, Mute, stick clicks, pad clicks | Press | Nothing: no press, no hover, plain cursor, faint |
| Bumpers, triggers, back buttons | Press | Press. Hold gyro needs one beside a thumb on a stick |
| Sticks and pads that feel a thumb | Lean, click | Touch, swipe |
| Sticks that feel none (Edge, generic) | Lean | Nothing, faint |
| A control kept held in Click | Lets go at its next press | The same, so it can always be let go |

- It goes in `web/pointer.js` as one question ("does this answer now?") that `hands.js`, the
  keyboard on a focused control, the hover styles and the hint line all ask.
- A real controller, the gestures to watch and the layer bar play as before.
- `browser_ways.py` has a row for each control and mode: change it first. A `thumb` and a
  `finger` button need rows of their own. Update the Pointer lines in `web-app/README.md`,
  `AGENTS.md` and `told` in `pointer.js`.
- On a generic controller Touch has nothing to feel. Grey the Touch button out there, and say why.

## 3. Top bar

Wireframe C: `Playground  Guide | Steam Controller, Always gyro, Default ▾      Connect  Download`.

- The layout button opens a menu: the four controllers, each with its version, then "Gyro: Always,
  Hold" and "Buttons: Default, Alternative". It stays open while choosing, and closes on Escape or
  a click elsewhere. It works by keyboard.
- Pages are underlined words and actions are at the right end. Between two buttons of a group there
  is a 3 px space, so a hover and the chosen one never touch (0 today).
- **Moves:** Sound to the row with Speed; "Not picked up?" into what Connect opens.
- A controller that is plugged in still brings its own screen, and the button's words follow.
- On a phone: two rows. A long name may wrap inside the button, never push the page wide.
- Files: `index.html`, `app.js` (`pickers`, `buttons`), `style.css`. Several width rules there
  exist only to squeeze the present bar: remove those no longer needed.
- Checks: `fit`, `look`, `upright`, `sideways`, `tablet`; 1180, 1280, 1400, 1600 and 1920 px wide.

## 4. Install window

- One system picker, the command, a full-width **Copy command**, and the numbered keys for that
  system. After copying, the button says so.
- **No terminal button.** Browsers have no common link that opens one: only some terminal apps
  register their own, and none is found on a plain Windows. A helper file to download would draw
  a warning. Say nothing about it on the page.
- Sensitivity: "the recommended one", **Change it**, and the note marked with an asterisk.
- The separate files and folders stay, folded under "Or save the files yourself".
- With a changed sensitivity the command can't install it. Keep today's sentence that says so.
- Files: `downloads.js`, `index.html`; checks in `test_downloads.mjs` and `browser_files.py`.

## 5. The WASD modifier

**What the layouts have**, all sixteen: on Base's left stick edge, an empty binding named
`WASD Modifier` ([scaffold](../resources/Steam%20Input%20JSON%20Structure.md#user-defined-wasd-modifier-scaffold)).
It is a Soft Press, inverted, threshold 26610 of 32767 (81%), style 2. W, A, S and D start at a
deadzone of 13276 (40.5%).

### WM2 — optional WASD modifier, tested 2026-12-29

The Steam VM test assigned keypad asterisk to the empty left-stick slot in a temporary layout.
The shipped slot sends no key. Style 2 matched Aggressive by timing. Measured extra waits for
styles 0 through 5 were approximately 0, 0, 40, 70, 100 and 60 ms respectively.

At rest the key was up. The inverted region began just off centre (about 12% of raw travel),
before WASD at 13276/32767, and ended at 26610/32767. Centre-to-edge pushes of 4, 20 and
40 ms skipped the modifier. At 60 ms it appeared briefly at 46–54 ms. In an 800 ms push it
started at 142 ms, W started at 394 ms and the modifier released at 701 ms. Returning to the
region for 40 ms engaged the modifier again. A snap to centre skipped it.

With touch and motion starting together the test key briefly released at about 155 ms and
returned at about 195 ms. Resting the thumb first for 500 ms avoided the interruption.
These are observations from the earlier Steam session, not guarantees about physical devices.

**Then on the page:** a ring in the left stick for the zone, faint at rest, lit while the modifier is
on, and dark through a quick flick. The lookup card lists "WASD Modifier: empty" with a link to the
Guide. A layer that binds or blocks the edge shows no ring. The compiler
(`steam_layout/demo_compile.py`) has to keep the empty binding's name, its style and threshold. The
page's words are checked against the Python labels (`tools/demo_labels.py`), so both need the slot.

## 6. Guide

- `#guide` is the page, `#sensitivity` still opens its Sensitivity part, and each part can be
  linked to. The contents list stays at the side on a wide window and is one row on a phone.
- Parts: which layout, gyro and turning, WASD modifier, modes, sensitivity, controllers and Steam
  (the generic controllers' setting is there). The wording is in the wireframe.
- **WASD modifier** has its drawing beside the words: a stick to lean, "Push slowly" and "Flick to the
  edge". Slowly, the ring lights and the modifier joins W. Flicked, it stays dark and only W is
  pressed. It uses the playground's own stick and the measured time, not a copy with made-up numbers.
  (The wireframe's flick is an illustration.)
- "Show me" plays the matching gesture in the playground.
- Facts, checked by the scenario tests TR3 to TR8: with nothing held, the right stick's edge
  turns the gyro off and speeds the turn up in two steps. With a fire button held it speeds up
  and the gyro stays on. With a modifier held it doesn't speed up.
- Numbers come from the layout that is up, never written into the page.
- Sensitivity itself (sums, files, sliders) doesn't change. A new script goes in `SCRIPTS` in
  `release_manifest.py` and `platform/server/request.rs`. `browser_sensitivity.py` moves with it.

## 7. In Steam

- Descriptions in `steam_layout/controllers.py`, for each controller, gyro and variant, on the
  pattern in the wireframe. Alternative names L1/R1 as the mouse buttons and L2/R2 as the
  modifiers. The Edge and generic ones don't speak of a thumb on a stick. The Edge keeps its
  touchpad and Mute, and the generic one its back buttons.
- Look at one in Steam: is all of it shown? Shorten it if not.
- The slot keeps its name, `WASD Modifier`.
- Nothing else may differ from the last snapshots. Then `python3 -m tools.audit_build`, the whole
  suite, and a release of all four controllers, by [docs/publishing.md](../docs/publishing.md).

## Order

1. Flicker, then Touch mode
2. Top bar
3. Install window
4. WASD modifier: the measurements, then the drawing
5. Guide
6. Steam's texts and the release

1 to 3 can go live without the rest. WM2 measurements are recorded above.

## Before it is done

- Every check in `web-app/AGENTS.md`, on all four controllers. A failure is compared with the
  version before, and reported.
- Pictures of each part, on a desktop and a phone, shown to the author before a push.
- **Open from the last release:** `web-app/scripts/test_demo_compile.py` has a small fix that isn't
  committed. Without it GitHub's `web` job stops before its browser checks. Keep it.
