// One file to double-click that puts the layouts in Steam's templates folder. The script that does it is `installer.ps1` on
// Windows and `installer.sh` elsewhere; this packs the layouts and the logo into it. Nothing is fetched when it runs.

const NAME = 'Install Universal Layout';
const devices = {ibex: 'Steam Controller 2', neptune: 'Steam Deck', dse: 'DualSense Edge'};

const PAD = [
  '....gggg........gggg....',
  '..gggggggggggggggggggg..',
  '.gggwggggggggggggggyggg.',
  '.ggwwwggggggggggggbgrgg.',
  'ggggwgggggddddgggggpgggg',
  'gggggggggggggggggggggggg',
  'ggggggdddggggggdddgggggg',
  'ggggggdddggggggdddgggggg',
  'gggggggggggggggggggggggg',
  'ggggggg..........ggggggg',
  'gggggg............gggggg',
  '.gggg..............gggg.',
];
const INK = {g: [131, 211, 192], d: [24, 58, 52], w: [240, 246, 244], y: [245, 208, 96], b: [104, 160, 235], r: [255, 120, 110], p: [176, 130, 240], t: [240, 246, 244]};
const LETTERS = {U: ['t.t', 't.t', 't.t', 't.t', 'ttt'], N: ['tt.', 't.t', 't.t', 't.t', 't.t'], I: ['t', 't', 't', 't', 't'],
  V: ['t.t', 't.t', 't.t', 't.t', '.t.'], E: ['ttt', 't..', 'tt.', 't..', 'ttt'], R: ['tt.', 't.t', 'tt.', 't.t', 't.t'],
  S: ['ttt', 't..', 'ttt', '..t', 'ttt'], A: ['.t.', 't.t', 'ttt', 't.t', 't.t'], L: ['t..', 't..', 't..', 't..', 'ttt'],
  Y: ['t.t', 't.t', '.t.', '.t.', '.t.'], O: ['ttt', 't.t', 't.t', 't.t', 'ttt'], T: ['ttt', '.t.', '.t.', '.t.', '.t.']};
const word = text => [0, 1, 2, 3, 4].map(row => [...text].map(letter => LETTERS[letter][row]).join('.'));
/** The controller and the name, in half blocks: each line of text is two rows of dots. */
export function logo() {
  const words = [...word('UNIVERSAL'), '', '', ...word('LAYOUT')];
  const dots = PAD.map((row, i) => `${row}....${words[i]}`.padEnd(66, '.'));
  const color = (dot, layer) => `\x1b[${layer};2;${INK[dot].join(';')}m`;
  return dots.filter((_, i) => i % 2 === 0).map((top, i) => [...top].map((above, x) => {
    const below = dots[2 * i + 1][x];
    if (above === '.' && below === '.') return ' ';
    if (above === '.') return `${color(below, 38)}▄\x1b[0m`;
    return `${color(above, 38)}${below === '.' ? '' : color(below, 48)}▀\x1b[0m`;
  }).join('').trimEnd());
}

const base64 = bytes => {
  let text = '';
  for (let i = 0; i < bytes.length; i += 0x8000) text += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return btoa(text);
};
const packed = async bytes => new Uint8Array(await new Response(new Blob([bytes]).stream().pipeThrough(new CompressionStream('gzip'))).arrayBuffer());

/** The logo and layouts as lines that are comments to every program that reads the file. */
async function payload(files) {
  const lines = logo().map(line => `#ART ${line}`);
  for (const {entry, bytes} of files) {
    const id = /^(ibex|dse)_/.exec(entry.filename)?.[1] ?? 'neptune', gyro = entry.gyro ?? 'always';
    lines.push(['#FILE ' + id, devices[id], gyro, entry.variant, entry.version, entry.sha256].join('|'),
      ...base64(await packed(bytes)).match(/.{1,120}/g).map(line => `#=${line}`));
  }
  return [...lines, '#END'];
}

const crc = bytes => {
  let sum = -1;
  for (const byte of bytes) { sum ^= byte; for (let i = 0; i < 8; i++) sum = sum >>> 1 ^ (sum & 1 && 0xedb88320); }
  return ~sum >>> 0;
};
/** A zip with one file in it that is marked as a program, which a plain download can't be. */
function program(name, text) {
  const bytes = new TextEncoder().encode(text), title = new TextEncoder().encode(name);
  const block = (size, fields) => {
    const view = new DataView(new ArrayBuffer(size));
    for (const [at, value, long] of fields) long ? view.setUint32(at, value, true) : view.setUint16(at, value, true);
    return new Uint8Array(view.buffer);
  };
  // Version, flags, method, time and date (1 January 1980), then what is common to both headers.
  const common = at => [[at, 20], [at + 8, 33], [at + 10, crc(bytes), true], [at + 14, bytes.length, true], [at + 18, bytes.length, true], [at + 22, title.length]];
  const local = block(30, [[0, 0x04034b50, true], ...common(4)]);
  const central = block(46, [[0, 0x02014b50, true], [4, 0x0314], ...common(6), [38, 0o100755 * 65536, true]]);
  const end = block(22, [[0, 0x06054b50, true], [8, 1], [10, 1], [12, 46 + title.length, true], [16, 30 + title.length + bytes.length, true]]);
  return new Blob([local, title, bytes, central, title, end], {type: 'application/zip'});
}

/** The script by itself, to run from one pasted line. With no layouts packed, it takes those of the latest release. */
export function pasted(system, script) {
  const text = script.replace(/\r/g, '').trimEnd(), art = logo().join('\n').replaceAll('\x1b', '~');
  const made = '# Written by web-app/scripts/build_install.mjs. Change web-app/web/installer.';
  return system === 'windows' ? `${made}ps1 instead.\n& {\n$UL_ART = @'\n${art}\n'@\n${text}\n}\n`
    : `${made}sh instead.\nUL_SELF= UL_ART='${art}'\n${text}\n`;
}

/** The file for this system: {name, blob}. `script` is the text of `installer.ps1` or `installer.sh`. */
export async function installer(system, files, script) {
  const data = await payload(files);
  const lines = script.replace(/\r/g, '').trimEnd().split('\n');
  if (system === 'windows') {
    // The batch part starts PowerShell on the rest of its own file, and ends before Windows would read that as commands.
    const start = `powershell -NoProfile -ExecutionPolicy Bypass -Command "& ([scriptblock]::Create((([IO.File]::ReadAllText($env:UL_SELF) -split '(?m)^#SCRIPT\\r?$')[1] -split '(?m)^#ART ')[0]))"`;
    const text = ['@echo off', 'title Universal Layout', 'set "UL_SELF=%~f0"', start, 'exit /b %errorlevel%', '#SCRIPT', ...lines, ...data, ''].join('\r\n');
    return {name: `${NAME}.bat`, blob: new Blob([text], {type: 'application/octet-stream'})};
  }
  if (system === 'macos') {
    const text = ['#!/bin/bash', 'UL_SELF=$0', ...lines, 'exit', ...data, ''].join('\n');
    return {name: `${NAME}.zip`, blob: program(`${NAME}.command`, text)};
  }
  // A desktop entry can't hold a program, so its command takes the lines marked as one out of its own file.
  const run = `UL_SELF=$0 exec bash <(sed -n 's/^#|//p' "$0")`;
  const command = run.replace(/["`$\\]/g, '\\$&').replace(/\\/g, '\\\\');
  const text = ['[Desktop Entry]', 'Type=Application', `Name=${NAME}`, 'Comment=Puts the Universal Layout in Steam’s templates', 'Icon=input-gaming',
    'Terminal=true', `Exec=bash -c "${command}" %k`, ...lines.map(line => `#|${line}`), ...data, ''].join('\n');
  return {name: `${NAME.replaceAll(' ', '-')}.desktop`, blob: new Blob([text], {type: 'application/octet-stream'})};
}
