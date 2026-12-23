# Layout playground

A browser playground that runs the released Steam Input layouts. You need no
Steam and no controller: play with the mouse, a touch screen or the keyboard.
Choose Ibex, Neptune or DualSense Edge, Default or Alternative. The title shows
the **bundled version**; Details adds its release tag and source hash. The
playground never sends keys or mouse events to other applications.

Three panes sit side by side from 1,180 px wide and stack below that:

- **Now** (left): the layer stack, top first, with what put each layer there; the
  timers now running; and **Watch a gesture**, which plays the layout's gestures
  by itself.
- **The controller** (middle), with every binding as the stack resolves it right
  now. The timeline above it shows the modifiers' lifecycle: the tap, the window
  for a second press and how much of it is left, and what each next move would do.
- **What comes out** (right): keys, pointer, scrolling, typed text and gamepad
  axes, and a trace of what each input did and which layer it came from.

Every forecast and label is read from the same engine that runs the input. "If you
press now" is answered by pressing it on a copy of the engine, not by a table.

## Try it

Start it with `python3 overlay/scripts/serve_web.py --open` (see
[Build and validate](#build-and-validate) for the first build).

| Control | Mouse or finger | Keyboard |
|---|---|---|
| L1 / R1, L2 / R2 | Press | Q / P, 1 / 0 |
| Left stick, click, touch | Drag the knob, press its label, **Touch** | W A S D, X, Z |
| Right stick, click, touch | The same | Arrows, M, comma |
| D-pad, face buttons | Press | T F G H, I J K L |
| Select, Start | Press | V, N |
| Back buttons, DSE mute | Press | 3 4 7 8, 5 |
| Pads | Drag to touch; right-drag or Shift to click | |
| Keep a button held | Right-click it; right-click again lets go | |

- On a touch screen several fingers play at once, so chords need no latching.
- Point at a control to see its binding and the layer that owns it. A blank
  control has no binding there: it is blocked or its source is disabled.
- **Tap a modifier** and watch the timeline: the window for a double press runs
  down while you can still use it. **Slow motion** stretches time up to 10×,
  timers and output together. Pause, Next event and Replay step through it.
- **Circular scrolling**: touch the right pad briefly and lift, touch the top or
  bottom within the window, then circle.
- **Cursor Gyro**: hold Select, click R3, let go of both, then hold the right
  stick's touch on Ibex and Neptune. Drag the block under the controller to tilt.
- Modes change only through the layout's gestures: Start + L3 is Steering,
  Start + R3 is Gamepad, and the same gesture leaves again.

## Controller input

**Connect controller** uses the existing WebHID adapter for wired/wireless
Steam Controller 2 and the Steam Deck's built-in controller. Choose the connected
device in the source selector; Mouse and device input remain separate. HTTPS or
localhost and a browser with WebHID are required. Normalized Gamepad devices are
also selectable, but that API cannot provide pad contacts, capacitive touches,
grips or gyro. Unsupported signals remain unavailable.

Ibex/Deck IMU axes, scales, timestamps and grip bits follow the pinned SDL 3.4.18
protocols and have synthetic-report tests. Calibrate at rest removes a stationary
bias. Physical device/browser acceptance is still required; synthetic tests do
not establish live hardware accuracy. The optional native companion supplies
sampled input to the browser and retains its existing executable/pairing URL.

## Fidelity

Digital execution follows the repository's documented simulator assumptions:
ordered layer operations, inheritance/blocking, held-input rebinding, delayed
and repeating activators, chord interruption, release ownership, mode shifts and
the existing native Gamepad Long/Double Press exceptions. Stick rings, pad halves and
soft presses answer to a position by the layout's own thresholds.

It is checked against the Python simulator in two ways, natively and in WASM:

- Written traces of each gesture (`tools/demo_traces.py`).
- Random play (`tools/demo_fuzz.py`): seeded sessions of presses, touches and waits
  on all six layouts, comparing stack, held outputs and events after every step. A
  small set is committed as a fixture; a wider run takes a minute.

Both share the simulator's assumptions about Steam, listed in
[Steam Behaviour Assumptions](<../resources/Steam Behaviour Assumptions.md>). Agreement proves
the playground plays what the simulator plays, not what a real controller does.

Analog response remains a **browser approximation**, explicitly listed in
Details. The JSON does not specify Steam's complete transfer functions/defaults.
The gyro movement gate accumulates motion, as described in
[Valve's input-source documentation](https://partner.steamgames.com/doc/features/steam_controller/input_source_modes).
The exported threshold's exact physical scale, precision response and haptic
cadence still need device comparison. The threshold number is shown in demo
output units; the optional threshold tick is explanatory feedback, separate
from layer-change beeps and physical haptics. Circular scrolling uses the
exported `scroll_angle` with a documented tenths-of-a-degree demo convention.
A flicked pad glides on by its friction setting, with estimated times.
Pointer acceleration, response curves and OS key composition are not
claims of pixel-for-pixel Steam or operating-system equivalence.

## Build and validate

```sh
python3 -m tools.compile_demo             # latest immutable tags, all six layouts
python3 -m tools.compile_demo --check     # reject stale generated data
python3 -m tools.demo_traces              # regenerate Python reference traces
python3 -m tools.demo_fuzz                # regenerate the random-play fixture
python3 overlay/scripts/build_web.py     # compile releases, Rust/WASM and downloads
python3 overlay/scripts/serve_web.py --open   # run it here, under the container's headers
```

Full Git history/tags and the existing Rust/WASM toolchain are required. Unknown
commands, modes, activators and setting names fail compilation. Source JSON/VDF
files are never edited by the compiler. The web build compiles the same releases
it bundles for downloads. The download dialog can offer a newer release, and
explicitly distinguishes it from the demo's version.

Run the checks in [AGENTS.md](AGENTS.md), including the packaged browser suite:

```sh
python3 overlay/scripts/browser_smoke.py --bundle overlay/dist --webhid
docker run --rm --platform linux/amd64 --shm-size=1g \
  -v "$PWD/overlay:/work/overlay:ro" keybind-browser-check:155
```

Normal browser tests use **zero extra WebDriver delay**. The 650 ms latency stress
run remains optional. Gesture scenarios control the browser's monotonic clock
and wait for each real frame, so slow rendering cannot turn a 60 ms tap into a
hold. They assert input timestamps at 1×/10× and include a 200 ms slow-frame
regression. Playback checks also control this clock so driver latency cannot
expire the pending event before Pause or finish replay before it is observed.
The suite runs under the container's security headers and fails on any blocked
request; its parts run in parallel browsers (`--jobs`, `--part`).
The suite also checks all six layouts' gesture outputs, timeline
phases and geometry, the trackpad explorer, and 320/390/700px mouse controls.
Laptop checks also keep the gamepad, gyro and output preview on screen together;
visible output and threshold-meter checks run against the real rendered app.
The fixture does not change the packaged app or its layout timings.
An additional Rust/WASM regression checks inheritance against the Python source
layout audit for every declared layer: 2,642 family-chain stacks and 134,788
binding lookups across the six bundled layouts. This covers binding ownership,
explicit blocks, and mode barriers, not every timed or stale-stack combination.
Regenerate its source-derived fixture with `python3 overlay/scripts/demo_inheritance.py`
after refreshing the catalog; the web build also refreshes it for release builds.
Use `--driver` and `--browser-binary`
to select matching local executables. Deployment remains at the existing URL;
see [deploy/README.md](deploy/README.md).

## Desktop overlay deprecation

The desktop HUD, click-through window and global mode hotkeys are deprecated.
Windows and macOS executables now start the input-only companion. CI retains
both native adapter checks and publishes helper binaries, without desktop HUD
packaging. Historical UI/gesture code remains for compatibility and regression
tests; [README.legacy.md](README.legacy.md) and `scripts/browser_legacy.py` record
the retired manual-reference product. The browser restores its illustrated
presentation using the executable layout engine, without legacy gesture inference.

The `overlay/`, executable, WASM and container identifiers remain compatible with
existing deployments. Renaming them is a separate migration, not a prerequisite
for using the browser product.
