# Host the viewer with Dockge and GHCR

```text
Push to main → GitHub Actions builds → GitHub Container Registry
Dockge deploy/update → pull the image from GHCR → serve port 18091
Existing HTTPS tunnel → http://127.0.0.1:18091 → viewer in your browser
```

To try a change before it ships, run it on your own computer. It is served under
the same security headers as the container:

```sh
python3 overlay/scripts/serve_web.py --build --open
```

The image contains Nginx and the static web bundle. GitHub publishes the image;
you deploy and update it through [Dockge](https://github.com/louislam/dockge).
The workflow uses GitHub-hosted runners and its built-in `GITHUB_TOKEN`.
No server API credentials, self-hosted runner, or Terraform is needed.

## First deployment

1. Commit and push these files to `main`. In **Actions → Layout playground**, wait
   for **Publish web image** to finish. You can also use **Run workflow**
   on `main`. The summary supplies your image reference:
   `ghcr.io/<owner>/<repository>-web:latest` (all lowercase).
2. On GitHub, open the new package's **Package settings → Change visibility**
   and select **Public**. GHCR packages start private; a public container image
   can be pulled without a login. The repository can remain private. See
   [GitHub package visibility](https://docs.github.com/en/packages/learn-github-packages/configuring-a-packages-access-control-and-visibility).
3. In Dockge, create a stack named `keybind-viewer`, paste
   [compose.yaml](compose.yaml), and replace the example `image:` with the
   reference from step 1. Deploy the stack. No source checkout or build on the
   server is needed.
4. Point your HTTPS tunnel at `http://127.0.0.1:18091` and use the HTTPS hostname
   in your browser. The port answers **only on the server itself**, so the tunnel
   is the one way in. If the tunnel runs in its own container or on another
   machine, set `VIEWER_BIND=SERVER_LAN_IP` in the stack's `.env` and point the
   tunnel at `http://SERVER_LAN_IP:18091`. Change host port `18091` in
   Compose if it is already occupied; the container listens on `8080`.
5. Plug the Steam Controller 2 or its wireless receiver into your computer,
   click **Connect** in the viewer, and select it in the browser picker. No local
   helper or Steam installation is required for this connection.

Use HTTPS for the public viewer so browser controller APIs are available.
Honor Nginx's `Cache-Control: no-cache` headers in your tunnel/cache settings,
especially for HTML. Each build includes a content-derived version in the
bootstrap, controller script, JS glue and WASM URLs. An updated page therefore
loads current code even when a browser still has the previous scripts cached.
Keep query strings in the tunnel/CDN cache key; a normal page reload after
updating the container loads the new bundle.

## Security

The container serves fixed files and nothing else: no accounts, uploads, database,
cookies or server code. Visitors' controller input never reaches it. A visitor can
therefore only attack Nginx itself, and the rest is there so that a hole in Nginx
would not become a way into your server.

- **The page** may only load its own files, talk to GitHub's release list and
  files, and to the optional helper on the visitor's own computer. Inline scripts,
  frames, plugins and other sites' code are refused, and so is every browser power
  except the controller, sound and copying a path. The policy is one file,
  [security-headers.conf](security-headers.conf); Nginx, the local server and the
  helper all read it.
- **The image** holds Nginx, its libraries and the page: no shell, package manager
  or download tool to go on with.
- **The container** runs as an unprivileged user with no Linux capabilities, a
  read-only disk, a small `/tmp` that can't run programs, and limits on memory,
  CPU, processes, connections and request rate. It sees none of the server's files.
  Only GET and HEAD are answered.
- **Its network** is its own, and only answers. It can't open a connection to the
  internet or to other machines, or look names up. It can still reach ports that are
  open on this server itself, so keep those behind passwords.
- **The build** pins its base image and every GitHub action to an exact hash and
  checks the Rust dependencies for known vulnerabilities. CI starts the finished
  image with the settings in [compose.yaml](compose.yaml) and checks all of the
  above, beside publishing it. Every Monday the image is built again with the
  week's library fixes. Dependabot proposes a newer Nginx weekly and action updates
  monthly: merge them.

**An existing stack keeps its old settings until you paste the new
[compose.yaml](compose.yaml) into Dockge.** Versions before December 23, 2026 opened
port 18091 to the whole network and set no limits.

Two checks, which only look. The first asks your site as visitors do, and reports any
header the tunnel removed or changed. The second runs on the server, needs only that
one file, and says what your container may do that it shouldn't:

```sh
python3 overlay/scripts/check_site_security.py https://your-hostname/
sudo python3 check_container.py keybind-viewer-viewer-1
```

What stays with you: the new images (or [the timer](#let-the-server-update-itself)), updating the server and
tunnel, and who may open the site. If it is only for you, put your tunnel's own login
(Cloudflare Access, Tailscale) in front of it. Never put Dockge itself on the tunnel
without one: it controls every container on the server.

## Updating and choosing a version

Relevant pushes to `main` publish after the web bundle and container build.
Relevant paths include `overlay/**`, shared profile/export code, Ibex profile
sources and the viewer workflow. Pull requests build without publishing.
The web image is published as soon as it is built, about two minutes after a push.
Its tests (formatting, Clippy, Rust, WASM, browser and container) run at the same
time on the same files and don't hold it up. GitHub reports a run whose tests fail:
its image is out by then, so go back to an earlier one as described below until the
next push. CI builds Linux amd64, and publishes the very image that is tested.

Each release has a full commit SHA tag and an immutable `@sha256:...` digest.
A build of `main` also updates `:latest`; an older workflow cannot move that tag
back over a newer one. A layout release starts a build too, so its layouts are in
`:latest` a few minutes after its tag. The run's summary names the image and the
layouts in it.

After publication, use Dockge's stack image update action to pull the image
and recreate the container. **Publishing alone does not update a running
stack.** From the stack directory, the equivalent Compose commands are:

```sh
docker compose pull
docker compose up -d
```

### Let the server update itself

Set this up once and every new image, so every layout release, shows by itself
within five minutes. The stack's `image:` has to end in `:latest`. As root, with
`WorkingDirectory` set to the folder that holds the stack's compose file:

```sh
cat > /etc/systemd/system/keybind-viewer.service <<'EOF'
[Unit]
Description=Fetch the latest layout playground
After=docker.service network-online.target
Wants=network-online.target

[Service]
Type=oneshot
WorkingDirectory=/opt/stacks/keybind-viewer
ExecStart=/usr/bin/docker compose pull --quiet
ExecStart=/usr/bin/docker compose up --detach
EOF
cat > /etc/systemd/system/keybind-viewer.timer <<'EOF'
[Timer]
OnBootSec=2min
OnUnitInactiveSec=5min

[Install]
WantedBy=timers.target
EOF
systemctl daemon-reload
systemctl enable --now keybind-viewer.timer
systemctl start keybind-viewer.service && systemctl status --no-pager keybind-viewer.timer
```

Nothing restarts when there is no new image. `journalctl -u keybind-viewer` shows
what it did, and `systemctl disable --now keybind-viewer.timer` ends it; do that
before you pin an older image. Old images stay on the disk: `docker image prune`
takes them away.

The layout download panel checks GitHub releases whenever opened, independently
of the deployed image version. It labels bundled fallback versions explicitly if
the live check fails. The UI code itself still needs an image update.

Refresh the browser to load the new viewer. To pin a release or roll back,
replace the Compose `image:` with a previous successful run's
`ghcr.io/<owner>/<repository>-web@sha256:<digest>` and redeploy. Keep those
images in GHCR if you want to return to them later.

## Steam Controller in the hosted browser

Open the HTTPS viewer in a desktop browser with WebHID enabled. Click
**Connect** and choose your Steam Controller 2 or its wireless
receiver in the browser's permission dialog. The viewer selects a controller automatically. It reads
buttons, triggers, sticks, capacitive stick touches and trackpad positions
straight from USB, then feeds the same Rust bindings and gesture engine.
Controller input stays on your computer; the container only serves static files.

The picker does not filter by vendor or product ID. Chrome's own device
visibility rules still apply. If a selected device has no compatible input
interface, the viewer displays its name and USB ID without opening it or
sending controller commands. That ID helps identify receiver variants.

The direct connection supports the wired Valve `28de:1302` Triton/Ibex
controller and the `28de:1304` (Proteus) / `28de:1305` (Nereid) wireless
receivers. Other controllers still use the normal Gamepad API: press a button
and select the controller under Settings. Bluetooth and original Steam
Controller HID protocols are not claimed by this decoder.

For wireless input, use a controller already paired with the receiver. The
viewer listens to the receiver's controller interfaces and follows the first
active slot. It supports one controller at a time and retains that slot when
the controller powers off or the receiver is unplugged. To choose another
controller, use **Disconnect**, turn off other controllers, and
connect again. The receiver can stay connected while waiting for its controller;
held controls and timers clear immediately on a radio disconnect report.
The viewer does not change pairing or update controller firmware.

macOS hides a wired Xbox 360 controller from browsers, and an 8BitDo in its Xbox
mode is one to it. **Not picked up?** beside **Connect a controller** has a button
that reads such a controller over WebUSB instead. It only listens, and sends
nothing to the controller. The site's policy allows USB for the site itself only.

If no picker appears, enable HID and USB device requests in the browser's site/device
permissions and try again. Cancelling the dialog leaves the viewer disconnected.
If the browser does not provide WebHID or the page is insecure, the viewer
explains the missing capability. Chrome and Edge provide desktop WebHID;
Brave must allow the site's HID requests. See
[WebHID permissions](https://developer.chrome.com/docs/capabilities/hid).
A permission grant cannot expose an interface blocked by the browser or OS.

Unplugging or stalled input clears held controls and timers. Reconnecting the
same authorized device can resume input; otherwise click **Connect**
again. **Disconnect** closes USB access. Background tabs pause the
viewer and resume only from a fresh report. The browser temporarily disables
the controller's desktop mouse emulation while connected, matching SDL's
transient setting; the controller restores it when the connection stops. It also
asks a Steam Controller 2 for its gyro, which that sends only when asked, so motion
doesn't depend on Steam running.

The browser transport handles permissions and raw reports. Decoding and all
binding/timing logic remain in Rust. The local browser smoke test exercises
the real WASM app with synthetic USB input, including cancellation, denied
permissions, quick tap edges, coordinates, unplug/reconnect and stale input.
Receiver tests also cover unused slots, controller power-off/on and isolation
from other active controllers. Physical wired input was confirmed by the user
in Brave on macOS and Flatpak Chrome on Bazzite. The user also confirmed wireless
`28de:1304` input in Chrome Incognito on Bazzite: L1/R1 change the bindings and
reset on release. The regular browser session had not picked up working
discovery; versioned asset URLs address stale scripts across deployments.

### Optional native companion

The older native companion remains available for existing desktop users. It
is optional for direct USB browser input. Its usage is documented in the
[legacy README](../README.legacy.md#optional-macos-companion-steam-not-required).

## Local validation

```sh
python3 -m unittest discover -s overlay/scripts -p 'test_*.py'
node --test overlay/scripts/test_webhid.mjs overlay/scripts/test_usb_pad.mjs
cargo test --locked --manifest-path overlay/Cargo.toml --features desktop
python3 overlay/scripts/build_web.py
python3 overlay/scripts/browser_smoke.py --bundle overlay/dist --webhid
python3 overlay/scripts/release_manifest.py --bundle overlay/dist --revision "$(git rev-parse HEAD)"
docker build -f overlay/deploy/Dockerfile -t keybind-viewer:test overlay
python3 overlay/scripts/check_site_security.py http://127.0.0.1:18091/   # with the container running
python3 overlay/scripts/check_container.py CONTAINER_NAME
```

The browser suite needs Chrome and a matching ChromeDriver; `--driver` and
`--browser-binary` take explicit paths. It serves the bundle under the container's
security headers. The commands of the retired viewer's suite, including its native
helper checks, are in `overlay/scripts/browser_legacy.py`.
