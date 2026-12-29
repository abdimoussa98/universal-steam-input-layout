// The installer a visitor downloads, built as the page builds it and run on this system against a make-believe Steam.
import test from 'node:test';
import assert from 'node:assert/strict';
import {execFileSync, spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, statSync, writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {installer, logo} from '../web/installer.js';

const system = {win32: 'windows', darwin: 'macos'}[process.platform] ?? 'linux';
const script = readFileSync(new URL(`../web/installer.${system === 'windows' ? 'ps1' : 'sh'}`, import.meta.url), 'utf8');
const vdf = (version, extra = '') => `"controller_mappings"\n{\n\t"version"\t\t"3"\n\t"title"\t\t"Universal Layout :: Always Gyro :: Default :: ${version}${extra}"\n\t"é"\t"100% ^ & \\"x\\""\n}\n`;
const files = (version = '1.10', extra = '') => ['ibex', 'neptune', 'dse'].flatMap(id => ['always', 'hold'].flatMap(gyro => ['default', 'alternative'].map(variant => {
  const bytes = new TextEncoder().encode(vdf(version, extra) + `// ${id} ${gyro} ${variant}\n`);
  return {entry: {filename: `${id}_universal-layout_${gyro}-gyro_${variant}_${version}.vdf`, version, gyro, variant,
    sha256: createHash('sha256').update(bytes).digest('hex')}, bytes: bytes.buffer};
})));
const IBEX = 'ibex_universal-layout_always-gyro_default.vdf';

/** A Steam folder with these templates, and games that use the ones in `used`. */
function steam(t, templates = {}, used = []) {
  const root = join(mkdtempSync(join(tmpdir(), 'steam ü (x86) ')), 'Steam');
  t.after(() => rmSync(join(root, '..'), {recursive: true, force: true}));
  const folder = system === 'macos' ? join(root, 'Steam.AppBundle/Steam/Contents/MacOS/controller_base/templates') : join(root, 'controller_base/templates');
  const games = join(root, 'steamapps/common/Steam Controller Configs/1/config');
  for (const path of [folder, games, join(root, 'userdata')]) mkdirSync(path, {recursive: true});
  for (const [name, text] of Object.entries(templates)) writeFileSync(join(folder, name), text);
  writeFileSync(join(games, 'configset_controller_neptune.vdf'), used.map((name, i) => `"${i}"\n{\n\t"template"\t\t"${name}"\n}\n`).join(''));
  const backups = join(folder, '../universal-layout-backup');
  return {root, folder, read: name => readFileSync(join(folder, name), 'utf8'), names: () => readdirSync(folder).sort(),
    saved: () => existsSync(backups) ? readdirSync(backups).flatMap(day => readdirSync(join(backups, day))).sort() : []};
}
/** Double-clicked, as far as that goes without a hand: the keys come from a pipe, one name in each line. */
async function run(place, what = files(), keys = ['Enter', 'Enter']) {
  const {name, blob} = await installer(system, what, script);
  const home = join(place.root, '..');
  let file = join(home, name);
  writeFileSync(file, Buffer.from(await blob.arrayBuffer()));
  if (system === 'macos') {
    execFileSync('/usr/bin/ditto', ['-x', '-k', file, home]);
    file = file.replace(/\.zip$/, '.command');
    assert.ok(statSync(file).mode & 0o100, 'a Mac runs only what is marked as a program');
  }
  const [program, args] = system === 'windows' ? ['cmd.exe', ['/d', '/c', `""${file}""`]]
    : system === 'macos' ? [file, []] : desktop(file);
  const got = spawnSync(program, args, {input: keys.join('\n') + '\n', encoding: 'utf8', timeout: 60000, windowsVerbatimArguments: true,
    env: {...process.env, UL_STEAM: place.root, UL_QUIET: '1'}});
  assert.equal(got.error, undefined);
  return {...got, text: got.stdout.replace(/\x1b\[[0-9;?]*[A-Za-z]/g, '')};
}
/** What a desktop starts for this file: its Exec line, with the escapes undone as the specification says. */
function desktop(file) {
  const line = /^Exec=(.*)$/m.exec(readFileSync(file, 'utf8'))[1].replace(/\\\\/g, '\\');
  const args = [...line.matchAll(/"((?:[^"\\]|\\.)*)"|(\S+)/g)].map(([, quoted, plain]) => quoted?.replace(/\\(["`$\\])/g, '$1') ?? plain);
  return [args[0], args.slice(1).map(arg => arg === '%k' ? file : arg)];
}

test('a new install puts every layout in Steam’s folder, byte for byte, under names that stay the same', async t => {
  const place = steam(t, {'gamepad_fps.vdf': 'steam’s own'});
  const got = await run(place);
  assert.equal(got.status, 0, got.stdout + got.stderr);
  assert.match(got.text, /new/);
  assert.match(got.text, /[▀▄]{4}/, 'the logo');
  assert.equal(place.names().length, 13);
  for (const {entry, bytes} of files()) assert.deepEqual(readFileSync(join(place.folder, entry.filename.replace('_1.10', ''))), Buffer.from(bytes));
  assert.equal(place.read('gamepad_fps.vdf'), 'steam’s own');
  assert.deepEqual(place.saved(), []);
});

test('it says which older version it replaces, and keeps a copy', async t => {
  const place = steam(t, {'ibex_single-set-default_hold-gyro_1.6.vdf': vdf('1.6'), 'ibex_single-set-default_hold-gyro_1.4.vdf': vdf('1.4'),
    'single-set-default_hold-gyro_90.78.vdf': vdf('90.78')});
  const got = await run(place, files('90.86'));
  assert.equal(got.status, 0, got.stdout + got.stderr);
  assert.match(got.text, /Steam Controller 2 +1\.6 -> 90\.86/);
  assert.match(got.text, /Steam Deck +90\.78 -> 90\.86/);
  assert.match(got.text, /DualSense Edge +90\.86 +new/);
  assert.equal(place.names().length, 12, 'nothing old is left in the list');
  assert.deepEqual(place.saved(), ['ibex_single-set-default_hold-gyro_1.4.vdf', 'ibex_single-set-default_hold-gyro_1.6.vdf', 'single-set-default_hold-gyro_90.78.vdf']);
});

test('a game that uses an old file keeps it, with the new version in it', async t => {
  const old = 'ibex_single-set-default_hold-gyro_1.6.vdf';
  const place = steam(t, {[old]: vdf('1.6')}, [old]);
  const got = await run(place);
  assert.match(got.text, /1 file that games use/);
  assert.equal(place.read(old), place.read(IBEX));
  assert.deepEqual(place.saved(), [old]);
  const again = await run(place, files(), ['Enter']);
  assert.match(again.text, /up to date/);
  assert.deepEqual(place.saved(), [old], 'a second run has nothing to do');
});

test('what was installed before is replaced by a newer version or other numbers, and never by an older one', async t => {
  const place = steam(t);
  await run(place, files('1.9'));
  assert.match((await run(place)).text, /1\.9 -> 1\.10/, 'ten is more than nine');
  assert.match((await run(place, files('1.10', ' :: rws 3.50'))).text, /1\.10, other settings/);
  assert.match(place.read(IBEX), /rws 3\.50/);
  const older = await run(place, files('1.9'), ['Enter']);
  assert.match(older.text, /1\.10 is newer/);
  assert.match(place.read(IBEX), /rws 3\.50/);
});

test('closing it changes nothing', async t => {
  const place = steam(t, {'ibex_single-set-default_hold-gyro_1.6.vdf': vdf('1.6')});
  const got = await run(place, files(), ['Escape']);
  assert.equal(got.status, 0);
  assert.deepEqual(place.names(), ['ibex_single-set-default_hold-gyro_1.6.vdf']);
});

test('a damaged installer installs nothing', async t => {
  const place = steam(t), bad = files();
  bad[5].entry.sha256 = '0'.repeat(64);
  const got = await run(place, bad);
  assert.match(got.text, /damaged/);
  assert.deepEqual(place.names(), []);
});

test('the logo fits a small window', () => {
  const lines = logo();
  for (const line of lines) assert.ok(line.replace(/\x1b\[[0-9;]*m/g, '').length <= 76);
  assert.ok(lines.length <= 8);
});
