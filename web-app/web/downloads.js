// Loose Steam templates and browser-owned save dialogs. No paths leave the device.
import {renamed, rewritten} from './sensitivity-file.js';

export function detectOS(nav = navigator) {
  const platform = nav.userAgentData?.platform || nav.platform || nav.userAgent || '';
  if (/android|iphone|ipad/i.test(nav.userAgent || '')) return 'other';
  if (/win/i.test(platform)) return 'windows';
  if (/mac/i.test(platform)) return 'macos';
  if (/linux|steam/i.test(platform)) return 'linux';
  return 'other';
}
export const templatePaths = {
  windows: [['Steam', String.raw`C:\Program Files (x86)\Steam\controller_base\templates`]],
  macos: [['Steam', '~/Library/Application Support/Steam/Steam.AppBundle/Steam/Contents/MacOS/controller_base/templates']],
  linux: [['Steam / SteamOS', '~/.steam/steam/controller_base/templates'],
    ['Alternate Steam install', '~/.local/share/Steam/controller_base/templates'],
    ['Steam Deck', '/home/deck/.steam/steam/controller_base/templates'],
    ['Flatpak Steam', '~/.var/app/com.valvesoftware.Steam/.local/share/Steam/controller_base/templates']],
  other: [['Inside your Steam installation', 'controller_base/templates']],
};
const repository = 'abdimoussa98/universal-steam-input-layout';
// The line that installs the latest release, and where to paste it. The scripts it runs are in the repository.
const script = `https://raw.githubusercontent.com/${repository}/main/install`;
const unix = `bash -c "$(curl -fsSL ${script}.sh)"`;
const lines = {windows: `irm ${script}.ps1 | iex`, macos: unix, linux: unix};
const hash = async bytes => Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256', bytes)),
  n => n.toString(16).padStart(2, '0')).join('');
const api = `https://api.github.com/repos/${repository}`;
// Up to the version named here a release has always gyro alone, under its older file names.
const controllers = {ibex: ['Steam Controller 2', 'ibex_', '1.8'], neptune: ['Steam Deck', '', '90.84'], dse: ['DualSense Edge', 'dse_', '1.9'],
  // The first release of this one may still have to come.
  generic: ['Generic controller', 'generic_', '0']};
const variants = {default: 'Default', alternative: 'Alternative'};
export const gyros = {always: 'Always gyro', hold: 'Hold gyro'};
const gyroOf = entry => entry.gyro ?? 'always';
function releaseInfo(tag) {
  const match = /^(ibex|neptune|dse|generic)-v(\d+(?:\.\d+)+)$/.exec(tag || '');
  return match && {id: match[1], version: match[2]};
}
function newer(a, b) {
  const left = a.split('.').map(Number), right = b.split('.').map(Number);
  for (let i = 0; i < Math.max(left.length, right.length); i++) {
    if ((left[i] || 0) !== (right[i] || 0)) return (left[i] || 0) > (right[i] || 0);
  }
  return false;
}
const gyrosOf = (id, version) => newer(version, controllers[id][2]) ? Object.keys(gyros) : ['always'];
function filenameFor(id, gyro, variant, version) {
  return newer(version, controllers[id][2]) ? `${id}_universal-layout_${gyro}-gyro_${variant}_${version}.vdf`
    : `${controllers[id][1]}single-set-${variant}_hold-gyro_${version}.vdf`;
}
export function layoutUrl(entry, base) {
  if (!entry.release) return new URL(entry.filename, base);
  const {id, version} = releaseInfo(entry.release);
  return new URL(`https://raw.githubusercontent.com/${repository}/${entry.release}/versions/${id}/${version}/${entry.filename}`);
}
export async function latestPublishedLayouts(fetcher = fetch) {
  const get = async url => {
    const response = await fetcher(url, {cache: 'no-store', signal: AbortSignal.timeout(10000)});
    if (!response.ok) throw new Error('GitHub releases are unavailable.');
    return response.json();
  };
  const latest = {};
  // Releases are sorted by publication time, not version or controller. Include
  // all pages so backfilled releases cannot hide a newer version.
  for (let page = 1; ; page++) {
    if (page > 100) throw new Error('Could not finish checking releases.');
    const releases = await get(`${api}/releases?per_page=100&page=${page}`);
    if (!Array.isArray(releases)) throw new Error('Invalid release list.');
    for (const release of releases) {
      const info = releaseInfo(release.tag_name);
      if (info && !release.draft && !release.prerelease
        && (!latest[info.id] || newer(info.version, latest[info.id].version)))
        latest[info.id] = {...info, tag: release.tag_name};
    }
    if (releases.length < 100) break;
  }
  const groups = await Promise.all(Object.keys(controllers).filter(id => latest[id] || id !== 'generic').map(async id => {
    const release = latest[id];
    if (!release) throw new Error(`No published release for ${id}.`);
    const files = await get(`${api}/contents/versions/${id}/${release.version}?ref=${release.tag}`);
    if (!Array.isArray(files)) throw new Error('Invalid release files.');
    return gyrosOf(id, release.version).flatMap(gyro => Object.keys(variants).map(variant => {
      const filename = filenameFor(id, gyro, variant, release.version);
      const file = files.find(file => file.name === filename && file.type === 'file');
      return {controller: controllers[id][0], gyro, variant, version: release.version, filename,
        release: release.tag, bytes: file?.size, git_sha1: file?.sha};
    }));
  }));
  return validateCatalog({layouts: groups.flat()});
}
export async function currentLayouts(assetUrl, fetcher = fetch) {
  try {
    return {entries: await latestPublishedLayouts(fetcher), live: true};
  } catch {
    const response = await fetcher(assetUrl('./layouts/index.json'), {cache: 'no-store'});
    if (!response.ok) throw new Error('Could not check releases or load bundled layouts. Close this panel and try again.');
    return {entries: validateCatalog(await response.json()), live: false};
  }
}
// Layouts are about 1 MB. Nothing a release list claims should make the page fetch or hold far more.
const largestFile = 32 * 1024 * 1024;
export function validateCatalog(catalog) {
  const entries = catalog?.layouts;
  const names = new Set();
  if (!Array.isArray(entries) || !entries.length) throw new Error('No layouts are available.');
  for (const entry of entries) {
    const release = releaseInfo(entry.release);
    const verified = entry.release
      ? release && entry.version === release.version && entry.controller === controllers[release.id][0]
        && gyrosOf(release.id, release.version).includes(gyroOf(entry))
        && entry.filename === filenameFor(release.id, gyroOf(entry), entry.variant, release.version) && /^[a-f0-9]{40}$/.test(entry.git_sha1)
      : /^[a-f0-9]{64}$/.test(entry.sha256);
    if (!/^[a-z0-9][a-z0-9_.-]*\.vdf$/.test(entry.filename) || names.has(entry.filename)
      || !verified || !Number.isSafeInteger(entry.bytes) || entry.bytes <= 0 || entry.bytes > largestFile
      || !Object.hasOwn(variants, entry.variant) || !Object.hasOwn(gyros, gyroOf(entry)) || typeof entry.controller !== 'string'
      || !/^\d+(\.\d+)+$/.test(entry.version)) throw new Error('Invalid layout download list.');
    names.add(entry.filename);
  }
  return entries;
}
export async function loadFiles(entries, base, fetcher = fetch) {
  return Promise.all(entries.map(async entry => {
    const response = await fetcher(layoutUrl(entry, base), {signal: AbortSignal.timeout(20000)});
    if (!response.ok) throw new Error(`Could not download ${entry.filename}. Try again.`);
    const bytes = await response.arrayBuffer();
    const sha256 = await hash(bytes);
    let matches = sha256 === entry.sha256;
    if (entry.release) {
      // GitHub's contents API identifies the exact tagged Git blob. Verify its
      // header and bytes, then retain SHA-256 for local-file conflict checks.
      const blob = await new Blob([`blob ${bytes.byteLength}\0`, bytes]).arrayBuffer();
      const sha1 = Array.from(new Uint8Array(await crypto.subtle.digest('SHA-1', blob)),
        n => n.toString(16).padStart(2, '0')).join('');
      matches = sha1 === entry.git_sha1;
    }
    if (bytes.byteLength !== entry.bytes || !matches)
      throw new Error(`Download verification failed for ${entry.filename}. Reload the viewer and try again.`);
    // Verify the tagged file before updating the old layer title. Preserve the BOM and line endings.
    if (entry.release) {
      const source = new TextDecoder('utf-8', {fatal: true, ignoreBOM: true}).decode(bytes);
      const updated = source
        .replace(/("title"[ \t]+)"Menu Keys"/g, '$1"Menu"')
        .replaceAll('Temp Cursor Gyro', 'Held Gyro Cursor')
        .replaceAll('Cursor Gyro', 'Gyro Cursor')
        .replaceAll('Temporary Gyro', 'Held Gyro')
        .replaceAll('Temp Gyro', 'Held Gyro');
      if (updated !== source) {
        const data = new TextEncoder().encode(updated).buffer;
        return {entry: {...entry, bytes: data.byteLength, sha256: await hash(data)}, bytes: data};
      }
    }
    return {entry: {...entry, sha256}, bytes};
  }));
}
/** The same files with a visitor's sensitivity in them, under names of their own. They were checked as they were released. */
export async function customFiles(files, chosen) {
  return Promise.all(files.map(async ({entry, bytes}) => {
    let changed;
    try { changed = rewritten(bytes, chosen); }
    catch (error) { throw new Error(`${entry.filename} can’t take your sensitivity: ${error.message}. Choose “Layout defaults” for the original.`); }
    return {entry: {...entry, filename: renamed(entry.filename, chosen), sha256: await hash(changed)}, bytes: changed};
  }));
}
/** What is chosen, in the words of the page. */
export function sensitivityText({rws, dots, zone, stick, named}) {
  const dead = named.find(([name]) => name === 'deadzone');
  return `RWS ${(rws / 100).toFixed(2)}, ${dots} dots, zone ${zone / 100}\u00a0°/s, stick ${stick.join('\u00a0/\u00a0')}${dead ? `, dead zones ${dead[1].replace('-', '\u00a0% and\u00a0')}\u00a0%` : ''}`;
}
export async function saveFiles(directory, files, progress = () => {}) {
  // Check every existing filename before writing anything. Preserve edited templates.
  const pending = [];
  let unchanged = 0;
  for (const file of files) {
    let existing;
    try { existing = await directory.getFileHandle(file.entry.filename); }
    catch (error) { if (error.name !== 'NotFoundError') throw error; }
    if (existing) {
      const bytes = await (await existing.getFile()).arrayBuffer();
      if (await hash(bytes) !== file.entry.sha256)
        throw new Error(`${file.entry.filename} already exists with different contents. Choose another folder or rename the existing file.`);
      unchanged++;
    } else pending.push(file);
  }
  let saved = 0;
  for (const {entry, bytes} of pending) {
    const handle = await directory.getFileHandle(entry.filename, {create: true});
    await writeFile(handle, bytes);
    saved++;
    progress(saved, unchanged);
  }
  return {saved, unchanged};
}
async function writeFile(handle, bytes) {
  const stream = await handle.createWritable();
  try { await stream.write(bytes); await stream.close(); }
  catch (error) { await stream.abort().catch(() => {}); throw error; }
}

/** To wherever the browser puts its downloads. The page neither knows nor changes where that is. */
function send(name, blob) {
  const url = URL.createObjectURL(blob);
  const download = document.createElement('a');
  download.href = url; download.download = name;
  document.body.append(download); download.click(); download.remove();
  setTimeout(() => URL.revokeObjectURL(url), 30000);
}

export function installDownloads(assetUrl) {
  const dialog = document.querySelector('#downloads');
  const list = dialog.querySelector('.layout-list');
  const status = dialog.querySelector('[role=status]');
  const save = dialog.querySelector('#save-layouts');
  const how = dialog.querySelector('.one-line-how'), line = dialog.querySelector('.code-block'), copyLine = line.querySelector('button');
  const close = dialog.querySelector('.close-downloads');
  const os = dialog.querySelector('#template-os');
  const paths = dialog.querySelector('.template-paths');
  const source = document.createElement('p'); source.className = 'download-source';
  list.before(source);
  const demoIdentity = document.createElement('p'); demoIdentity.className = 'demo-identity';
  list.before(demoIdentity);
  const [mine, own, change] = ['mine', 'own', 'change'].map(name => dialog.querySelector(`#download-${name}`));
  const yours = dialog.querySelector('.yours'), aims = dialog.querySelector('.download-gyros'), setting = dialog.querySelector('.download-generic');
  const custom = dialog.querySelector('#customize'), fields = dialog.querySelector('#file-fields');
  let entries, busy = false, loadGeneration = 0, used = null, opener, edit, editor;
  function working(on) {
    busy = on;
    for (const button of [save, close, fields, own, mine]) button.disabled = on;
  }
  /** The command for the system chosen. */
  const steps = {
    windows: ['Press the Windows key and type PowerShell.', 'Press Enter to open it.', 'Paste with Ctrl + V and press Enter.'],
    macos: ['Press ⌘ + Space and type Terminal.', 'Press Return to open it.', 'Paste with ⌘ + V and press Return.'],
    linux: ['On Steam Deck, switch to Desktop Mode.', 'Open your terminal, such as Konsole.', 'Paste with Ctrl + Shift + V and press Enter.'],
  };
  const manual = dialog.querySelector('#manual');
  let copied;
  function resetCopy() {
    copyLine.classList.remove('done');
    copyLine.querySelector('span').textContent = 'Copy command';
    if (status.textContent === 'Command copied.') status.textContent = '';
  }
  function offer() {
    const command = lines[os.value];
    clearTimeout(copied);
    resetCopy();
    line.hidden = !command || Boolean(used);
    line.querySelector('code').textContent = command ?? '';
    const instructions = dialog.querySelector('#install-steps');
    instructions.replaceChildren(...(line.hidden ? [] : steps[os.value]).map(text => {
      const item = document.createElement('li');
      item.textContent = text;
      return item;
    }));
    if (line.hidden) manual.open = true;
    dialog.querySelector('#one-line-title').textContent = used ? 'Install custom layouts' : 'Install with one line';
    manual.querySelector('.file-title').textContent = used ? 'Save custom files' : 'Or save the files yourself';
    how.textContent = used ? 'Save the files with your sensitivity below, then move them to Steam’s templates folder.'
      : command ? 'Review the proposed changes before you confirm.'
        : 'This works on Windows, macOS and Linux. Choose the one you use Steam on.';
  }
  const nameOf = filename => used ? renamed(filename, used) : filename;
  function use(values) {
    if (busy) return;
    used = values;
    editor.selectCustom(Boolean(used));
    mine.hidden = !editor.values;
    mine.parentNode.hidden = mine.hidden;
    yours.textContent = used ? `Your sensitivity: ${sensitivityText(used)}.` : 'Using layout defaults.';
    for (const [button, on] of [[mine, used], [own, !used]]) button.setAttribute('aria-pressed', String(Boolean(on)));
    for (const link of list.querySelectorAll('a')) link.download = nameOf(link.dataset.filename);
    offer();
  }
  mine.onclick = () => use(editor.values);
  own.onclick = () => { use(null); custom.open = false; };
  change.onclick = event => {
    event.preventDefault();
    if (busy) return;
    opener = null;
    dialog.close();
    edit();
  };
  const fetched = async wanted => {
    const files = await loadFiles(wanted, assetUrl('./layouts/'));
    return used ? customFiles(files, used) : files;
  };
  const supported = isSecureContext && typeof window.showDirectoryPicker === 'function';
  const saveAsSupported = isSecureContext && typeof window.showSaveFilePicker === 'function';
  save.hidden = !supported;
  dialog.querySelector('.download-help').textContent = (supported
    ? 'Or choose a folder to save all the files together. ' : '') + (saveAsSupported
    ? 'Select a layout below to choose its filename and save location.'
    : 'Download each file below. To choose a folder for each file, enable “Ask where to save” in your browser’s download settings. File pickers are available in Chrome or Edge over HTTPS or localhost.');
  copyLine.onclick = async () => {
    try {
      await navigator.clipboard.writeText(line.querySelector('code').textContent);
      status.textContent = 'Command copied.';
      copyLine.classList.add('done');
      copyLine.querySelector('span').textContent = 'Copied';
      clearTimeout(copied);
      copied = setTimeout(resetCopy, 2000);
    }
    catch { status.textContent = 'Select the command and copy it yourself.'; }
  };
  os.value = detectOS();
  function renderPaths() {
    paths.replaceChildren();
    for (const [label, path] of templatePaths[os.value]) {
      const row = document.createElement('div');
      const title = document.createElement('span'); title.textContent = label;
      const code = document.createElement('code'); code.textContent = path;
      const copy = document.createElement('button'); copy.type = 'button'; copy.textContent = 'Copy';
      copy.setAttribute('aria-label', `Copy ${label} template path`);
      copy.onclick = async () => {
        try { await navigator.clipboard.writeText(path); status.textContent = 'Template path copied.'; }
        catch { status.textContent = 'Select the path text and copy it manually.'; }
      };
      row.append(title, code, copy); paths.append(row);
    }
  }
  os.onchange = () => { renderPaths(); offer(); };
  renderPaths();
  close.onclick = () => dialog.close();
  // Back or Forward can change Guide topics while the dialog is open.
  // Leave focus with the destination and never dismiss a file operation.
  window.addEventListener('hashchange', () => {
    if (!dialog.open || busy) return;
    opener = null;
    dialog.close();
  });
  dialog.addEventListener('cancel', event => { if (busy) event.preventDefault(); });
  dialog.addEventListener('close', () => {
    if (dialog.open) return;
    editor.changed = null;
    opener?.focus();
  });
  async function load() {
    const generation = ++loadGeneration;
    entries = null; aims.hidden = setting.hidden = true;
    list.replaceChildren(); source.textContent = '';
    save.disabled = true;
    status.textContent = 'Checking published releases…';
    try {
      const result = await currentLayouts(assetUrl);
      if (generation !== loadGeneration) return;
      entries = result.entries;
      source.textContent = result.live ? 'Latest published releases · checked just now on GitHub.'
        : 'Could not check GitHub. Showing bundled versions, which may be older. Reopen this panel to retry.';
      for (const controller of new Set(entries.map(entry => entry.controller))) {
        const card = document.createElement('section');
        const title = document.createElement('h3');
        title.textContent = Object.entries(controllers).find(([, [label]]) => label === controller)?.[0] || controller;
        card.append(title);
        const own = entries.filter(entry => entry.controller === controller);
        const both = new Set(own.map(gyroOf)).size > 1;
        let group;
        for (const entry of own) {
          if (both && group !== gyroOf(entry)) {
            const heading = document.createElement('h4');
            heading.textContent = gyros[group = gyroOf(entry)];
            card.append(heading);
          }
          const link = document.createElement('a');
          link.href = layoutUrl(entry, assetUrl('./layouts/'));
          link.dataset.filename = entry.filename;
          link.download = nameOf(entry.filename);
          link.textContent = `${variants[entry.variant]} · v${entry.version}`;
          if (both) link.setAttribute('aria-label', `${title.textContent}, ${gyros[group]}, ${link.textContent}`);
          link.onclick = async event => {
            // The file that came with the page, as it is, needs nothing but its link.
            if (!entry.release && !saveAsSupported && !used) return;
            event.preventDefault();
            if (busy) return;
            const filename = nameOf(entry.filename);
            working(true);
            let choosing = saveAsSupported;
            try {
              // Open before any fetch/await can consume the click's user activation.
              const handle = saveAsSupported ? await window.showSaveFilePicker({
                id: 'steam-layout-file', startIn: 'downloads', suggestedName: filename,
                types: [{description: 'Steam Input template', accept: {'application/octet-stream': ['.vdf']}}],
              }) : null;
              choosing = false;
              status.textContent = `Downloading ${filename}…`;
              const [file] = await fetched([entry]);
              if (handle) {
                await writeFile(handle, file.bytes);
                status.textContent = `Saved ${handle.name}.`;
                return;
              }
              send(filename, new Blob([file.bytes], {type: 'application/octet-stream'}));
              status.textContent = `Sent ${filename} to your browser’s downloads.`;
            } catch (error) {
              status.textContent = choosing && error.name === 'AbortError'
                ? 'File selection canceled. No file saved.'
                : `Could not save the file. ${error.message || 'Choose a writable location and try again.'}`;
            }
            finally { working(false); }
          };
          card.append(link);
        }
        list.append(card);
      }
      setting.hidden = !entries.some(entry => entry.controller === controllers.generic[0]);
      aims.hidden = !entries.some(entry => gyroOf(entry) === 'hold');
      status.textContent = `${entries.length} loose VDF files · no archive to unpack.`;
      save.disabled = false;
    } catch (error) { if (generation === loadGeneration) status.textContent = error.message; }
  }
  window.openLayoutDownloads = ({panel, transferred, change: back}) => {
    if (dialog.open) return;
    [editor, edit, opener] = [panel, back, document.activeElement];
    editor.changed = use;
    custom.open = false;
    manual.open = false;
    use(transferred || editor.preferCustom ? editor.values : null);
    const demo = window.keybindApp && JSON.parse(window.keybindApp.diagnostic_snapshot());
    demoIdentity.textContent = demo ? `The demo runs ${demo.layout}. Newer downloads may differ from this built-in version.` : '';
    dialog.showModal();
    dialog.scrollTop = 0;
    void load();
  };
  save.onclick = async () => {
    if (busy || !entries) return;
    working(true);
    let saved = 0, choosing = true;
    try {
      // Must happen directly in the click handler, before fetching any files.
      const directory = await window.showDirectoryPicker({id: 'steam-layout-templates', mode: 'readwrite', startIn: 'downloads'});
      choosing = false;
      status.textContent = 'Preparing layouts…';
      const files = await fetched(entries);
      const result = await saveFiles(directory, files, count => {
        saved = count; status.textContent = `Saved ${count} files…`;
      });
      status.textContent = `Saved ${result.saved} files to ${directory.name}.${result.unchanged ? ` ${result.unchanged} identical files already present.` : ''}`;
    } catch (error) {
      status.textContent = error.name === 'AbortError' && choosing ? 'Folder selection canceled. No files saved.'
        : `${saved ? `${saved} files saved before stopping. ` : 'No files saved. '}${error.message || 'Could not save files. Choose a writable folder and try again.'}`;
    } finally { working(false); }
  };
}
