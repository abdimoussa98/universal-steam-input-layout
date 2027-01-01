# Guide and Playground

In the [viewer](https://layout.champloo.dev/), select **Change** to pick a controller, gyro setting and button layout. Select **Close** when you’re done. Open **Guide → Show lessons → Gestures**. To try Gamepad from Base, expand **Stateful layers** and choose **Select + L3** or **Start + R3**. Press **Play**. The controller shows the inputs in order, including when to release them. You can follow the same sequence yourself in Playground.

![The Gamepad lesson in Guide with the left entry selected](guide/gamepad.png)

## Finding a lesson

Playground and Guide share a header up to 1600 CSS pixels wide. Guide centers the lesson in one column up to 760 px wide. On any screen, choose **Show lessons** under the layout selector. The list opens above the current lesson. Choose **Hide lessons**, select a lesson, tap outside or press Escape to close it. Rotating the phone closes the list and keeps your place.

Select **Show lessons** again to see the current shortcut highlighted. You can browse other groups without changing the lesson or restarting the example.

![Gamepad, right entry with the list closed](guide/lesson.png)

![The same player below the open lesson list](guide/lessons.png)

Use **Show** or **Hide** to open or close a group. You can tap anywhere on its row. Only the current lesson gets a filled background. A single entry such as Gyro Cursor is one target including its shortcut. Paired entries have a plain heading and separate buttons. Browsing, closing a group and resizing all preserve the player. Opening a different gesture starts it paused. The **Previous** and **Next** controls and step bars let you inspect each input. Restart returns to the beginning.

- **Stateful layers** stay active until you exit. The lesson shows entry, use and exit.
- **Held layers** follow a held control. The two Center Click entries show their different outputs.
- **Button gestures** starts with the physical button or ordered pair. Compare **Tap**, **Tap, then hold** and **Hold**. For a pair, keep the first button down and vary the second. Follow the related lesson to see the full layer in use. Back restores the previous gesture, step and speed.
- **Trackpad gestures** shows the swipes, scroll entries and mouse travel available on the selected layout. **Trackpads** opens the exercises for that device.
- **Sticks** covers the WASD modifier on the left and the two turning ramps on the right. **Sensitivity** changes the draft used for the graphs and the download. Reloading restores the release values.

The Guide and Playground sliders each start at **1/8×** and offer 1/64×, 1/32×, 1/16×, 1/8×, 1/4×, 1/2× and 1×. Changing demonstration speed leaves the live controller running at real time. Playground retains its manual Click or Touch selection.

## Ways out

The step bar fills in mint while you enter or use a layer and in rose while you exit. The bright red outlines show the action being demonstrated. The quieter outlines show other choices. Two outward arrows mean **push both sticks out together**.

Find **Ways out** below the controller and its controls. Hover or focus a row to see its inputs. Select the row to inspect it. If there are several buttons or pairs, choose one. The arrow points to the destination. For a temporary hold, the smaller line explains where you return on release.

- In Guide, selecting a row pauses the lesson. **Play exit** tries the selected action from the start of that exit step, then returns to the paused lesson. Use the main **Play** button to continue the original demonstration.
- In Playground, **Play** performs the exit on the current layer. **Manual** means the input is controlled by a real hand.
- **All exits** or Escape returns to the list. **Hide** closes it.

### Try Held Gyro Cursor

Open **Held layers → Held Gyro Cursor** and choose the left or right modifier. Skip to the first exit step. Keep the original modifier down for the first four options.

| Choice | Result |
| --- | --- |
| Both sticks | Push both sticks out together. Mod 0 or Mod 1 stays on. |
| Face buttons or D-pad | Press one face button or D-pad direction. Choose the button to see its output. The original modifier stays on. |
| Menu buttons or stick clicks | Press one of the four named controls. Its binding fires and the original modifier stays on. |
| Hold the opposite modifier | Mod 2 takes over while both are held. Release the second modifier to return to the first. A quick tap can toggle Gyro and bring Held Gyro Cursor back. |
| Release the original modifier | The modifier also ends. These examples return to Held Gyro on Steam Controller and Steam Deck, or Gyro on DualSense Edge and Generic. |

![Steam Controller showing the two-stick exit and the other choices on mobile](guide/exits.png)

The button names follow the controller. In this DualSense Edge example, pressing **Cross** sends **H**. The next exit step explains how to leave **Mod 1**.

![DualSense Edge with Cross selected in the one-button group](guide/edge-exit.png)

## What changes with the layout

Each family has four layouts covering Always and Hold gyro with Default and Alternative buttons. The counts include each named shortcut or timing choice individually.

| Controller | Choices per layout | Trackpads | Stick touch |
| --- | ---: | --- | --- |
| Steam Controller | 52 | Left and right exercises | Both sticks, including Held Gyro |
| Steam Deck | 52 | Left and right exercises with Deck geometry | Both sticks, including Held Gyro |
| DualSense Edge | 37 | [One touchpad](guide/touchpad.png) with four swipes and directional presses. Mute sends Middle Click. | No touch gesture |
| Generic | 33 | No pad lessons | No touch gesture |

**Always** and **Hold** determine when aiming starts in the Gyro layer. A physical device needs a gyro to provide real motion. The [right stick lesson](https://layout.champloo.dev/#turning) shows the rule for your selected layout.

| Controller | Always | Hold |
| --- | --- | --- |
| Steam Controller and Steam Deck | Touch or deflect either stick. | Touch either stick and hold any bumper or trigger. Deflection alone does not count as touch. |
| DualSense Edge and Generic | Enter Gyro to start aiming. | Hold any bumper or trigger. |

**Held Gyro** is a separate shortcut on the two Steam devices. Double tap a stick and keep your thumb on it. On Edge, Create, Options and Cross name physical inputs. The output can still be Xbox A.

Gyro moves the drawing smoothly. Gyro Cursor applies a minimum movement threshold, so small movements accumulate before a visible step. Playground’s Motion panel reports the underlying movement. The Guide uses the same tilt behavior. Its demonstration is isolated from any hands on the live controller.

### Swipes and clicks

In Playground, select **Touch**, start near the middle of the left pad and swipe up. Tab lights on the keyboard. The bottom caption changes from Backspace to **Lift to release**. Reversing direction keeps Tab until you lift. The other directions send Enter (right), Backspace (down) and Escape (left).

![Actual Playground swipe with Tab held and one release caption](guide/swipe.png)

In **Click**, the center wins when the thumb overlaps center and edge. Center Click holds Caps Lock on the left pad or Middle Click on the right. Starting on the edge selects Arrow Keys or Mouse Buttons. You can change direction on that pad without switching into Center Click until you lift.

A connected thumb starts on the combined map. Resting for 180 ms previews a click. Purposeful movement retracts the cross. The left pad draws a dotted swipe line. The right pad follows mouse travel with a ring. The [Playground reference](../web-app/README.md#try-it) lists the movement thresholds. These previews leave the layout in charge of the binding.

On the right pad, tap anywhere and lift, then touch and hold either end within 150 ms. Both ends light during the window. Circle to scroll. Try **Middle** in the exercise to see why that second contact stays in mouse movement. Lift before starting again.

![Steam Deck right trackpad exercise with Circular Scroll active](guide/deck.png)

### Sticks and sensitivity

The left stick exercise temporarily supplies a walk key to demonstrate the unassigned WASD modifier slot. Compare a slow push with a flick. In Playground the modifier zone appears during eligible left-stick movement. Moving the left stick alone never starts a turning ramp.

In **Sticks → Right stick**, choose **Base** or **Gyro**. Compare a push to the edge with a button held **before** you reach the edge. Default uses L2 or R2 for mouse buttons and L1 or R1 for Mod 0 or Mod 1. Alternative swaps those pairs.

| At the right stick edge | Base | Gyro |
| --- | --- | --- |
| Stick only | 150% → 200% → 250% | Same ramps. Always pauses aiming during both ramps. Hold is already off. |
| Mouse held | Both ramps | Both ramps. Aiming continues if the activation conditions above are met. |
| Mod held | 75%, half speed. No ramps. | 150%, normal speed. No ramps. Held Gyro Cursor can also activate. |

These are the released horizontal stick settings across all 16 layouts. Ramp 1 starts at the edge. Hold there for 250 ms to reach Ramp 2. Ease back to leave the ramps. The outer dead zone determines where the normal curve reaches full speed independently of this trigger.

![Right stick comparison in the Guide](guide/turning.png)

**Sensitivity** shows both modifier values beside the right stick setting. Edits update the comparison and Download using Steam’s rounding and limits. Save a customized file before reloading to keep your changes.

### Reset Playground

Use **Reset Playground** above the controller to return to Base. It releases simulated inputs, stops exit playback, clears timers, motion, outputs and history, resets the binding lookup and reopens Ways out for the next layer. It restores Click, turns Keep held off, centers the drawing at 100% and returns simulation speed to 1/8×. A short “Playground reset” message confirms the action.

Your layout, live connection, calibration, Guide progress and sensitivity drafts stay in place. Connected input still plays at 1×. A button held on a physical controller can reappear on its next report.

## Shared modules

All paths below start in [web-app](../web-app). A lesson supplies physical inputs. The engine computes active layers, outputs, contacts and motion. Separate sessions prevent a demo or exercise from touching the Playground’s state.

| Owner | Responsibility |
| --- | --- |
| [Layout and view](../web-app/src/playground/view.rs), [recipes](../web-app/src/playground/recipes.rs) and [list](../web-app/src/playground/recipes/list.rs) | Expose the selected layout, sensed controls, aim button, labels, recipe IDs, choices and ordered steps. Pad presence and stick contact are evaluated independently. |
| [Session](../web-app/src/demo/session.rs), [walk](../web-app/src/playground/walk.rs), [hardware](../web-app/src/playground/hardware.rs) and [pad intent](../web-app/src/playground/pad_intent.rs) | Dispatch each timestamped report, including a lift between frames. Reconstruct contact history on seek. Only simulated time scales. |
| [Pad exercise](../web-app/src/playground/pad_lesson.rs) and [illustration](../web-app/web/pad-lesson.js) | Sample a thumb path or direct drag in an isolated engine. Pass source, time, position and pressure through `pad_contact`. Draw the returned contact, capture, timer and wheel. A fresh exercise clears prior contact. |
| [Guide](../web-app/web/guide.js) and [app](../web-app/web/app.js) | Build one tree and one selected path for both presentations. Keep disclosure state separate from selection. Only navigation writes history. A missing choice falls back to an available lesson with an explanation. |
| [Controls](../web-app/web/controls.js) and [style guide](web-app-style.md) | Share picker placement, disclosure actions, native summaries and speed controls. |
| [Route discovery](../web-app/src/playground/routes.rs) | Simulate exits from the current Playground state or the start of each Guide exit step. Preserve control IDs, action type, output, temporary layer and settled stack. Keep each step’s choices stable until the next step. |
| [Scenes](../web-app/web/scenes.js), [Ways out](../web-app/web/ways-out.js) and [cues](../web-app/web/cues.js) | Both pages use one `ExitPanel` for rows, details, keys, focus and explicit execution. Cues supplies physical names, grouping, outlines, directions and the destination SVG. Scenes borrows the drawing for an isolated `Demonstration.branch` and restores the paused player. Playground validates the live route revision before executing. A layout change releases the old demo and resets its drawing. |
| [Controller](../web-app/web/controller.js), [art](../web-app/web/art.js), [paint](../web-app/web/paint.js) and [pad map](../web-app/web/pad-map.js) | Use one model and renderer for both pages. Keep drawing references unique. Each pad caption slot has one owner through transitions. Reset outstanding animation on replay and seek. |
| [Sensitivity](../web-app/web/sensitivity.js), [panel](../web-app/web/sensitivity-panel.js) and [writer](../web-app/web/sensitivity-file.js) | Calculate once from layout values and the current draft. The right-stick illustration and downloads use those values. |

### Add a lesson

1. Start from a released layout and reproduce the input in Playground. Record the expected output and release behavior independently. Test a layout where that input is unavailable.
2. Add the timed physical sequence in `src/playground/recipes/`, then give it a stable ID and any named choices. Gate it on available bindings. Keep short Hold entries linked to the same full recipe.
3. Map any new choice keys in `web/guide.js`. Use `#gestures/<group>/<lesson>/<choice>` for a variation, for example `#gestures/stateful/gamepad/right`. Keep the ID independent of display text and runtime index. Preserve existing URLs when adding or reordering choices.
4. Reuse the shared stage and controls. Use `aria-expanded` for an open section and `aria-current` for the current lesson. Keep phone targets at least 44 CSS pixels tall. Check keyboard dismissal, focus return, history, a controller switch during playback and a stale link.
5. Update the expected inventory and independent assertions in the checks below. Recapture affected screenshots and review the resulting clips before publishing.

## Reproduce the checks

Build from the repository root with the [viewer toolchain](../web-app/README.md#build-and-validate). The full build compiles the current releases into the bundle. The recording tools also need Python packages `playwright`, `imageio-ffmpeg`, `numpy` and `pillow`, a local Chrome installation and Playwright WebKit. Keep the recording directory outside the repository. Use a new directory for each build so a resumed run cannot reuse older clips.

```sh
python3 web-app/scripts/build_web.py
python3 web-app/scripts/check_guide.py
python3 web-app/scripts/capture_guide.py
python3 web-app/scripts/record_guide.py ../guide-clips --jobs 4
python3 web-app/scripts/review_guide.py ../guide-clips
```

[The screenshot manifest](guide/captures.json) records viewport, release version, source layout SHA-256 and PNG SHA-256. The swipe capture drives the Playground with the mouse. Guide captures use the actual page, selected layout and player.

The recording run enumerates 696 choices across 16 layouts at 1200 × 900 and 390 × 844. It samples the player at 20 fps at 1× and compares engine state with an isolated 1/8× reference at equivalent input times. Each MP4 has a JSON timeline. Review decodes every frame, checks for missing movement and stuck output, compares desktop and mobile timelines and tests known results such as Tab and Caps Lock. Open `index.html` beside `review.csv` for paired videos and step samples. Inspect the selected frames and replay any questionable clip. The timings come from a controlled clock. Device latency and actual Steam scheduling require separate physical testing.
