# Plan: any controller plays, touch and click together, and tests that cover it

**Status, 2026-12-24:** all five steps are built. The Edge's own reader still needs a check on a real Edge. The author's answers are at
the end, and win over the text where they differ.

The author, 2026-12-24, asked for a plan on: any connected controller working on
every screen, the screen following the controller, a clearer trackpad, the Edge's
left menu button, sticks that can't be moved, a gyro that only counts when it is
on, and test coverage that is written down.

**In short:** press a button on any controller and it plays, on its own screen if
it has one. A trackpad shows clicks and swipes together and brightens the one in
use. A stick moves from anywhere on it. The gyro reads only while a layer has it on.

## What I found

| You said | What happens now |
|---|---|
| "I can't move the joystick" | With a mouse, pressing the cap clicks L3 and never moves the stick. Only the ring around it does. In Touch neither does. A finger can already do it from the cap. No test tried a mouse on the cap |
| An Xbox pad should work | It does, sticks too, but only after you pick it in the list beside **Connect a controller**. The screen never follows it, and the mouse stops working meanwhile |
| Resting on a trackpad should show touch | A connected Steam Controller already turns the pad over, for as long as the thumb is there. With no thumb it shows clicks |
| The controller tilts with the gyro off | The drawing turns, and the Motion card counts, in every layer. Only the mouse output waits for the gyro |

## The changes

### 1. Any controller, with nothing to choose

- **The first press connects it.** Browsers only reveal a pad once a button is
  pressed, so that press is the moment. The last controller used plays.
- **The screen follows the controller**, and keeps Default or Alternative:

| Connected | Screen | What plays |
|---|---|---|
| Steam Controller 2 | Steam Controller | Everything |
| Steam Deck | Steam Deck | Everything |
| DualSense Edge | DualSense Edge | Everything, once allowed (below) |
| Plain DualSense | DualSense Edge (question 2) | All but the paddles |
| Xbox, Switch and others | Stays where it is | Face buttons, D-pad, bumpers, triggers, both sticks and their clicks, Start and Select |

- **The mouse does the rest.** What a pad doesn't have (trackpads, touch, grips,
  gyro) steps back a little on the drawing, and the mouse still works there while
  the pad plays the rest. One line says what is missing.
- **An Xbox stick is never felt as a touch**, so it starts no touch layer. That is
  how a click behaves on the page already.
- **One click the first time** for the Steam Controller, the Deck and the Edge's
  trackpad, paddles and gyro: the browser has to ask you. After that they connect by
  themselves. Until then an Edge plays as a normal pad, on its own screen.
- **The Edge needs a new reader.** The page can't read its reports yet. It would
  follow SDL's, the source the other two use, and needs a check on your Edge.
- While Steam is running it may take the controller and offer an Xbox pad in its
  place. The page then sees an Xbox pad, and says so.

### 2. A trackpad that shows both

![Four states of one trackpad, and the Edge's Create sign](2026-12-24-controllers-touch-and-coverage.svg)

- Your second idea, and I think the better one: nothing flips, and the brightness
  says what your hand is doing. Both stay readable.
- It fits. Over every layer of all six layouts only five pairs ever share a
  place: an arrow with `Tab`, `Enter`, `Bksp` or `Esc`, and `Middle` with `Mouse`.
- With a controller, the thumb decides: resting brings the swipes forward, and
  pressing brings the clicks forward. With a mouse, which can't rest, **Click** and
  **Touch** still decide.
- It isn't the old trackpad again. That one had a cross of keys and a frame of
  words round it. Here both words share one place.

### 3. Sticks move from anywhere

- Press the cap and move: the stick leans. Press and don't move: L3. That is one
  rule for mouse, finger and pen, and the ring works as before.
- In Touch a stick still doesn't lean, as you asked before. The line over the
  drawing will say to choose Click for that.

### 4. The gyro reads only while it is on

You left this to me:

- **You can always turn the controller by its body**, to look at it.
- **The readings are off** until a layer turns the gyro on: the Motion card says
  "Gyro off", its bars are grey and at zero, and no mouse moves. When the gyro comes
  on they start from zero, so nothing jumps.
- **A drag that starts on a stick** turns the controller only in the double tap and
  hold that turns the gyro on. Before that it does nothing.

### 5. The Edge's left menu button

The sign is the right one, but its three lines float low in the box with nothing
under them. Proposed: the button itself under its rays, as in the picture. Its
partner stays.

### 6. The new triggers and bumpers stay

They are final. Nothing of the older ones is left in the page.

## Tests and coverage

The stick fault got through because each control was tested in one way only. So:

- **One table of every way in.** Each control (button, stick cap, stick ring,
  trackpad, body) × each way (mouse, finger, keyboard, each kind of controller) ×
  Click and Touch, with what must happen. The browser suite runs every cell. A new
  control or a new way in without its cells fails the suite.
- **Coverage, measured on every push** and shown on the run's page:

| Code | Measured with | Must stay at or above |
|---|---|---|
| Layout engine and page logic (Rust) | `cargo llvm-cov` | 90% of lines |
| The page (`web/*.js`) | Chrome's own coverage, over the browser suite | 90% of each file |

- The first step measures where we are. If a file is under 90%, it gets tests
  first, and no number may go down after that. The retired desktop viewer isn't counted.
- **Made-up controllers** for every kind in the first table: Xbox, DualSense, Edge,
  Steam Controller and Deck, plugged in, pulled out, and two at once.
- A fault you report gets a failing test before its fix.
- As now, the image is published without waiting for the tests. A red run is
  fixed at once.

## Order

Each step is pushed by itself, so you can test it:

1. Coverage measured, and the table of every way in, with the stick fault failing in it.
2. Sticks (3), gyro (4) and the Edge's button (5).
3. The trackpad (2).
4. Any pad plays, and the screen follows (1).
5. The Edge's own reader. This one needs your Edge.

## Decided by the author, 2026-12-24

1. **Which screen shows.** A controller with a screen of its own always brings that
   screen up. A similar one gets the closest, so a plain DualSense gets the Edge's.
   Any other stays on the screen that is up, the Steam Controller 2 at first, with
   what it can't reach greyed out.
2. **Brighter at rest is what is easiest to reach:** the swipes on a trackpad, where
   touching comes first, and the clicks on a stick, where a touch alone does nothing
   and the gyro takes a double tap.
3. **Sticks show touch and click together too**, as the trackpads do.

## Settled while building step 4

- A look at another screen puts a controller that has its own down, until its next
  press. A click on a layer does so with any controller.
- One controller that is there twice, as itself and as Steam's Xbox pad, plays once:
  what the page reads itself comes first.

## Settled while building step 5

- The page only reads from an Edge: its lights, triggers and settings stay as they
  are. A plain DualSense is read the same way and lacks only the four back buttons.
- Over Bluetooth, asking for its gyro's calibration makes it send full reports until
  it is switched off, as SDL does. A program that only knows the short ones may not read it until then.
- An Edge can report more often than once a millisecond, which is as fine as the
  layout counts. So a turn is passed on for whole milliseconds, and the rest waits
  for the next report.
