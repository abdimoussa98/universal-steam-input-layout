# Layout playground

A browser playground that runs the released Steam Input layouts. You need no
Steam and no controller: play with the mouse, a touch screen or the keyboard.
Select **Change** in the layout bar to choose Steam Controller, Steam Deck,
DualSense Edge or a generic controller. Choose Always or Hold for gyro and
Default or Alternative for buttons. **Close** keeps your choices.
The selected release determines the bindings. The playground never
sends keys or mouse events to other applications.

- **The controller** in the middle says on each control what it does right now: a tap on the control's face, a
  hold under it. A label wears the colour of the layer it comes from. A stick says what clicking does and,
  under that, what touching does; the brighter one is in use. A pad says on its edge what touching or swiping
  does, and on the cross inside what clicking does. A small outlined tag is the control's own name, such as
  L4 or A. A held button shows what it sends now, and a line round it runs down with its timer. **Size** makes it larger.
- **Stateful Layers** shows the current mode, including Base and Menu. Hold Select and Start together to enter Menu.
- **Held Layers** highlights every active hold. Click a layer to perform its gesture and keep it held. Click again to release.
  Steam Controller and Steam Deck also show Held Gyro (tap a stick and rest on it), Circular Scroll (tap the right pad
  and touch either end), Arrow Keys (press the left pad edge), Mouse Buttons (press the right pad edge), and Center Click
  (press either pad center). Choose Caps Lock or Middle Click within Center Click. DualSense Edge arrows use a mode shift.
- **The bar over the controller** shows a press as it runs: how long until a tap
  becomes a hold, the window for a second tap, and what each way on would do.
- **Outputs** show what the game receives. Point to a control to compare its bindings
  across layers. Click a keyboard key to see ways to press it.
- **[Guide](../docs/guide.md)** uses the selected layout and the Playground controller.
  In **Sensitivity**, compare Aimlabs sensitivity, RWS, the precision zone and stick settings.
  You can untie the zone or the stick. Holding Mod 0 or Mod 1 blocks both turning ramps.
  The stick uses half speed in Base and normal speed in Gyro. See [Sticks and sensitivity](../docs/guide.md#sticks-and-sensitivity).
  They go into the layouts you download, under a name and title that say what you changed. Nothing changed gives the original.

Every label and forecast is made by doing that press on a copy of the engine that
runs your input, not by a table.

## Try it

Start it with `python3 web-app/scripts/serve_web.py --open` (see
[Build and validate](#build-and-validate) for the first build).

**Guide → Trackpads** has separate left and right lessons for Steam Controller and
Steam Deck. Press a diagram or scrub the example to compare the held layer with
the output. **Center Click** names the shared held layer in the viewer. It sends
Caps Lock on the left and Middle Click on the right. The original Steam Input
layer titles and bindings are unchanged. Exercises run separately from live input.

Arrow keys and scroll labels use four glyphs in `web/arrows.woff`. To edit their
shape, change `scripts/build_arrows.py` and run it with FontTools installed.

The playground starts in **Click** on phones and desktops. Choose **Touch** to rest or swipe.
Both views show the compact pad at rest. When the active controller reports its own
thumb inputs, **Both** replaces the selector automatically. Disconnecting restores your last choice.

In Both, each trackpad starts compact and lights the prospective click label.
Rest for 180 ms to expand the click map. Moving more than 3% of a pad width
resets the wait. Once expanded, slow adjustments keep the map open.
The map retracts when travel from landing reaches 7% of the pad width **and**
speed reaches one pad width per second over the last 60 ms. Pausing then
keeps the map hidden until a press or lift. These thresholds only affect
the drawing. The layout still decides presses, swipes and Circular Scroll.
A left swipe locks its first direction until lift, even at low speed.

If a gamepad leaves pads or stick touch to the screen, the selector stays available
for those inputs. A single ring follows
your thumb and fills when you press. Swipe a left-pad label to send one key.
On the right pad, tap anywhere and lift quickly. While both ends are lit,
touch either end and keep that touch down to trace the dotted circle.
A second touch in the middle or at either side stays in mouse mode until lift.
In **Touch** and **Both**, a mint line runs down around the pad during the second-tap window.
**Click** only presses the mapped buttons.
The center wins the overlap on entry. An edge press stays directional through neutral
until lift. Guide → Trackpads illustrates all three cases. The views leave
connected controller input alone.

*Click* expands the map on hover, presses
and leans, and is never felt as a touch. *Touch* only feels a thumb there. Bumpers, triggers and back buttons work in both. For face buttons, the D-pad and stick clicks, choose Click. Generic controllers have no Touch mode.

| To | Mouse or finger | Keyboard, on the control in focus |
|---|---|---|
| Press | Click, or hold | Space or Enter |
| Keep a button held | Right-click, or **Keep held** and then the button; again lets go | Shift + Space |
| Lean a stick, press a pad | *Click*: drag the stick, click the pad; right-click leaves a stick there | Arrows; Space clicks |
| Swipe a pad | *Touch*: drag on it, or use two fingers on a laptop. To scroll with the right pad, tap anywhere, lift, then touch the top or bottom within 150 ms and circle | Arrows |
| Aim with the gyro | *Touch*: double tap a stick, and the thumb stays until the next tap. Then drag the body | Space twice |
| Tilt while gyro is active | Drag the body. On a phone, use *Touch* or a second finger | Arrows in the motion card, Shift rolls |

- **On a phone** a finger beside a small key means that key, and Keep held lets one hand hold
  a button and press another. Turned sideways, several fingers play at once.
- **Tap a modifier** and watch the bar: the window for a double tap runs down while you can
  still use it. The page starts at an eighth of full speed, which slows the layout and its
  timers together. **Speed** and **Size** sit below the controller. A connected controller
  runs at full speed. Layout sounds start once the browser allows audio after an interaction.
- **[Reset Playground](../docs/guide.md#reset-playground)** above the controller clears the simulation,
  returns to Base and restores Click, 100% size and 1/8× speed. Your selected layout, connection,
  Guide progress and download settings stay in place.
  The keyboard lights up live keys. **What happened** lists previous actions.
- **The brighter words** on a stick are what your hand does there, or, with no hand on it, what it reaches first: the clicks.
- **Stateful Layers** stay on. **Held Layers** follow the controls you hold. The bar only offers
  direct gestures. A hollow mark means a mode needs an exit first. Gray marks indicate unavailable holds.
- **Center Click** offers **Caps Lock** on the left pad and **Middle Click** on the right.
  Select either in Held Layers. The green button shows the active binding. Select it again to
  release the simulated press. On a connected controller, lift the thumb that made the press.
- **Ways out** lists gestures and their destinations. Use **Show** or **Hide** to expand or collapse the list and its groups. Hover, focus or touch a row to preview it.
  Click the row or press Enter or Space to play it once in Playground. On touchscreens, tap **Play**
  to run it. Sliding between rows only previews them. Release physical controls yourself.
  In Steering, try the left stick all the way up or down when the arrows show that exit.
- **Guide** opens on **Gestures** and remembers the selected topic while you move between pages.
  The read-only player uses the Playground controller with an independent input session.
  On desktop, select **Show** on a group in the sidebar. On mobile, tap **Show lessons** below the layout selector.
  Closing the menu leaves the same player in view. Each new shortcut starts paused.
  Both speed sliders start at 1/8× and have seven stops from 1/64× to 1×.
- **Button gestures** groups Tap, Tap, then hold, and Hold by physical control. For an
  ordered pair, hold the first button and vary the second. The Hold shortcut links to the
  corresponding layer lesson. Back restores the previous shortcut, step and speed.
- **Trackpad gestures** covers directional swipes, circular scrolling and mouse movement
  where supported. Find Arrow Keys, Mouse Buttons and both Center Click actions under Held layers.
- **Gamepad** has two entries from Base. Hold Select and click L3, or hold Start and click R3.
  Release the stick before the menu button. On DualSense Edge these buttons are Create and Options.
  To leave Gamepad, either menu button works with either stick.
- **Sticks → Left stick** illustrates the WASD modifier. **Right stick** compares
  the turning ramps with no button, a mouse button or a modifier held. Its graph
  follows your temporary Sensitivity settings.
- **Trackpads** follows the selected device. The Edge has a single Touchpad lesson
  with four swipe links. Generic controllers omit this section.
- **Reloading** restores the layout's own sensitivity and bindings, resets Size to 100% and
  returns the simulated controller to 1/8×. Use Download to keep a customized file before reloading.
- **Motion** shows yaw, pitch, roll, their rates and the active minimum movement threshold.
  The shared controller turns smoothly in Gyro and in visible steps in Gyro Cursor.
  The drawing groups small threshold crossings for visibility. The sensor readings and
  pointer output keep their original precision. With gyro off, the drawing levels and ignores tilt.
- The **WASD Modifier** mark only appears while using the left stick on a layer with that slot.
  The released layouts inherit the empty slot from Base in Gyro and Steering.

## Controller input

The on-screen controller works even when the browser lacks gamepad support. If the browser blocks gamepad access, the status above the viewer explains how to keep using the layout.

Press a button on any controller and it plays, at full speed, on its own screen if it has one. The one used
last plays. What it lacks, or a browser doesn't pass on, is greyed out and left to the mouse. **Connect a
controller** reads all of a Steam Controller 2, a Steam Deck, a DualSense or a DualSense Edge over WebHID, with its
pads, touches, grips and gyro: once, on HTTPS or localhost. After that it connects by itself, but a Steam Controller
on Linux has to be chosen again each time. An 8BitDo that a browser on Linux or a Mac doesn't know plays all the same. **Not picked up?** finds one that macOS
hides, such as an 8BitDo on a cable, over USB. A look at another screen or a click on a layer puts it down until its next press.

The reports, gyro scales and clocks follow the pinned SDL 3.4.18 and have synthetic-report tests. **Calibrate**
at rest removes a stationary bias. Made-up reports don't prove live hardware. The optional native companion supplies
sampled input to the browser and retains its existing executable/pairing URL.

## Fidelity

Digital execution follows the repository's documented simulator assumptions:
ordered layer operations, inheritance and blocking, held inputs that change
layer, delayed and repeating activators, chord interruption, release ownership
and mode shifts. Stick rings, pad halves and soft presses answer to a position by
the layout's own thresholds.

It is checked against the Python simulator, natively, in WASM and on the page:

- **Labels** (`tools/demo_labels.py`): the simulator taps and holds every control
  in 69 to 77 states of each layout, with each other button held too. The words
  read off the drawing in a real browser, by where they stand, must say the same.
- **Ways out** (`tools/demo_exits.py`): what ends each layer, by trying every control.
- **Written traces** of each gesture (`tools/demo_traces.py`).
- **Random play** (`tools/demo_fuzz.py`): seeded sessions of presses, touches and
  waits, comparing stack, held outputs and events after every step.

Both share the simulator's assumptions about Steam, listed in
[Steam Behaviour Assumptions](<../resources/Steam Behaviour Assumptions.md>). Agreement proves
the playground plays what the simulator plays, not what a real controller does.
One case the simulator can't play: a layer that takes itself off at once, as the
gyro ramps do just inside the right stick's edge. Here that takes a frame a turn.

Sticks, pads, gliding and gyro are a **model**: the layout file doesn't say how
Steam turns a movement into pixels, or how large a gyro step is. Directions follow
the hardware's axes; distances are estimates. The threshold of Gyro Cursor gathers motion as in
[Valve's input-source documentation](https://partner.steamgames.com/doc/features/steam_controller/input_source_modes).

## Build and validate

```sh
python3 -m tools.compile_demo             # latest immutable tags, every layout they hold
python3 -m tools.compile_demo --check     # reject stale generated data
python3 -m tools.demo_traces              # regenerate Python reference traces
python3 -m tools.demo_fuzz                # regenerate the random-play fixture
python3 -m tools.demo_labels              # regenerate what every control does in every state
python3 -m tools.demo_exits               # regenerate the ways out of every layer
python3 web-app/scripts/build_web.py     # compile releases, Rust/WASM and downloads
python3 web-app/scripts/serve_web.py --open   # run it here, under the container's headers
```

Full Git history/tags and the Rust/WASM toolchain are required. Unknown commands, modes,
activators and setting names fail compilation. The download dialog can offer a newer release.
The one-line install on it runs `install.ps1` or `install.sh` from the root of the repository, with the layouts of the latest
release. `node --test web-app/scripts/test_install.mjs` runs them against a make-believe Steam.

Read the [style guide](../docs/web-app-style.md) before changing any shared UI.
Run the checks in [AGENTS.md](AGENTS.md), including the packaged browser suite:

```sh
python3 web-app/scripts/browser_smoke.py --bundle web-app/dist --webhid
docker run --rm --platform linux/amd64 --shm-size=1g \
  -v "$PWD/web-app:/work/web-app:ro" keybind-browser-check:155
```

The suite serves the bundle under the container's security headers and fails on
any blocked request. Its parts run in parallel browsers (`--part`, `--jobs`):

| Part | Checks |
|---|---|
| `truth` | Every word on the drawing, in every state of every layout. Faults planted on the page must be reported. |
| `presses`, `pads` | A click on each word in the main layers, or a swipe for those on a pad, sends what the word says; a tap or a click is no swipe, the words for what is in use are the brighter ones, and a double tap and a circle scroll |
| `fit` | All of each controller is in view in windows of any size, and again when the window changes |
| `look` | Controls stand where they do on the real controllers; nothing overlaps, clips, is too small or too faint, and names keep clear of every key and edge, at four window sizes and in a wide font too |
| `upright`, `sideways`, `tablet` | The same on small and large phones and tablets, where every control is also big enough for a finger |
| `touch` | Real touches: beside a key, thumbs, a kept button, two at once, turning the phone; the drawing never moves under a finger |
| `ways-…` | The table of every way in: each kind of control by mouse, pen, finger and keyboard, to click and to touch, pressed and dragged |
| `page`, `layers`, `files`, `sensitivity` | Speed, size, timing, pause and replay, lookup, every layer and gesture, clicks that aren't felt, aiming, tilting, the downloads, and the sensitivity in them |
| `navigation` | All Guide topics by mouse and touch, browser history, keyboard highlights, page selection, pickers and Ways out |
| `scenes` and `scenes-…` | Every gesture line by line, its outlines against the simulator's ways out, and its room at every size |
| `policy`, `hid…`, `cable`, `players…` | What the page may not do; an 8BitDo on a cable in both of its modes; seven kinds of made-up controllers: their screens, every way in by them and by the mouse beside them, two at once, WebHID that comes back by itself, and an Edge read whole |

Gestures run on a clock the suite moves, so a slow machine can't turn a tap into
a hold. A Rust test also checks inheritance against the Python layout audit for
every declared layer; `python3 web-app/scripts/demo_inheritance.py` makes its fixture.
`--coverage` notes how much of each script ran; [coverage.json](coverage.json) holds what must. `--driver` and
`--browser-binary` select local executables.
To host the page, and what keeps the server safe: [deploy/README.md](deploy/README.md).

## Desktop overlay deprecation

The desktop HUD, click-through window and global mode hotkeys are deprecated. Windows
and macOS executables now start the input-only companion, which CI checks and publishes.
Historical UI/gesture code remains for regression tests; [README.legacy.md](README.legacy.md)
and `scripts/browser_legacy.py` record the retired manual-reference product.

The executable, WASM and container names stay, for existing deployments. The folder was `overlay/` until 2026-12-26, and dated records still call it that.
