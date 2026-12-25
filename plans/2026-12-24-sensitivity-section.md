# Plan: a sensitivity section in the web app, and a layout release for its numbers

**Status, 2026-12-24:** built, on the author's go ("go ahead and start implementing
this"): Ibex 1.6, Neptune 90.82 and DSE 1.7
([record](../findings/2026-12-24-gyro-rws-and-dots/README.md)), the demo's vertical, and
the page's section with its downloads. **Left:** the checks on a device
([Checks](#checks)).

**Changed by the author the same day, after using it.** Where this differs from the
rest of the plan, this counts:

- **Sensitivity is a page of its own**, not a section under the playground. Two tabs lead
  to the two pages, and each has an address (`#sensitivity`).
- **One game, Aimlabs**, and no list of games. The layout stays as it is: its 2479 dots
  are Aimlabs at **2.90**. Three converters give 0.05° a count for Aimlabs' own game
  profile ([1](https://sensitivitymatch.com/methodology/),
  [2](https://findmymouse.com/convert/valorant/aim-lab),
  [3](https://sensconverters.com/aimlabs-sens-converter/)), and 360 ÷ (0.05 × 2479) is 2.904.
- **Called out, not to be set:** the vertical share of Base and both ramp-ups (100%, 75%
  and 60%, so 150 up and down in all three), and the gyro's 3D-to-2D conversion. The page
  reads both from the layouts. The conversion goes by controller, the same in both variants:
  Player Space on the Steam Controller and the Edge, Yaw + Roll on the Deck.
- **Horizontal and vertical** are the page's words, and RWS is spelled out.
- **Cursor Gyro's precision zone isn't on the page**: no line in the graph and no words. Only
  where other RWS or dots change how fast its pointer is does the page say so.

Built a little differently from what is written below:

- **The zone's name and the stick's** join the file's name only where they aren't what
  follows from the rest: `…_rws-3.50_dots-2479_zone-1.3.vdf`.
- **A stick value by hand** follows the gyro from there on, so that a new game still
  changes it. The box decides what it follows, as for the others.
- **The demo's scene** *Temporary cursor gyro* tilts further up and down than before:
  its small circle was drawn for the wrong vertical.

The author, 2026-12-24, asked for: the right RWS and dots in the layout, a page that
says what it was built for and how to change it in Steam, a way to pick a sensitivity
before downloading, a picture of the precision zone, and tips.

**In short:** the layout already feels right, so the release only stores the same feel
as the numbers you think in: RWS 4.66 and 2479 dots. The page then lets a visitor pick
a game and a sensitivity, shows what that does to gyro and stick, and writes it into
the file they download.

Two terms:

- **RWS** (real world sensitivity): how many degrees the game turns for one degree of
  the hand. Steam calls it **Gyro ° Sensitivity**.
- **Dots:** how many mouse counts the game needs for a full turn. Steam calls it **Dots
  Per 360°**. It depends on the game and its sensitivity, not on the FOV.

## What I checked

| Question | Answer |
|---|---|
| Is 4.66 right? | Yes. Overwatch at 22 is 2479 dots, and 3.00 × 3853 = 4.66 × 2479, 0.06% apart |
| **Is vertical double, or half?** | **Half, as you want it. The layout is right and our demo is wrong** (below) |
| The precision zone's curve | The gyro's strength climbs evenly from zero and is full at 3 °/s, as our demo has it |
| Overwatch, Valorant, CS2 and Apex | 2479 dots is 22, 2.07, 6.6 and 6.6. Several converter sites agree on the numbers behind these |
| Aimlabs | 2479 dots is 2.90, as the author remembered it. Settled later the same day (above) |

**The vertical.** Steam's slider is called **Vertical/Horizontal Output Mixer**. It runs
from −100% to 100%, and 0% is equal. The file stores that as 0 to 800, so our 200 is
−50%: vertical × 0.5, horizontal × 1. The demo reads 200 as "vertical × 2", so tilting
moves its pointer four times too far. The layout's ratio stays as it is.

The vertical and the curve are read from the Steam client on this Mac, not seen on a
device. The quick check: open Base's gyro settings in Steam. The mixer should say **−50%**.

## 1. The layout release

Ibex 1.6, Neptune 90.82 and DSE 1.7. In Base's gyro, and nowhere else:

| Setting | Now | New |
|---|---|---|
| Gyro ° Sensitivity | 3.00 | **4.66** |
| Dots Per 360° | 3853 | **2479** |
| Mixer, precision speed, deadzone, stick | | no change |

One thing gets better by itself: Steam's **Turn Camera 360°** action, which counts in
dots, will turn exactly once in Overwatch at 22. This release doesn't touch `overlay/`,
so it could go before the rest.

## 2. The demo's vertical

Fix `overlay/src/demo/gyro.rs`, with a test that fails first: 20° sideways has to move
the pointer twice as far as 20° up.

## 3. The section

```text
Sensitivity                                     [Reset to the layout's own]
Game [Overwatch ▾]  In-game sens [22]           or dots per 360° [2479]

Gyro   RWS  ────●──────  4.66 sideways · 2.33 up and down
Zone        ──●────────  3.0 °/s
Stick  [x] Keep it relative to the gyro
       Base 150 · Ramp Up 0 200 (75%) · Ramp Up 1 250 (60%)

[turn of the hand → turn in the game]     [precision zone line]
```

- **Pick a game and its sens, or type the dots.** They are one value: changing one
  changes the other. Dots are the base for everything, so any game works. Overwatch at
  22 is what it opens with.
- **Aimlabs joins the list once its number is measured** (see Checks).
- **The stick follows by one factor:** (RWS × dots) ÷ (4.66 × 2479). Base and both ramps
  are multiplied by it. The 75% and 60% stay, so all three keep one vertical speed. With
  the box unticked, the stick only follows the dots, so that a new game doesn't change
  how fast it turns. Its three values can also be typed.
- Example: CS2 at 3.0 is 5455 dots. At RWS 4.66 the stick becomes 330, 440 and 550.
- **Limits** are Steam's own: RWS 0 to 30, dots 1 to 32,000, zone 0 to 15 °/s, stick 10
  to 10,000.
- The numbers it opens with are read from the layout, so a later release can't leave
  the page behind.

### The precision zone line

Hand speed along the bottom, RWS up the side. It climbs, then goes flat at the zone,
and is redrawn as the sliders move. Cursor Gyro is a second, fainter line: its height
follows the RWS, and its zone is always 7.5 °/s.

| Hand, °/s | 0.5 | 1 | 1.5 | 2 | 2.5 | 3 and up |
|---|---|---|---|---|---|---|
| RWS sideways | 0.78 | 1.55 | 2.33 | 3.11 | 3.88 | 4.66 |
| RWS up and down | 0.39 | 0.78 | 1.17 | 1.55 | 1.94 | 2.33 |

The zone stays at 3 °/s unless the visitor moves it. Beside it the page suggests one
for their RWS: **3 × RWS ÷ 4.66**, so 1.3 °/s at RWS 2 and 5.2 at RWS 8. That is your
"lower RWS, lower zone" as a number: small movements then feel the same at any RWS.

## 4. The download

- Only the latest version, as now. It is checked against GitHub first, then the chosen
  values are written into it. With nothing changed, the visitor gets the original file.
- Values are found by name in Base and the two ramp layers. If a file doesn't have each
  one exactly where expected, the page says so and offers the original.
- The file gets a new name, such as `ibex_single-set-default_hold-gyro_1.6_rws-3.50_dots-2479.vdf`,
  **and a new title inside**. Steam lists layouts by that title, so without it the
  original and the custom one would look the same.
- Tests, on all six files: only the chosen values and the title differ, the three cursor
  gyro layers are the same to the letter, and the result still converts and reads back.

## 5. The page's words

> Built for RWS 4.66 sideways and 2.33 up and down. Sideways is double on purpose.
>
> **To change it in Steam after loading:**
> 1. New game or new in-game sens: change **Dots Per 360°**.
> 2. Faster or slower gyro: change **Gyro ° Sensitivity**. That is the RWS.
> 3. After either one, the stick: change **Mouse Sensitivity** in Base, then in the
>    layers **Turning Ramp Up 0** (1.33 × Base) and **Turning Ramp Up 1** (1.67 × Base).
>    Keep their **Vertical Scale** at 75 and 60.
> 4. Up and down against sideways: **Vertical/Horizontal Output Mixer**, −50% here.

The page fills in the visitor's own numbers. A tip under step 1: Steam's **Turn Camera
360°** action shows whether the dots are right, since one press should turn exactly once.

## 6. Tips (drafts, for you to correct)

- **Precision zone.** At a high RWS a shaking hand moves the aim. The zone weakens only
  slow movement, so you can aim finely and still turn fast. A lower RWS needs less of it.
- **Gyro and stick.** The stick turns, the gyro aims. Start from this layout's balance
  and move both together. Change the stick alone only if big turns overshoot.
- **Toggle ADS.** Holding a trigger tightens the hand that aims. With toggle, you press
  once and let go.
- **Tension.** Hold the controller loosely and rest your arms. If the aim shakes, relax
  your grip before you lower the RWS.

## Order

Each step is pushed by itself:

1. The layout release (1).
2. The demo's vertical (2).
3. The sums and the file writer, with their tests (3, 4).
4. The section, its two pictures, the words and the tips (3, 5, 6), checked on a phone too.

## Checks

- **On any device:** Base's mixer says −50% in Steam. If it doesn't, the plan's
  "vertical is half" is wrong, and the ratio joins the release.
- **After the release:** aiming feels exactly as before.
- **Aimlabs at 2.90, with its game profile on Aimlabs:** bind **Turn Camera 360°**. One
  press should turn exactly once.
- **Not known:** Steam's text says movement lost in the zone "will be recovered when
  moving the controller at high speeds". I didn't find how much, so the line leaves it out.

## Not changed

- **The right trackpad as a mouse.** The layout gives it no sensitivity of its own, so it
  follows the game's sens as a real mouse does. The page says so in one line.

## Decided by the author, 2026-12-24

**The cursor gyro follows the base sensitivity, and its own settings never change.** The
author wasn't fully sure, so it is easy to turn around: nothing else depends on it.

- **Follows:** RWS and dots. The three cursor gyro layers take both from Base already, so
  the download leaves those layers alone. CS2 at 3.0 has 2.2 times the dots, so there the
  pointer is 2.2 times as fast for the same tilt. The page says so in one line.
- **Never changes:** its precision speed of 7.5 °/s, and its **Movement Threshold** of 5,
  which makes the pointer move in small steps. No slider reaches them, and the suggested
  zone is only for aiming.
