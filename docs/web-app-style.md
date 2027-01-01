# Layout Playground style guide

[User guide](guide.md) · [Web app](../web-app/README.md) · [Contributor instructions](../web-app/AGENTS.md)

A control should tell the user three things at a glance. What is selected? What can I change? What will happen when I press it? Keep the current dark theme, typography, layer palette and controller artwork.

## Choose the right control

| User intent | Use | State and example |
| --- | --- | --- |
| Go to another page or lesson | Page link or lesson navigation | Exactly one current item per navigation set. Playground and Guide share one set. |
| Choose from a short visible list | Existing segmented buttons | Click / Touch, gyro variants, exercise options. Use pressed state for the selected choice. |
| Change a value in a popup | Shared picker | **Windows** · Change → **Windows** · Close. Keep the chosen value visible. |
| Reveal content in place | Shared disclosure | **Held layers** · Show → **Held layers** · Hide. A group can be open without being selected. |
| Open the lesson list | Shared disclosure with the lesson label | **Gyro** with **Tap L1 + R1** below. Show lessons → Hide lessons. |
| Expand a help topic | Native summary with the shared action | **Tips** · Show → **Tips** · Hide. Retain native keyboard support. |
| Start an action | Verb or established playback control | Connect, Download, Reset, Play, Manual, Copy command. Keep the existing controller and playback symbols where they convey the operation. |
| Explain what happened | Inline message | State the outcome, then the next useful action or the actual fallback. |

### Anatomy

Use one interactive row with the subject at the start, any secondary value beneath or beside it, and a quiet action at the end. The action belongs inside the row. Do not give it a second button, hover surface or tab stop. An actionable row and a plain heading must look different.

- **Pickers** use Change / Close. Reuse grouped and single-selection behavior. Use the trigger as the anchor. Prefer available space below, then above. Keep all choices and a dismissal reachable on small screens. The layout selector may stay open for multiple changes. The OS selector commits one choice and closes.
- **Disclosures** use Show / Hide. The lesson row uses Show lessons / Hide lessons. Apply these words to expandable sections only. Reopening Lessons or its active section expands the path to the current shortcut. Respect manual browsing until the next reopen.
- **Selection visibility.** Scroll only the list. Leave fully visible selections in place and center hidden selections where space allows. In the layout picker, prioritize the last changed field if its selection is still current. Preserve keyboard focus behavior, page position and playback.
- **Choices** take the active fill. The Gamepad heading stays plain. Select + L3 and Start + R3 are separate choices. Use the controller’s actual printed names on Edge. Sensitivity opens directly and has no trailing action.
- **Ways out** sits below the controls on both pages. Use the shared `ExitPanel`, one full-width row per group, and the destination SVG from `cues.js`. Keep temporary results and release explanations together. Show / Hide toggles the panel. Selection opens details in place. All exits and Escape restore the list. Require an explicit Play or Play exit. Label physical-only actions Manual.
- **Exit choices** use physical names from the controller artwork. Group only actions with matching type and outcome. Distinguish one button from a simultaneous pair in the instructions. Draw the selected cue in bright red and available alternatives in muted rose. Keep touch selections visible after lift. Reserve directional arrows for deflections.
- **Gesture progress** uses a solid mint fill (`#94e9d6` on `#284b47`) or a rose exit fill (`#ff7586` on `#522733`). Keep the step number, action label and full step target. Update the title and alternatives together at the next step. Selecting a Guide exit pauses for inspection and never sends input.
- **Links** use descriptive destinations. Retain arrows that encode movement, scroll direction, exit destination or back navigation. The menu treatment does not alter stick labels, keycaps, motion cues or controller glyphs.

## Visual system

Use named CSS custom properties for shared values. The table records the existing palette used in [style.css](../web-app/web/style.css). Keep these properties in one common scope so dialogs and popovers inherit the same styles.

| Role | Starting values | Usage |
| --- | --- | --- |
| Canvas and panel | `--bg #0b0c0f`, `--panel #12141a` | Page and content cards |
| Navigation | `--surface #151920`, `--edge #2a303c` | Page controls, picker triggers and lesson list |
| Selected | `--selected #2c3441`, `--selected-edge #3d4859` | Active page, current lesson and selected picker rows |
| Reading | `--text #e9ecf2`, `--muted #98a1b3` | Labels and secondary descriptions |
| Action text | `--action #aebac9` | Show, Hide, Change and Close. Verify contrast on each background. |
| Emphasis | Mint for positive actions and `--focus #97e4cb`, rose for exits and separate error text | Keep existing meanings and avoid using color as the only signal. |
| Layer identity | Existing `data-tone` palette | Use the assigned mark and label consistently on the strip, tree, artwork and cues. |

**Typography.** Keep the app’s system font stack and its shared arrow font. Start with the existing 13 px desktop labels, 14 px mobile lesson labels and 16 px mobile current lesson. Use sentence case for actions. Keep the small uppercase field headings. Use a quieter weight for secondary actions, with room for text scaling.

**Spacing.** Follow the existing 11 px navigation surfaces, 7–8 px selected rows, 10 px horizontal row padding and 4 px between lesson choices. Use at least 44 CSS px of hit height for mobile lesson and picker rows. Keep inline text actions large enough to read, with the entire row as their hit target. Reserve room for the longer of each action pair. On narrow screens let the value wrap before it collides with the action.

**State.** Hover applies only on hover-capable devices. Use a visible focus outline independent of selection. Keep selected fill exclusive within each single-selection set. Held-layer stacks and physical input highlights can legitimately show several controls at once. Make disabled, unavailable and manual states distinguishable without hover.

## Layout and behavior

- Use one centered 1600 px shell for both routes. The header shares column widths, gaps, safe areas and scrollbar space. At a given viewport and scroll position, the tabs, layout fields and actions must stay within one CSS pixel of their positions when switching pages.
- Center Guide in a single column up to 760 px wide at every breakpoint, including landscape. Use one Show lessons row, one scrolling lesson list and one mounted controller. Stack shortcut choices, diagrams and instructions. Keep physical button strips together.
- Keep **Reset Playground** in the controller heading. Announce completion in the same heading. Reserve the status line above the controller when a layer opens so the controller stays under the finger. Let long exit lists extend the page on short screens. Speed and Size have separate controls below the controller.
- Use the same segmented buttons for Base / Gyro and the three right-stick examples. Display the physical button names and show **Off** for unavailable ramps. Label modifier speeds in both layers beside the sensitivity editor.
- Preserve safe areas, short landscape arrangements and the existing narrow layout selector. Keep the first useful action visible on small phones. Test long controller names, Alternative and Linux / SteamOS together.
- Opening the lesson list pushes content down. Closing it restores the same player and progress. Tap outside or press Escape to dismiss. Dismissal must not also press the controller or start a gesture. Restore keyboard focus to the relevant trigger.
- Keyboard users can operate native controls, navigate picker options with arrow keys, Home and End, and close with Escape. A nested picker closes before its parent dialog. Selecting a lesson updates history. Merely expanding a group leaves history alone.
- Respect reduced motion. Reuse controller animation timing. Keep focus and selected values steady during a label change.

## Messages and callouts

Keep a message close to the thing it describes. Use a quiet inline hint for instructions. Use a status message for a changed outcome such as “Command copied.” Reserve errors for failures that need attention. Provide a recovery action when possible. Clear transient feedback when its condition ends. Avoid duplicate announcements, focus jumps and announcements on every controller frame.

A missing Gamepad API leaves the on-screen viewer usable. If access is blocked, explain that the on-screen controls still work. Clear the message when access returns. Keep low-level browser exceptions out of the page.

For an unavailable lesson, identify the selected replacement. For example, “That lesson isn’t available on this layout. Showing Mod 0.” Derive the name from the actual fallback. Clear the notice on the next valid selection. Preserve the selected controller.

## Shared implementation

Use [controls.js](../web-app/web/controls.js) for both pages and Download. The page owns the current choice. The control displays it and handles interaction.

| Function | How to use it |
| --- | --- |
| `picker(trigger, panel)` | Supply a button with its current value and an identified native popover. It owns Change / Close, positioning, focus and keyboard movement. |
| `disclosure(trigger, panel, kind)` | Supply an identified panel. Call the returned function with the current boolean on every state update. Use the default for Show / Hide or `lessons` for the mobile row. |
| `summaryActions()` | Run once at startup. Keep each native `summary`. When a title changes, update its child label without replacing the action. |
| `Speed` | Create one instance per session. Both start at 1/8×. A session keeps its own speed. |
| `currentPage(node, active)` in [dom.js](../web-app/web/dom.js) | Pass a boolean for each page link or lesson choice. Keep the selected style tied to the exact attribute value. |

For the controller, use the [same renderer](../web-app/web/controller.js) and [visual cues](../web-app/web/cues.js) in the Guide and Playground. Follow [the lesson workflow](guide.md#add-a-lesson) for layout checks and screenshots.

## Review checklist

1. Every control reads its existing owner’s state. A native popover uses its actual open state, a summary uses `details.open` and a controlled group uses the owning feature’s expansion state.
2. Shared helpers own the visible action text and common presentation. Keep text in real DOM nodes. Use explicit references to title and action elements so a title update cannot erase the action. Keep the accessible name meaningful, including the current value where relevant.
3. Set `aria-current="page"` only on the current link or lesson. Remove the attribute on other items. Use `aria-current="step"` for the current playback step. Use `aria-pressed` for toggles, `aria-expanded` and `aria-controls` for custom disclosures, and native semantics for summaries.
4. Maintain one shared definition of each action pair. Avoid feature-specific SVG clones, CSS-generated words and duplicate event handlers. Keep layout adaptations local and document any exception.
5. Before merging, compare desktop and phone screenshots from the built viewer in open, closed, focused, current and unavailable states. For a control shared across pages, confirm the same change appears at every use. Refresh the reader guide and screenshot manifest for changed views.
