// What the one pasted line runs, on this system, against a make-believe Steam and release.
import test from 'node:test';
import assert from 'node:assert/strict';
import {execFileSync, spawnSync} from 'node:child_process';
import {createHash} from 'node:crypto';
import {existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync} from 'node:fs';
import {tmpdir} from 'node:os';
import {join} from 'node:path';
import {fileURLToPath, pathToFileURL} from 'node:url';

const system = {win32: 'windows', darwin: 'macos'}[process.platform] ?? 'linux';
const script = new URL(`../../install.${system === 'windows' ? 'ps1' : 'sh'}`, import.meta.url);
const vdf = (version, extra = '') => `"controller_mappings"\n{\n\t"version"\t\t"3"\n\t"title"\t\t"Universal Layout :: Always Gyro :: Default :: ${version}${extra}"\n\t"é"\t"100% ^ & \\"x\\""\n}\n`;
const files = (version = '1.10', ids = ['ibex', 'neptune', 'dse', 'generic']) => ids.flatMap(id => ['always', 'hold'].flatMap(gyro => ['default', 'alternative'].map(variant => {
  const bytes = new TextEncoder().encode(vdf(version) + `// ${id} ${gyro} ${variant}\n`);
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
/** The one line that a visitor pastes, with this release in place of the one on GitHub. */
function run(place, release = files(), keys = ['Enter', 'Enter'], size = '80x24') {
  const home = join(place.root, '..'), zip = join(home, 'release.zip');
  if (release) {
    const list = release.map(({entry: {filename, version}, bytes}) => [`${filename.split('_')[0]}/${filename.replace(version, 'latest')}`, Buffer.from(bytes).toString('base64')]);
    execFileSync(system === 'windows' ? 'python' : 'python3', ['-c', 'import base64, json, sys, zipfile\nwith zipfile.ZipFile(sys.argv[1], "w", 8) as z:\n for n, d in json.load(sys.stdin): z.writestr(n, base64.b64decode(d))', zip], {input: JSON.stringify(list)});
  }
  const [program, args] = system === 'windows'
    ? ['powershell.exe', ['-NoProfile', '-ExecutionPolicy', 'Bypass', '-Command', "[IO.File]::ReadAllText($env:UL_TEST) | iex; \"still open, $ErrorActionPreference, $(@(Get-Command Find-Steam, Show-Screen -ErrorAction Ignore).Count) left\""]]
    : ['/bin/bash', ['-c', 'bash -c "$(cat "$UL_TEST")"; echo still open, Continue, 0 left']];
  const got = spawnSync(program, args, {input: keys.join('\n') + '\n', encoding: 'utf8', timeout: 60000,
    env: {...process.env, UL_STEAM: place.root, UL_QUIET: '1', UL_SIZE: size, COLORTERM: 'truecolor', UL_ZIP: pathToFileURL(zip).href, UL_TEST: fileURLToPath(script)}});
  return {...got, text: got.stdout.replace(/\x1b\[[0-9;?]*[A-Za-z]/g, '')};
}

test('a new install puts every layout in Steam’s folder, byte for byte, under names that stay the same', t => {
  const place = steam(t, {'gamepad_fps.vdf': 'steam’s own'});
  const got = run(place);
  assert.equal(got.status, 0, got.stdout + got.stderr);
  assert.match(got.text, /new/);
  assert.match(got.text, /Universal Layout for Steam Input/);
  assert.match(got.text, /Ready to install/);
  assert.match(got.text, /still open, Continue, 0 left/, 'the terminal stays open, with nothing left behind in it');
  assert.match(got.text, /Generic controller +1\.10 +new/);
  assert.match(got.text, /Enable Steam Input for\s+generic controllers/);
  assert.equal(place.names().length, 17);
  for (const {entry, bytes} of files()) assert.deepEqual(readFileSync(join(place.folder, entry.filename.replace('_1.10', ''))), Buffer.from(bytes));
  assert.equal(place.read('gamepad_fps.vdf'), 'steam’s own');
  assert.deepEqual(place.saved(), []);
});

test('it says which older version it replaces, and keeps a copy', t => {
  const place = steam(t, {'ibex_single-set-default_hold-gyro_1.6.vdf': vdf('1.6'), 'ibex_single-set-default_hold-gyro_1.4.vdf': vdf('1.4'),
    'single-set-default_hold-gyro_90.78.vdf': vdf('90.78')});
  const got = run(place, files('90.86'));
  assert.equal(got.status, 0, got.stdout + got.stderr);
  assert.match(got.text, /Steam Controller 2 +1\.6 → 90\.86 +update/);
  assert.match(got.text, /Steam Deck +90\.78 → 90\.86 +update/);
  assert.match(got.text, /DualSense Edge +90\.86 +new/);
  assert.match(got.text, /A copy of the old files is kept/);
  assert.equal(place.names().length, 16, 'nothing old is left in the list');
  assert.deepEqual(place.saved(), ['ibex_single-set-default_hold-gyro_1.4.vdf', 'ibex_single-set-default_hold-gyro_1.6.vdf', 'single-set-default_hold-gyro_90.78.vdf']);
});

test('a game that uses an old file keeps it, with the new version in it', t => {
  const old = 'ibex_single-set-default_hold-gyro_1.6.vdf';
  const place = steam(t, {[old]: vdf('1.6')}, [old]);
  const got = run(place);
  assert.match(got.text, /1 file your games use will be updated too/);
  assert.equal(place.read(old), place.read(IBEX));
  assert.deepEqual(place.saved(), [old]);
  const again = run(place, files(), ['Enter']);
  assert.match(again.text, /up to date/);
  assert.deepEqual(place.saved(), [old], 'a second run has nothing to do');
});

test('what was installed before is replaced by a newer version or other numbers, and never by an older one', t => {
  const place = steam(t);
  run(place, files('1.9'));
  assert.match(run(place).text, /1\.9 → 1\.10/, 'ten is more than nine');
  writeFileSync(join(place.folder, IBEX), vdf('1.10', ' :: rws 3.50'));
  assert.match(run(place).text, /1\.10 +replaces settings/);
  assert.doesNotMatch(place.read(IBEX), /rws/);
  assert.match(run(place, files('1.9'), ['Enter']).text, /1\.10 +newer, stays/);
  assert.match(place.read(IBEX), /:: 1\.10"/);
});

test('a release from before the generic layouts installs what it has, and says nothing of them', t => {
  const place = steam(t), got = run(place, files('1.10', ['ibex', 'neptune', 'dse']));
  assert.equal(got.status, 0, got.stdout + got.stderr);
  assert.doesNotMatch(got.text, /[Gg]eneric/);
  assert.equal(place.names().length, 12);
  assert.match(run(steam(t), files().slice(0, -1), ['Enter']).text, /not one that this knows/, 'some of them, but not all four');
});

test('closing it changes nothing', t => {
  const place = steam(t, {'ibex_single-set-default_hold-gyro_1.6.vdf': vdf('1.6')});
  const got = run(place, files(), ['Escape']);
  assert.equal(got.status, 0);
  assert.deepEqual(place.names(), ['ibex_single-set-default_hold-gyro_1.6.vdf']);
});

test('it changes nothing without a connection, or with a release it doesn’t know', t => {
  const place = steam(t);
  assert.match(run(place, null, ['Enter']).text, /couldn't be downloaded/);
  assert.match(run(place, files().slice(1), ['Enter']).text, /not one that this knows/);
  assert.deepEqual(place.names(), []);
});

test('a window with room for it has the picture, beside the words, and every screen fits it', t => {
  const old = 'ibex_single-set-default_hold-gyro_1.6.vdf';
  for (const [size, shown] of [['100x21', true], ['99x40', false], ['140x20', false]]) {
    const got = run(steam(t, {[old]: vdf('1.6')}, [old]), files(), undefined, size);
    assert.equal(/▀{20}/.test(got.text), shown, size);
    for (const screen of got.stdout.split('\x1b[2J').slice(1)) {
      const lines = screen.replace(/\x1b\[[0-9;?]*[A-Za-z]/g, '').split(/\r?\n/);
      assert.ok(lines.length <= 21, `${lines.length} lines`);
      for (const line of lines) assert.ok(line.length <= 100, line);
      if (shown) assert.match(lines.join('\n'), /[▀▄] +Universal Layout for Steam Input/);
    }
  }
  assert.match(run(steam(t), null, ['Enter'], '100x21').text, /[▀▄] +The layouts couldn't be downloaded/);
});

test('every screen fits a small window', t => {
  const old = 'ibex_single-set-default_hold-gyro_1.6.vdf';
  for (const screen of run(steam(t, {[old]: vdf('1.6')}, [old])).stdout.split('\x1b[2J').slice(1)) {
    const lines = screen.replace(/\x1b\[[0-9;?]*[A-Za-z]/g, '').split(/\r?\n/);
    assert.ok(lines.length <= 24, `${lines.length} lines`);
    for (const line of lines) assert.ok(line.length <= 80, line);
  }
});
