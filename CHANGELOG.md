# Changelog

Every release, newest first: one section per controller and version, headed
`## <controller> <version>`. `ibex` is the Steam Controller 2, `neptune` the
Steam Deck, `dse` the DualSense Edge and `generic` any other controller. Pushing the tag
`<controller>-v<version>` publishes the release with its section as the notes
([publishing](docs/publishing.md)). A conversion's section names the Ibex
release it is made from, as `From ibex <version>.`

## generic 1.0

From ibex 1.10: the first layouts for other controllers, such as 8BitDo, Flydigi
and Xbox ([generic/](generic/README.md)). They are the DualSense Edge's without a
touchpad and a mute button. Turn on **Enable Steam Input for generic controllers**
in Steam's controller settings. Played on a real Steam with virtual controllers,
not yet with one in hand.

## neptune 90.86

From ibex 1.10: the right pad fix below. Not yet checked on the Deck.

## ibex 1.10

- **Hold gyro stays off after the right pad.** In 1.9, two touches of the right
  pad, the second a quick one, could leave a bumper or trigger turning the gyro on
  with no thumb on a stick
  ([record](findings/2026-12-29-pad-touch-can-be-interrupted/README.md)).
- **Always and hold gyro are closer:** they now differ in the Gyro layer alone.
  Always gyro gets the same one-setting change on the right pad's touch and plays
  as before.

Played on a real Steam with a virtual controller, not yet with one in hand.

## dse 1.10

From ibex 1.9: hold gyro and the new names below. The Edge can't sense a thumb,
so its hold gyro needs only a bumper or trigger. Not yet checked on an Edge.

## neptune 90.85

From ibex 1.9: hold gyro and the new names below. Not yet checked on the Deck.

## ibex 1.9

A second way to turn the gyro on, and new names
([record](findings/2026-12-28-hold-gyro-and-names/README.md)):

- **Hold gyro is new:** in Gyro mode and Cursor Gyro the gyro aims while a thumb
  is on a stick and any bumper or trigger is held. The double-tap temporary gyro
  works as before, with no button held. There is a default and an alternative.
- **Always gyro is what you had:** nothing in it changed but its name and
  description.
- **New names:** `Universal Layout :: Hold Gyro :: Default :: 1.9`, where it said
  `single-set-default :: always-gyro`. The files are named the same way, and all
  of them start with their controller. Steam lists the new files beside the old
  ones: delete those starting with `single-set`, `ibex_single-set` or
  `dse_single-set` from its templates folder if you don't want both.

Hold gyro was played on a real Steam with a virtual controller, not yet with one
in hand.

## dse 1.9

From ibex 1.8: the three fixes below. Not yet checked on an Edge.

## neptune 90.84

From ibex 1.8: the three fixes below. Not yet checked on the Deck.

## ibex 1.8

Three fixes for faults found by playing the layout on a real Steam with a
virtual controller ([record](findings/2026-12-27-right-stick-ring-and-steering-order/README.md)):

- **Both sticks out now end the mode whichever goes last:** in Cursor Gyro,
  Menu Keys and the cursor gyro of a held modifier, nothing happened when the
  right stick went last. Its ring now has the left one's radius there. The
  right stick everywhere else is as it was.
- **In Steering, a second bumper right after a flick no longer leaves the wrong
  one of W and S held.** L2 and R2 in the alternative.
- **Menu Keys opens without side effects.** A stick pushed as it opens no longer
  leaves a key down, and with Start or Select held, quick taps of the other all
  arrive where every second one could be lost. It opens as before, with both held
  for 200 ms.

Not yet checked with a controller in hand.

## dse 1.8

From ibex 1.7: the one change below. Not yet checked on an Edge.

## neptune 90.83

From ibex 1.7: the one change below. Not yet checked on the Deck.

## ibex 1.7

The author's change of 2026-12-26
([record](findings/2026-12-26-modifier-stick-half/README.md)):

- **The right stick is half as fast while a modifier is held:** with L1 or R1,
  L2 or R2 in the alternative, it turns at 75 where Base has 150. In Gyro mode
  it keeps its full speed. Until 1.2 it was halved in both, and from 1.3 to
  1.6 in neither. Nothing else changes.

## dse 1.7

From ibex 1.6: the one change below. Not yet checked on an Edge.

## neptune 90.82

From ibex 1.6: the one change below. Not yet checked on the Deck.

## ibex 1.6

The author's change of 2026-12-24
([record](findings/2026-12-24-gyro-rws-and-dots/README.md)):

- **The gyro's numbers are the ones to think in:** Gyro ° Sensitivity 4.66 and
  Dots Per 360° 2479, which is Overwatch at 22. They were stored as 3.00 and
  3853, and aiming feels the same. For another game or sensitivity, change the
  dots alone. Nothing else changes.

## dse 1.6

From ibex 1.5: the one change below. Not yet checked on an Edge.

## neptune 90.81

From ibex 1.5: the one change below. Not yet checked on the Deck.

## ibex 1.5

The author's change of 2026-12-24
([record](findings/2026-12-24-scroll-layer-menu-buttons/README.md)):

- **Start and Select while a bumper scrolls:** with a modifier button tapped
  and held, so that it repeats the wheel, Select types Escape and Start types
  Tab, as in Base. Until 1.4 they were backtick and the middle mouse button.
  Those stay on the right stick's click with the modifiers. Nothing else
  changes.

## dse 1.5

From ibex 1.4, as 1.4 was, with the Edge's own conversion rules corrected from
a layout the author edited in Steam
([record](findings/2026-12-24-dse-gyro-mask-and-arrow-shift/README.md)). Not
yet checked on an Edge.

- **The arrow keys are the author's own mode shift.** 1.3 and 1.4 bound them
  to two switch names that no Steam layout uses. A click on either half of the
  touchpad gives the arrow of the side the thumb is on, nothing in the dead
  centre, and no bump.
- **Gyro mode is always on again.** `Gyro` had no enable button of its own, so
  it took Base's, Start or Select. It now says that none is needed.
- **Base's gyro stays off** when Start or Select is held, as up to 1.2.
- **The touchpad's swipes** have the author's sensitivity, 550 where it was 50.

## dse 1.4

From ibex 1.4: the one change below. Not yet checked on an Edge.

## neptune 90.80

From ibex 1.4: the one change below. Not yet checked on the Deck.

## ibex 1.4

The author's change of 2026-12-22
([record](findings/2026-12-22-gyro-precision-zone/README.md)):

- **Base's gyro:** precision speed 3 °/s and no speed deadzone, where 1.3
  had 0.54 °/s and 0.18 °/s. Nothing else changes.

## dse 1.3

From ibex 1.3, with the Ibex changes below and two of the Edge's own
([record](findings/2026-12-21-layout-fixes/README.md)). Not yet checked on an
Edge.

- **The arrow keys are a mode shift.** A click on either half of the touchpad
  switches the whole pad to the four arrow keys while it is held: a click at
  the edge gives that direction's arrow with one bump, and a click in the
  centre gives nothing. `CTP: Click Entry Point` and `CTP: Arrow Keys` are
  gone (72 layers). Once the click is let go the pad swipes again, so bring
  the thumb back from the edge before letting go: at the edge, the swipe under
  it may type its key.
- **Base's gyro mask is the old Edge layouts' one:** Start or Select. Held,
  they aim the gyro until their Fn layer comes in, after 200 ms; a double tap
  and hold, which brings no Fn, aims it for as long as it is held. `Gyro`
  stays always on.

## neptune 90.79

From ibex 1.3: the same five changes (see ibex 1.3). Not yet checked on the
Deck.

## ibex 1.3

Five fixes from the author's list of 2026-12-21
([record](findings/2026-12-21-layout-fixes/README.md)):

- **A swipe in a window or menu layer types its key once.** The 22 layers
  whose left pad types Escape, Enter, Tab and Backspace straight from a swipe
  have Momentum off, so the swipe doesn't coast. Base's swipe keeps it.
- **The right stick keeps its speed with a modifier held.** The four modifier
  layers that set it to 75 now leave it to the layer under it, Base's 150.
- **A modifier's hold takes 300 ms,** where it took 200: a bumper (or
  trigger, in the alternative layout) let go within 300 ms is a tap, and
  rocking the bumpers faster than that counts as quick taps. The Steering
  stick modifiers keep their 200.
- **Only the Fn layers turn the gyro off.** A menu button held, tapped or
  double-tapped leaves the gyro to the layer under it until Fn comes in.
- **Base's gyro:** speed deadzone 0.18 °/s and precision speed 0.54 °/s,
  where they were 0 and 3 °/s.

## dse 1.2

From ibex 1.2: the menu button's half-second hold works again after a stick
guard ([record](findings/2026-10-17-entry-point-stays-under-fn/README.md)).

## neptune 90.78

From ibex 1.2: the menu button's half-second hold works again after a stick
guard ([record](findings/2026-10-17-entry-point-stays-under-fn/README.md)).

## ibex 1.2

Fixes 1.1 ([record](findings/2026-10-17-entry-point-stays-under-fn/README.md)).

- **The menu button's half-second hold works again after a stick guard.** On
  1.1, pushing a stick during the hold and then letting it come back made the
  next hold bring Fn in at once. The Entry Point now stays under Fn until the
  menu button is let go, as before 1.1; everything else in 1.1 stays.

## dse 1.1

From ibex 1.1: the Fn layers take over from the Entry Points, so the right
stick's Fn keys can type on the Edge as on the Deck. With no stick touch, an
Fn layer comes in from the menu button's hold, the other menu button or a
stick click ([record](findings/2026-10-16-fn-right-stick-owner/README.md)).
Not yet checked on an Edge.

## neptune 90.77

From ibex 1.1: the Fn layers take over from the Entry Points, so the right
stick types `;` `'` `.` `,` in the Fn layers again (see ibex 1.1). 90.76 was a
trial for the Deck, never released
([record](findings/2026-10-16-entry-point-requires-click/README.md)). Not yet
checked on the Deck ([to-do](todos.md)).

## ibex 1.1

The Fn layers' right stick typed nothing on the Deck: the menu Entry Point
under it had changed the stick's mode, and a layer in the same mode above such
a layer doesn't answer (the author's rule, A77). Since 1.1
([record](findings/2026-10-16-fn-right-stick-owner/README.md)):

- **The Fn layer takes over from its Entry Point.** Every way into an Fn layer
  removes the Entry Point, and the stick clicks' transitions are the Fn
  layer's own. A stick click while a menu button is held brings Fn in at the
  press, with no bump, and does the transition on the release.
- **The camera moves while a menu button is held,** until Fn comes in: the
  Entry Points, the stick guards and the menu Tap Cover keep Base's mouse mode
  on the right stick. The right stick guard comes on at about two thirds of
  the stick's travel, where it came on near the rim.
- **While either stick is clicked, neither stick types an Fn key;** a click
  held back only its own stick's keys before.
- **No Requires Click on a stick,** and the Fn layers' and the Entry Points'
  sticks fire a direction past about 40% of their travel.
- **Two chords that differed only in their button are one chord on either:**
  in the Fn layers, the combo Entry Points and the Modifier 2 layers. Nothing
  changes in play.

Not yet checked on a Steam Controller 2.

## dse 1.0

The first DualSense Edge layout. From ibex 1.0, by the Edge's conversion rules
(R180 to R185; [record](findings/2026-10-15-ibex-base/README.md)):

- **No stick touch:** the eight stick-touch layers go.
- **The grips trade places:** Shift and Space on the back paddles (L5, R5),
  Ctrl and Alt on the front buttons (L4, R4).
- **One touchpad:** both trackpads and their layers go. The whole pad takes the
  left pad's gestures with six new `CTP:` layers: swipes into Escape, Enter,
  Tab and Backspace, and a click into the arrow keys, with nothing in the
  centre. Every click on it is a Regular Press.
- **Mute is the middle mouse button.**
- **In Gyro mode the gyro is always on** (Player Space), with no enable button;
  the gyro off layer still turns it off. Base keeps its enable button, so with
  no stick touch Base has no gyro of its own.

Not yet checked on an Edge ([to-do](todos.md)).

## neptune 90.75

From ibex 1.0. The gyro turns by yaw and roll (Yaw + Roll) in every
gyro-to-mouse group, for the Deck held in both hands; Base had Player Space.
Nothing else changes ([record](findings/2026-10-15-ibex-base/README.md)).

## ibex 1.0

The first Steam Controller 2 layout, and the base layout from now on: every
change is made here and converted to the Deck and the Edge (R177). It is
Neptune 90.74 with the Steam Controller 2's Steam names and Player Space stated
in all eleven gyro-to-mouse groups
([record](findings/2026-10-15-ibex-base/README.md)). Not yet checked on a
Steam Controller 2.

## neptune 90.74

Not published as a release: the pipeline's trial run on it stopped on a test
that depended on test order, fixed after. What changed since 90.70:

- **90.74:** the right stick of the four Fn layers takes the left stick's
  settings; its keys and bumps are unchanged
  ([record](findings/2026-10-15-fn-right-stick/README.md)).
- **90.73:** in the Escape, Tab, Backspace and Enter layers the left pad's
  click removes the layer, so the click carries on into the arrow keys as it
  does from Base ([record](findings/2026-10-15-key-layer-click/README.md)).
- **90.72:** the pad layers clean up on the stick edges too, for controllers
  without stick touch; the pad clicks do nothing while a menu button is held
  ([record](findings/2026-10-14-pad-stick-edge-cleanups/README.md)).
- **90.71:** the pad click layers work on touch, with one bump on the final
  click ([record](findings/2026-10-14-pad-click-touch-layers/README.md)).

None of the four has been checked on the Deck yet ([to-do](todos.md)).
