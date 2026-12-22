# Stateful layer diagrams

State machines for the ways into and out of the stateful layers, drawn from
the **Ibex 1.2** default layout on 2026-10-17 and checked against **Ibex 1.3**
on 2026-12-22: 1.3 changes no transition drawn here. Neptune 90.79 and DSE 1.3
are converted from it, so they have the same transitions; DSE 1.3 only drops
the removes of the two pad layers it deleted, which no diagram shows. The
alternative layout has the same diagrams with the triggers in place of the
bumpers.

Each box is the top of the stack, named by its layer title, and each arrow is
the bind that changes it. The layers and the rules behind them are in
[Stateful Layer Transitions](Stateful%20Layer%20Transitions.md).

Two things are left out of every diagram:

- **Cleanup functions** (R169 to R171), which only fire when the stack is in
  a state it shouldn't be in, such as no menu button held over a Fn layer.
  The one shown is the transition's own recovery, in
  [diagram 3](#3-which-transition-leads-where).
- **The keys typed along the way**, such as Tab or Escape from a menu tap's
  Double Tap window, and the Fn layers' keys.

Select is Menu Left (`button_menu`) and Start is Menu Right (`button_escape`).
"Base" means Base with or without `Gyro`: the gestures work from both, and
[diagram 7](#7-gyro) shows the `Gyro` toggle on its own.

## 1. Overview

```mermaid
stateDiagram-v2
    direction LR
    state "Base" as Base
    state "Steering" as Steering
    state "Cursor Gyro" as CursorGyro
    state "Gamepad" as Gamepad
    state "Menu Keys" as MenuKeys
    state "Transition Set 2" as T2

    [*] --> Base
    Base --> Steering : Start + LS click
    Base --> CursorGyro : Select + RS click
    Base --> Gamepad : Start + RS or Select + LS click
    Base --> MenuKeys : Select + Start held
    Steering --> T2 : clear
    CursorGyro --> T2 : clear
    Gamepad --> T2 : clear
    MenuKeys --> T2 : clear
    T2 --> Base : menu release
    Steering --> Base : LS up or down
    CursorGyro --> Base : both sticks out
    MenuKeys --> Base : sticks out
```

- The four menu-plus-click gestures go through the flow in diagrams 2 and 3.
  The clear is any menu button plus any stick click (diagram 4).
- **The other exits:** in `Steering`, the left stick up or down near full
  with no driver held; in `Cursor Gyro`, both sticks out about a quarter; in
  `Menu Keys`, both sticks out, or a stick out plus a face button or D-pad
  direction. `Menu Keys` needs Select and Start held together for 200 ms.
- Stateful layers never add each other (R157). The clear lands on Base first.
- The other exits remove the stateful layer alone, with no transition.
- Entering `Cursor Gyro` adds `Gyro`, and entering `Menu Keys` removes it. The
  clear and the other exits leave `Gyro` as it is.

## 2. A menu button, from Base

The gesture's first half: from the menu press to a transition. The same for
Select and Start, each with its own Entry Point and Fn layer.

```mermaid
stateDiagram-v2
    state "Base" as Base
    state "Menu Left / Right: Entry Point" as EP
    state "Menu Buttons: Left / Right Stick Guard" as Guard
    state "Menu Buttons: Tap Cover" as Cover
    state "Menu Left / Right: Fn Layer (over the Entry Point)" as Fn
    state "Transition Set 0 or 1" as Transition

    [*] --> Base
    Base --> EP : menu press
    EP --> Base : menu release (a tap)
    EP --> Guard : stick out
    Guard --> EP : that stick back in
    Guard --> Base : menu release (a tap)
    Guard --> Cover : menu held 200 ms, or thumb lifted
    Cover --> Base : menu release, silent
    EP --> Fn : menu held 200 ms, other menu press, thumb lifted, or stick click press
    Guard --> Fn : stick click press
    Cover --> Fn : stick click press
    Fn --> Base : menu release (cancels)
    Fn --> Transition : stick click release
```

- **A stick out keeps Fn away.** The guard eats the Fn delay (A15) and its
  own hold brings the Tap Cover instead. Only a stick click reaches Fn from
  there.
- **The click press under a guard or the cover is the Entry Point's**, from
  the middle of the stack. That is Deck gate 1 (A26), not verified.
- The guards stack, one per stick; a stick coming back in removes only its
  own guard.
- Since Ibex 1.2 the Fn layer lands on the Entry Point and doesn't remove it
  ([record](../findings/2026-10-17-entry-point-stays-under-fn/README.md)).
  The click press removes both guards and the Tap Cover.
- The other menu button's press also adds the chain that leads to
  `Menu Keys` (diagram 6).

## 3. Which transition leads where

The gesture's second half: the stick click is released first, the menu
button second.

```mermaid
stateDiagram-v2
    state "Menu Left: Fn Layer (Select held)" as FnSelect
    state "Menu Right: Fn Layer (Start held)" as FnStart
    state "Transition Set 0" as T0
    state "Transition Set 1" as T1
    state "Gamepad" as Gamepad
    state "Gyro, then Cursor Gyro" as CursorGyro
    state "Steering, then its Entry Guard" as Steering
    state "Base" as Base

    FnSelect --> T0 : LS click release
    FnSelect --> T1 : RS click release
    FnStart --> T0 : RS click release
    FnStart --> T1 : LS click release
    T0 --> Gamepad : Select or Start release
    T1 --> CursorGyro : Select release
    T1 --> Steering : Start release
    T0 --> Base : recovery, no menu held
    T1 --> Base : recovery, no menu held
```

- **The menu release commits**, with a beep and a Low pulse. It removes the
  transition and adds the destination in one array.
- **Nothing can be entered from a transition** (R160). Every input that
  would add a layer is bound to the transition's cleanup, so with a menu
  button held it does nothing.
- **The recovery** is for a missed menu release: with no menu button held,
  the next stick touch or push, bumper or trigger removes the transition.
- In `Transition Set 1` the two menu buttons lead to different places, so a
  stray tap of the other one commits to the other destination (an accepted
  consequence).

## 4. The clear, from a stateful layer

Inside a stateful layer, every one of the four gestures clears instead.

```mermaid
stateDiagram-v2
    state "Steering or Cursor Gyro" as Stateful
    state "Stateful | Menu Left / Right: Entry Point" as SEP
    state "Stateful | Menu Left / Right: Fn Layer" as SFn
    state "Gamepad" as Gamepad
    state "Menu Keys" as MenuKeys
    state "Transition Set 2" as T2
    state "Base (Gyro kept)" as Base

    Stateful --> SEP : menu press
    SEP --> Stateful : menu release (a tap)
    SEP --> SFn : menu held 200 ms, other menu press, thumb lifted, or stick click press
    SFn --> Stateful : menu release (cancels)
    SFn --> T2 : stick click release
    Gamepad --> T2 : menu held + stick click press
    MenuKeys --> T2 : menu held + stick click press
    T2 --> Base : menu release
```

- **`Steering` and `Cursor Gyro`** share the two `Stateful |` Entry Points.
  The stick guards and the Tap Cover work under them as in diagram 2. Either
  click leads to `Transition Set 2`, and its release removes the stateful
  layer with the menu layers.
- **`Gamepad` and `Menu Keys`** have no Entry Points. A chord on the stick
  click, with Start or Select held, runs the clear at the click's press.
- In `Steering`, the menu buttons only start this flow with no driver held.
  With a driver held they are Tab and Escape.
- The other menu press in a `Stateful |` Fn layer types its key at once. It
  doesn't lead to `Menu Keys`.

## 5. Steering

The way in is `Transition Set 1`, Start release (diagram 3). The commit adds
`Steering` and then its Entry Guard on top.

```mermaid
stateDiagram-v2
    state "Steering | LS: Entry Guard" as Guard
    state "Steering, no driver held" as Bare
    state "Steering | R1: W Key or L1: S Key" as Driver
    state "Stateful | Menu Left / Right: Entry Point" as SEP

    [*] --> Guard : Transition Set 1, Start release
    Guard --> Bare : stick direction or edge released, or stick in with no driver
    Guard --> Driver : R1 or L1 press (hands over)
    Guard --> SEP : menu press
    Bare --> Driver : R1 or L1 press
    Driver --> Bare : that driver released
    Bare --> SEP : menu press
    Bare --> [*] : LS up or down near full, Steering removed
    SEP --> [*] : the clear (diagram 4)
```

- **The Entry Guard** protects a stick that is held at the rim through the
  entry, so it doesn't run the exit at once. After a centred entry with no
  driver it leaves at once (A61).
- The driver layers' Modifier 0 to 2, covers and Double Tap windows are left
  out. Since 90.57 no Modifier 2 release in `Steering` removes it.

## 6. Menu Keys

Entered from a plain Fn layer, by holding the other menu button too. Shown
with Select first; Start first is the mirror, through
`Menu Right!Left: Entry Point`.

```mermaid
stateDiagram-v2
    state "Menu Left: Fn Layer (Select held)" as Fn
    state "Menu Left!Right: Entry Point" as Chain
    state "Menu Keys" as MenuKeys
    state "Base" as Base
    state "Transition Set 2" as T2

    Fn --> Chain : Start press
    Chain --> Fn : Start release (a tap types Enter)
    Chain --> MenuKeys : Start held 200 ms
    MenuKeys --> Base : both sticks out, or a stick out + face button or D-pad
    MenuKeys --> T2 : menu held + stick click press
    T2 --> Base : menu release
```

- The 200 ms hold removes `Gyro` and every menu layer, then adds
  `Menu Keys`.
- Only the Fn layers of Base's Entry Points add the chain. The `Stateful |`
  Fn layers type the key instead.

## 7. Gyro

`Gyro` is a stateful layer that sits under the others. Its toggle doesn't
use a transition.

```mermaid
stateDiagram-v2
    direction LR
    state "Gyro off" as Off
    state "Gyro on" as On

    [*] --> Off
    Off --> On : Modifier 2 quick tap
    On --> Off : Modifier 2 quick tap
    Off --> On : entering Cursor Gyro
    On --> Off : entering Menu Keys
```

- **The Modifier 2 quick tap** is both bumpers pressed and the second one let
  go, with one beep. It works in Base, `Gyro` and `Cursor Gyro`. In
  `Cursor Gyro` it toggles `Gyro` and leaves `Cursor Gyro` on (R159).
- **No toggle in `Steering` or `Gamepad`.** In `Steering` the bumpers are the
  drivers, and since 90.57 their Modifier 2 release doesn't touch `Gyro`. In
  `Gamepad` the bumpers are gamepad buttons.
- The clear (diagram 4) and the other exits keep `Gyro` as it was.
