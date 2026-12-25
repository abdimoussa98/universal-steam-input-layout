# Plan: a clearer cursor gyro, one timer ring, gestures you can step through, and a faster page

**Status, 2026-12-24:** a plan, nothing built. Three [questions](#questions) for the
author at the end.

The author's nine points after using the page with an Ibex and an 8BitDo 2C, each
replayed on the page to find its cause. Layouts of that day: Ibex 1.6, Neptune 90.82, DSE 1.7.

![One timer ring in two parts, the cursor gyro's next step, the scrolling pad, and a gesture with controls](2026-12-24-gyro-timers-and-speed.svg)

## 1. The page gets slow when a stick moves

**Cause.** Each time a stick crosses into another direction, the page works out the words on
every button again, by trying each button on a copy of the layout. In 4 seconds of circling
that ran 49 times and the words changed 3 times. It was 99% of the work.

| One frame, made-up Ibex | At rest | One stick circling | Both |
|---|---:|---:|---:|
| This Mac, slowest 5% of frames | 2.6 ms | 22 ms | 23 ms |
| Four times slower: frames a second | 60 | 22 | 16 |

A frame has 16 ms. Gestures that lean a stick have the same spikes (18 to 27 ms). Nothing
else measured took over 8 ms.

**Change.** Remember the words for each situation (the same layers on, the same things
held), so a second time round costs nothing. Spread the first time over a few frames.
**Goal:** no frame over 8 ms on this Mac with both sticks circling.

## 2. The 8BitDo 2C isn't picked up

**Cause, most likely.** It depends on how it is connected, and the page never says so.

| Connected to a Mac by | What the browser gets |
|---|---|
| Bluetooth (`2dc8:301b`) | Works: Chromium, which Brave is built on, [knows its buttons](https://github.com/chromium/chromium/blob/main/device/gamepad/gamepad_standard_mappings_mac.mm) |
| USB or receiver in its Xbox mode (`2dc8:310a`) | Nothing. macOS has no driver for it, [others report](https://github.com/amirreza225/8bitdo-ultimate-2c-mac), and it isn't on [Chromium's list](https://github.com/chromium/chromium/blob/main/device/gamepad/gamepad_id_list.cc) |
| USB in its D-input mode (`2dc8:301d`) | Seen, but with its buttons in an unknown order. **Our page then ignores it without a word** |

**Change.** Teach the page the D-input order. For any other controller with an unknown
order, say that it is there and can't be played. Beside **Connect a controller**, a short
"Not picked up?" with the table above in plain words. No page can fix the Xbox mode on a Mac.

## 3. Cursor gyro: more motion, and its threshold in view

**Cause.** The gesture tilts 2° up and half a degree sideways. The threshold (5) is
only a thin bar that fills in the Motion card.

**Change.**

- The gesture tilts about 10° sideways and 6° up, slowly, once smooth and once in steps.
- The Motion card gets a ring: a dot moves out as you tilt, and at the edge the mouse
  moves one step (picture, 2). Beside it is a trail with one dot for each step. With the
  smooth gyro there is no ring, and the trail is a line.
- It works the same for a real controller, a drag and a gesture.

## 4. Temp cursor gyro gets its own colour and its place on top

**Cause.** The page colours it as part of the bumper that brought it, so it is blue or
orange like Mod 0 and Mod 1, and the top bar has no entry for it.

**Change.** Its own colour (lime, which no other layer has) in the stack, the drawing and
the Motion card. Its own entry under **Held layers**: "Double tap a stick, hold L1"; on the
Edge, which feels no stick touch, "Tap L1 + R1, hold L1". While it is on top, that entry is
lit and Mod 0 keeps only an outline. The Motion card names the layer that has the gyro.
If the gyro is still off, it says what to do: with only L1 held it is, and the stick comes first.

## 5. One timer ring instead of two

**Cause.** A tap on Start starts two timers at once: 50 ms until Tab is typed, 150 ms in
which a second press counts. The ring follows whichever ends first, so it empties, jumps
back to two thirds and empties again.

**Change.** Timers that start together share one ring that empties once, with a line where
the key is typed and another shade after it (picture, 1). The same for every button, stick
and pad that has this, L1 and R1 taps too, and for the bars in **Layers on now**.

## 6. Gestures you can pause and step through

Today only the buttons at the top pause, and nothing goes back.

**Change.** While a gesture is on, its line has back, pause or play, and next (picture, 4).
Next plays one line and stops at its end. Back goes to the start of the line, then to the
one before. A click on a number goes to that line. At the end it can be played again.

## 7. Touch and click further apart, and a clean pad while scrolling

The set that isn't in use goes from grey to about a quarter of its strength, on sticks and
pads, as you switch. While the right pad scrolls it shows only "Scroll", which way is which,
and your thumb (picture, 3).

## 8. Left and right gyro together

**Cause.** They do stack: left, then right, then lifting either one works in the simulator
and on the page. **The page hides it.** With the left one on, the right stick no longer says
"double tap · Gyro", and with both on neither stick says how to stop it.

**Change.** Each stick speaks for itself, and the Motion card says "Left", "Right" or
"Left + right". Two cases where the layout itself doesn't add the second are question 2.

## 9. Two smaller ones

- **The Edge's touchpad click** logs "Right half press + Touchpad press", because Steam
  reports the half under the thumb as an input of its own. The page will say
  "Touchpad press", as one row, with the direction where that matters.
- **A real controller moves the drawing in Base.** It will only do that while a layer has
  the gyro on, and start level each time. Dragging the drawing with the mouse stays as it is.

## Tests

| For | What the suite checks |
|---|---|
| Speed | How many tries of the layout one frame may take, with both sticks circling and in every gesture. It counts tries and not time, so a busy test machine can't fail it |
| Words | After any order of moves, the remembered words equal freshly made ones, on all six layouts |
| 8BitDo | A made-up one in each of the two modes the browser sees, every button, and one with an unknown order |
| Ring | On every control that has two timers it only ever empties, at every speed |
| Gestures | Every gesture forwards and backwards line by line ends as it does when it plays through |
| Gyro | The ring reaches its edge exactly when the mouse steps; the drawing is still in Base and moves with a gyro layer |
| Stacking | Left, right, both orders and both ways out, by mouse and by a made-up real controller |

The coverage floors stay as they are.

## Order

Each step is pushed by itself: **1** speed (1) and the still drawing (9) · **2** ring (5), the
Edge's log (9), touch and click (7) · **3** colour, top bar and threshold (3, 4), stacking (8) ·
**4** gesture controls (6) · **5** the 8BitDo (2).

## Questions

1. **How is the 8BitDo connected: Bluetooth, its USB receiver, or a cable?** With a receiver
   or cable, try Bluetooth first if yours has it. With a cable only, hold **B** while you plug
   it in, which is its D-input mode; that one needs step 5. If it is on Bluetooth already, my
   explanation is wrong and I look at Brave next.
2. **Should the layouts also add the second gyro in these two cases?** (a) Left gyro on, L1 or
   R1 held as well, then a double tap on the right stick: nothing is added, so lifting the left
   thumb ends the gyro. (b) Right gyro on, that stick pushed far out to turn the camera, then a
   double tap on the left: the same. My pick is to leave the layouts alone and fix the page.
   A yes is a release of all three layouts, with its own plan.
3. **Is lime all right for Temp cursor gyro?** The other choice is the cyan of Cursor Gyro,
   as both move the mouse in steps. My pick is lime, since you asked for a colour of its own.
