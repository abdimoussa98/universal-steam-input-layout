# Browser demo and adapter development

These rules apply to the Rust overlay, browser viewer, and companion adapters.
Preserve controller mappings, gesture timing, serialization, diagnostic IDs, and
visible behavior when reorganizing code. Keep unrelated layout files untouched.

## Organization

- Keep every maintained Rust file at or below 400 physical lines, including tests
  and examples. Run `python3 web-app/scripts/check_rust_size.py` from the repo root.
- Clippy enforces a maximum of 60 function lines (excluding blank/comment lines),
  cognitive complexity 15, and five arguments including `self`.
- Split by responsibility: profiles, input, gestures, rendering, and platform
  transport. Avoid generic `utils`/`helpers` buckets and arbitrary numbered files.
- Keep types and implementations in the same domain module. A large type's
  implementation may use focused child modules in that domain.
- Keep `main.rs` and `lib.rs` focused on wiring. Keep implementation modules private;
  use `pub(super)` or `pub(crate)` internally and explicit public re-exports.
- The page's scripts in `web/` only draw and pass on what a hand did; what a press
  means and when is Rust's. One file per part of the page: shapes in `art.js`, element
  and pointer helpers in `dom.js`, one class for each thing drawn. A new file goes in
  `SCRIPTS` in both `release_manifest.py` and `platform/server/request.rs`.
- All four controller families share one page and one drawing code; only `art.js` differs. A key that is
  called something else on one, as Create on the Edge, is in its `printed` there.
- All of the controller fits every window. `style.css` says how large it is, times
  `--size`, which the visitor sets and is 1 where it fits, and `--share`, a
  controller's own in `art.js` where there is plenty of room, and in `--form` how much is
  drawn (`whole`, or only the `controls` without the grips). `stage.js` measures how
  large that came out, never the window, and makes the words larger on a small drawing,
  up to `most` in `art.js`. Hover rules stay inside `@media (hover:hover)`.
- `pointer.js` says what a press on a stick or pad is for: Click is the default and Touch is the other manual choice.
  Both is automatic while a controller supplies the thumb inputs. Preserve the manual choice across connections.
  Touch leaves thumb buttons idle. Bumpers, triggers and back buttons work in either mode. What feels a touch comes with the layout. Anything new to press has to answer to each. A
  click reaches the engine as a thumb that isn't felt (`Input::Feel`), so no touch bind runs.
  The drawing says what both do in either mode; `data-lead` on a stick or pad says which is in use: on a stick those words are the brighter ones.
- The page has two halves, the playground and the Guide (including Sensitivity). `pages()` in `app.js` shows one by the address, and the playground
  keeps up without drawing while the other is open.
- See [the shared Guide modules](../docs/guide.md#shared-modules) before editing a lesson.
  Keep bindings and input timing in the Playground engine. Use one catalog and a single mounted
  player for desktop and mobile. Capture documentation from the built viewer with the scripts
  linked there. Validate both the presence and absence of controller-specific lessons.
- Sensitivity: `sensitivity.js` has only the sums, `sensitivity-file.js` finds and writes the values in a VDF by
  the names Steam shows, and the panel and pictures draw. It opens with the layout's own numbers (`playground/aim.rs`), so
  write none of them into the page. One number is chosen for the stick: the ramps and the held modifiers keep their share of it. The gyro cursor's own zone and steps are never written to.
  A changed layout's file name and title say its numbers.
- `install.ps1` (Windows) and `install.sh` (macOS and Linux) in the root are the one-line install. People run them from `main`,
  so never move or rename them, and a push to `main` is their release. Both do the same: change both, and `test_install.mjs` runs
  the one for the system it is on. They install under names without a version. An old file goes to a backup folder, unless a
  game's settings name it: that one stays and gets the new version, or the game would lose its layout.
- Preserve the existing public API during refactors. Do not add blanket lint
  allowances or raise thresholds to pass. A necessary compatibility exception
  must use a narrowly scoped `#[expect(..., reason = "...")]`. The existing
  `InputTracker::sample_timed` signature is the sole argument-count exception.

## Validation

Run these from the repository root before finishing:

```sh
python3 web-app/scripts/check_rust_size.py
cargo fmt --manifest-path web-app/Cargo.toml -- --check
cargo clippy --locked --manifest-path web-app/Cargo.toml --all-targets --no-default-features -- -D warnings
(cd overlay && cargo cover)   # the native tests, with coverage: cargo install cargo-llvm-cov
python3 web-app/scripts/page_coverage.py --rust web-app/target/coverage.json
cargo clippy --locked --manifest-path web-app/Cargo.toml --all-targets --target wasm32-unknown-unknown --features web -- -D warnings
node --test web-app/scripts/test_downloads.mjs web-app/scripts/test_install.mjs web-app/scripts/test_webhid.mjs web-app/scripts/test_usb_pad.mjs web-app/scripts/test_sensitivity.mjs
python3 -m unittest discover -s web-app/scripts -p 'test_*.py'
```

On Windows or macOS, also run strict Clippy and tests with `--features desktop`.
For viewer/input/rendering changes, build with `python3 web-app/scripts/build_web.py`,
run `WASM_BINDGEN_TEST_TIMEOUT=120 wasm-pack test --headless --chrome web-app --no-default-features`, then
`python3 web-app/scripts/browser_smoke.py --bundle web-app/dist --webhid`.
That suite with `--coverage <folder>`, then `page_coverage.py --browser <folder>`, says how much of each script ran.
`coverage.json` holds what every number has to reach, never under 90. Raise one that has grown; never lower one.
Each kind of control × each way to press it × Click and Touch has its outcome in the table of `browser_ways.py`, and each
kind of controller has its lines in `browser_players.py`. A new control, way or controller needs its line there. A fault gets a failing test before its fix.
The library's tests share 20 seconds in the browser, on a machine half as fast as
yours: keep a broad search native only, with a plain `#[test]`.
A new control or word must pass the suite's `fit` and its phone parts too: `upright`, `sideways`, `tablet` and `touch`.
A gesture to watch is a scene in `src/playground/recipes/list.rs`: a script of inputs with a line for each act. Give it a row
in the tables of `tests/recipes.rs` and `tests/story.rs`. Its ways out are found by trying them, never written down.
Companion tests and browser checks need loopback networking. Browser checks need
matching Chrome/ChromeDriver; the smoke script accepts explicit executable paths.

The overlay workflow runs these checks beside publishing, which waits for none of them,
so run them before you push; native adapter checks run
on their respective OS. Keep the matrix intact: a host-only or default-feature
Clippy invocation does not check browser or Windows code. Report unrun hardware
or platform checks explicitly. Do not claim simulated input proves hardware support.
