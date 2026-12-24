# Plan: every layout release shows in the UI by itself

**Status, 2026-12-24:** changes 1 to 4 are built, on the author's go ("Yeah, I
think that's fine. This is a hobbyist thing. I don't really need like that to be
perfect."), with DSE 1.5 ([plan](2026-12-24-dse-gyro-mask-and-arrow-shift.md)) as
the first release through them. Change 5 is
[written down](../overlay/deploy/README.md#let-the-server-update-itself) for the
author to run once on the server.

The author, 2026-12-24: another agent works on the UI, and "every single time we
make an update, I want ... the layout to be in the UI. I don't want to have to
... do anything."

**In short:** keep the job we have, which builds the UI from the latest release
tags, and close the four gaps that let a release miss the UI. The last gap is on
the author's server, which has to fetch the new image by itself.

"The image" below is the UI's Docker image, `…-web:latest`.

## What happens today

A push of `main` with a new version's tag starts the UI's job. It reads the
newest tag of each controller, compiles those layouts into the page, and
publishes the image about 80 seconds after the push. The page plays only what is
inside its image. So the UI already follows releases, except when:

| Gap | What happens | Seen |
|---|---|---|
| **1. The layout uses something the UI doesn't know** | The job fails and the old image stays, or worse, it publishes and plays the layout wrong | DSE 1.5 would publish with dead arrow keys and a dead Gyro mode (below) |
| **2. The tag comes after the push to `main`** | The UI waits for the Release run, 20 to 26 minutes, and is skipped if one of that run's tests fails | 1.3: that job was skipped, since the Release run had failed. The first image had failed to upload too, so 1.3 got in 38 minutes after its push, with another UI push |
| **3. Two agents push close together** | An image becomes `latest` only if its commit is still the newest on `main`. A push that builds no image, such as a plan, within those 80 seconds leaves `latest` on the old one | A near miss today: a plan and a UI change were pushed 20 seconds apart |
| **4. The server** | Dockge pulls only when the author clicks | Every release |

## The changes

**1. A layout can't be released until the UI can play it.** `tools.release
check`, run before every tag, also compiles the layout for the UI, in under a
second. The UI's list of reviewed constructs gains the names of inputs and an
enable mask with no buttons, so either stops the check when it is new. Whoever
builds the layout then adds it to the UI in the same push. After the push, the
UI's tests compare the page with the simulator, as now; the layout's agent waits
for that run and fixes what is red.

**2. The UI builds as soon as a release is out.** The Release workflow starts
the UI's job right after it publishes, whatever its own tests say, in place of
waiting for the whole run to pass.

**3. `latest` moves unless a newer image already has it.** The publish job
compares its commit with the one the current `latest` was built from, and tries
a failed upload again. The image also carries its layout versions as a label and in the job's summary.

**4. A layout release touches no generated UI file.** Today it has to rebuild
six generated files under `overlay/` (about 5 MB), where the other agent works.
The two tests that ask for that will check the committed files against the tags
those files name, and the job makes fresh ones for its own tests. Step 9 of
`docs/publishing.md` goes: it also says the image stays behind without that
commit, which stopped being true on 2026-12-24.

**5. The server updates itself.** A timer on the server, set up once, runs every
five minutes in the stack's folder:

```sh
docker compose pull --quiet && docker compose up --detach
```

It restarts the viewer only when there is a new image. It needs no new
container and gives nothing access to Docker, so the viewer stays as closed as
it is. I'd write the two timer files and the three commands to turn it on into
`overlay/deploy/README.md`; the author runs them once. It covers UI changes too.
The stack's `image:` has to end in `:latest`. An image whose tests fail goes
live as well, since publishing doesn't wait for tests; going back is pinning the
earlier one, as the README says.

## Why not have the page read the latest release itself

The page could fetch the newest layouts from GitHub when it opens, as its
download panel does. Then no image and no pull would be needed for a layout. I
don't recommend it: an old page would play a new layout with old code. DSE 1.5
is that case. The image brings the layout and the code that plays it together.
It could be added later on top of change 1.

## DSE 1.5 as the test

The UI has two things of its own that 1.5 breaks, found by compiling 1.5's
changes for it:

- it presses `left_trackpad_click` and `right_trackpad_click` by name, so the
  arrow keys would do nothing with `left_click` and `right_click`;
- it reads a mask of 0 as "some button, but none listed", so Gyro mode would
  never aim. `steam_layout/flow_model.py` reads it the same way, so the
  simulator would agree and no test would fail.

So: build changes 1 to 4, then release DSE 1.5 through them. It passes when the
image has 1.5 without anyone touching the UI by hand, and the arrow keys and
Gyro mode work in it.

## Not in this plan

- Updating a page that is already open: a reload shows the new one.
- Making publishing wait for tests: the author decided against it.
