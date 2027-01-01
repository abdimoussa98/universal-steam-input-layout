# Working on Layout Playground

Applies to the viewer, Rust engine and companion adapters. Paths below start in `web-app/` unless marked as repository paths. Run shell commands from the repository root.

## Before editing

1. Reproduce the behavior against a built layout. For a bug, add a failing regression test before the fix. Record the layout, device or simulated input, route, viewport, expected result and actual result.
2. Find the owner below. For UI work, consult the [web app style guide](../docs/web-app-style.md) and inspect the existing control in both Playground and Guide. Extend the shared component when the behavior matches. Document any necessary exception.
3. Preserve public APIs, bindings, timing, serialization, diagnostic IDs and visible behavior during refactors. Keep unrelated layout files untouched. Separate file moves from behavior changes.

## Where changes belong

| Change | Owner and constraints |
| --- | --- |
| Bindings, activation, release, timing | Rust in `src/playground/` and `src/demo/` interprets physical input. Feed the same inputs to the Guide. Never hardcode a layer outcome in a lesson or animation. |
| Navigation | `web/app.js` owns routes, including legacy and `#companion=` links. Keep Playground running without drawing while Guide is open. Check first load, Back, Forward and reload. |
| Page geometry | Share the 1600 px shell and toolbar in `web/style.css`. Use the same single-column Guide and Show lessons disclosure at every width, including short landscape. Keep the Playground drawing anchored when the exit panel appears below it. Run the two-way header checks in `scripts/browser_navigation.py`. |
| Reset Playground | Coordinate input, visuals and controls in `Page.resetPlayground`. Keep the explicit engine reset separate from layout and connection changes. Preserve calibration, layout selection, Guide progress and drafts. Verify simulation at 1/8× and live input at 1×. |
| Right stick | Read capability and button roles from the catalog. Share `gyroRule` with Motion and `scaledStick` with Download. Check Base and Gyro with both modifiers, both mouse buttons and no hold. Verify against released VDFs and Playground on all 16 layouts. |
| UI controls | `web/controls.js` owns picker, speed and disclosure behavior. Use `web/dom.js` for DOM operations and `web/style.css` for shared presentation. Read actual open state. Keep one hit target and one action label per trigger. |
| Lessons | Read [Shared modules](../docs/guide.md#shared-modules) and [Add a lesson](../docs/guide.md#add-a-lesson). Keep stable recipe IDs and one catalog, mounted player and controller renderer across widths. Preserve playback when opening or dismissing Lessons. |
| Exits and cues | `src/playground/routes.rs` probes live state and each Guide step’s starting state. Keep temporary and settled outcomes distinct. `web/ways-out.js` owns the shared single-column ExitPanel and Playground execution. `web/scenes.js` runs selected Guide exits on a disposable engine branch and restores the paused step. Share typed grouping, physical names, keys, outlines and destinations through `web/cues.js`. Opening a group or previewing a route must never execute it. |
| Artwork and scaling | `web/art.js` owns shapes, device sizing and printed button names. `web/stage.js` measures the rendered drawing. Preserve `--size`, `--share`, `--form` and `most`. Check every controller fits at default scale. Keep hover rules inside `@media (hover:hover)`. |
| Sensitivity | `src/playground/aim.rs` supplies defaults. `web/sensitivity.js` calculates values. `web/sensitivity-file.js` edits named VDF settings. Preserve stick ramp and modifier ratios and Gyro Cursor’s zone and steps. Share values during a visit, reset on reload and include custom values in file names and titles. |

When adding a browser module, register it in `SCRIPTS` in `scripts/release_manifest.py` and `src/platform/server/request.rs` and add its coverage target to `coverage.json`. Run `scripts/test_web_assets.py` through discovery below. Edit sources and regenerate `dist/`.

## Regression checks by change

- **Reopening menus.** Use `revealSelection` in `web/controls.js`. Restore the active lesson's ancestors from the resolved path before measuring. Check actual visibility inside the list before a test driver can scroll it. Cover a deep shortcut, manual browsing, keyboard opening, a short landscape picker and uninterrupted playback.

- **Selection and messages.** Check exactly one `aria-current="page"` and one selected fill within each navigation set. Remove the attribute on inactive items. Keep `aria-current="step"`, expansion, keyboard focus and simultaneous held layers independent. Verify an unavailable lesson names its replacement once and clears on a valid selection.
- **Input.** In `web/pointer.js`, Click is the default. Use `Input::Feel` to keep simulated clicks from triggering touch bindings. Read touch capabilities from the layout. Touch leaves thumb clicks idle. Both runs automatically for connected thumb input. Restore the manual choice on disconnect. Check `data-lead`, bumpers, triggers and rear buttons in each mode. Extend `scripts/browser_ways.py` for new inputs and `scripts/browser_players.py` for new devices.
- **Gestures.** Put timed input in `src/playground/recipes/`. Update `src/playground/tests/recipes.rs` and `story.rs`. Derive swipe labels from the active pad binding. Check supported and absent lessons across the four controller families, both gyro choices and both button variants. Compare each changed sequence with Playground, including release.
- **Ways out.** Check the complete set of alternatives separately from the demonstrated action, for both entry hands and each gyro profile. Test a second exit step, press versus hold, actual output, retained touch selection, branch cancellation, return to the paused lesson, restart and completion. Keep `src/playground/tests/exits.rs`, `scripts/browser_scenes.py` and the recording checks in sync.
- **UI or copy.** Run fit, upright, sideways, tablet and touch checks. Inspect keyboard, pointer and touch interaction on desktop and mobile. Check both sides of 800 px, long labels and 44 px phone lesson targets. Refresh affected captures and `docs/guide/captures.json` from the built viewer. For player, input or rendering changes, follow [Reproduce the checks](../docs/guide.md#reproduce-the-checks). Record every choice at both widths in a fresh external directory, compare timelines, inspect frames and replay questionable clips.
- **Installers.** Repository-root `install.ps1` and `install.sh` ship directly from `main`. Keep both names and behaviors paired. Back up superseded files and update game-referenced files in place. Exercise `scripts/test_install.mjs` on each target OS.

## Rust boundaries

Keep maintained Rust files including examples and tests within 400 physical lines. Clippy limits functions to 60 nonblank, noncomment lines, complexity to 15 and arguments to five including `self`. Preserve the sole argument exception for `InputTracker::sample_timed`. Use a narrow `#[expect(..., reason = "...")]` for necessary compatibility exceptions. Never loosen thresholds or add blanket allowances.

Group types with their implementations by domain. Split large implementations into focused private children. Keep `main.rs` and `lib.rs` for wiring. Prefer `pub(super)` or `pub(crate)` internally and explicit public re-exports.

## Validate before push

Use [Build and validate](README.md#build-and-validate) for prerequisites and [the viewer workflow](../.github/workflows/overlay.yml) for current CI flags. Use full tags, matching Chrome and ChromeDriver, loopback access and a fresh coverage directory. The full build creates references and the bundle. The commands use a POSIX shell and `cargo-llvm-cov`.

```sh
python3 web-app/scripts/build_web.py
python3 web-app/scripts/check_rust_size.py
cargo fmt --manifest-path web-app/Cargo.toml -- --check
cargo clippy --locked --manifest-path web-app/Cargo.toml --all-targets --no-default-features -- -D warnings
(cd web-app && cargo cover)
python3 web-app/scripts/page_coverage.py --rust web-app/target/coverage.json
cargo clippy --locked --manifest-path web-app/Cargo.toml --all-targets --target wasm32-unknown-unknown --features web -- -D warnings
cargo audit --file web-app/Cargo.lock
python3 -m unittest discover -s web-app/scripts -p 'test_*.py'
coverage=$(mktemp -d)
NODE_V8_COVERAGE="$coverage/node" node --test web-app/scripts/test_downloads.mjs web-app/scripts/test_install.mjs web-app/scripts/test_webhid.mjs web-app/scripts/test_usb_pad.mjs web-app/scripts/test_sensitivity.mjs
```

For viewer, input or rendering changes, match CI’s 120-second WASM crate budget and ChromeDriver script timeout. Keep broad searches in native `#[test]` cases.

```sh
printf '%s\n' '{"timeouts":{"script":120000}}' > "$coverage/webdriver.json"
WASM_BINDGEN_TEST_WEBDRIVER_JSON="$coverage/webdriver.json" WASM_BINDGEN_TEST_TIMEOUT=120 wasm-pack test --headless --chrome web-app --no-default-features
python3 web-app/scripts/browser_smoke.py --bundle web-app/dist --webhid --coverage "$coverage/browser"
python3 web-app/scripts/page_coverage.py --browser "$coverage/browser" --node "$coverage/node" --missing
python3 web-app/scripts/check_guide.py
```

On Windows and macOS also run the desktop matrix. Keep each target’s checks separate.

```sh
cargo clippy --locked --manifest-path web-app/Cargo.toml --all-targets --features desktop -- -D warnings
cargo test --locked --manifest-path web-app/Cargo.toml --features desktop
cargo build --locked --manifest-path web-app/Cargo.toml --release --features desktop
```

Keep all coverage floors at or above 90%. Raise improved floors and never lower them.

Publishing can start before quality checks finish. For an authorized release, verify CI results, the revision and file hashes in the pulled `latest` image, then check the public deployment separately. Report skipped checks and distinguish simulated input, video review and physical hardware evidence.
