// Page bootstrap only. What the layout does is Rust; app.js draws it.
const status = document.querySelector('#status');
// A tunnel may cache stable JS/WASM filenames despite the origin's headers.
// Keep every dependency on the version selected by the freshly loaded HTML.
const bundleVersion = new URL(import.meta.url).searchParams.get('v');
const assetUrl = path => {
  const url = new URL(path, import.meta.url);
  if (bundleVersion) url.searchParams.set('v', bundleVersion);
  return url;
};
// Opening a pairing link in an already-open viewer changes only the fragment.
// Recreate the Rust client so the new session/port takes effect. Guide links stay in the same paired session.
const pairing = () => location.hash.startsWith('#companion=') ? location.hash : '';
const paired = pairing();
window.addEventListener('hashchange', () => {
  if (![...document.querySelectorAll('#guide nav a')].some(link => link.hash === location.hash) && pairing() !== paired) location.reload();
});
try {
  const { installDownloads } = await import(assetUrl('./downloads.js').href);
  installDownloads(assetUrl);
  const { SteamHid } = await import(assetUrl('./steam-hid.js').href);
  window.SteamHid = SteamHid;
  const { default: init, WebHandle } = await import(assetUrl('./pkg/keybind_overlay.js').href);
  await Promise.all([
    init({module_or_path: assetUrl('./pkg/keybind_overlay_bg.wasm')}),
    // The controller measures its captions once. Wait for the four glyphs before measuring.
    document.fonts.load('600 16px "Playground Arrows"', '↑').catch(() => []),
  ]);
  const app = new WebHandle();
  const { Page } = await import(assetUrl('./app.js').href);
  const page = new Page(app);
  window.keybindApp = app;
  document.body.classList.add('ready');
  status.remove();
  window.addEventListener('pagehide', event => {
    if (event.persisted) return;
    page.stop();
    app.destroy();
  });
} catch (error) {
  status.textContent = `Could not start the viewer.\n${error}\nUse a browser with WebAssembly enabled, and serve this folder over HTTPS or localhost.`;
  console.error(error);
}
