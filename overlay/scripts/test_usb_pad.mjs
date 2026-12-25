import test from 'node:test';
import assert from 'node:assert/strict';
import {SteamHid} from '../web/steam-hid.js';
import {USB_REPORT} from '../web/usb-pad.js';
import '../tests/fixtures/usb.js';

const soon = (ms = 0) => new Promise(done => setTimeout(done, ms));
/** A page on a computer that has WebUSB, and has WebHID only if it is asked for. */
function setup({hid, granted = []} = {}) {
  const usb = new FakeUsb(), pad = new FakePad(), states = [], reports = [];
  usb.chosen = pad;
  usb.granted = granted;
  const client = new SteamHid((id, bytes) => reports.push([id, Array.from(bytes)]), (...state) => states.push(state), {usb, hid, secure: true});
  return {usb, pad, states, reports, client, last: () => states.at(-1)};
}
const pressed = reports => reports.map(([, bytes]) => bytes[3]);

test('one that is asked for over USB is opened, read and let go, and nothing is sent to it', async () => {
  const {usb, pad, reports, client, last} = setup();
  await client.connect(true);
  assert.deepEqual(usb.asked[0].filters, [{classCode: 0xff, subclassCode: 0x5d, protocolCode: 1}, {vendorId: 0x2dc8}]);
  assert.deepEqual([pad.opened, pad.claimed, pad.asked], [true, 1, [1, 32]], 'only the part that says what is pressed');
  assert.deepEqual([last()[0], last()[2]], ['connected', '2dc8-310a-8BitDo Ultimate 2C Wireless Controller']);
  assert.deepEqual(reports[0], [USB_REPORT, [0, 20, ...Array(18).fill(0)]], 'at rest before it says anything');
  pad.does(0x1000);
  pad.does(0);
  await soon(5);
  assert.deepEqual(pressed(reports), [0, 0x10, 0]);
  await client.disconnect();
  assert.deepEqual([pad.opened, last()[0]], [false, 'disconnected']);
  pad.does(0x1000);
  await soon(5);
  assert.equal(reports.length, 3, 'nothing is heard of it afterwards');
  await client.destroy();
});

test('it says only what changes, so what it said last counts until it says something else', async () => {
  const {pad, reports, client} = setup();
  await client.connect(true);
  pad.does(0x1000);
  pad.answer({status: 'ok', data: new DataView(Uint8Array.of(1, 3, 6).buffer)});
  await soon(450);
  assert.deepEqual(reports.at(-1)[1].slice(0, 4), [0, 20, 0, 0x10], 'its press, and not what it said of its lights');
  assert.ok(reports.length >= 4);
  await client.destroy();
  const heard = reports.length;
  await soon(450);
  assert.equal(reports.length, heard);
});

test('a read that stalls is taken up again, and one that fails ends the connection and says why', async () => {
  const {pad, reports, client, last} = setup();
  await client.connect(true);
  pad.answer({status: 'stall'});
  await soon(5);
  assert.deepEqual(pad.cleared, ['in', 1]);
  pad.does(0x2000);
  await soon(5);
  assert.equal(pressed(reports).at(-1), 0x20);
  pad.fails(new Error('A cable that wobbles'));
  await soon(350);
  assert.equal(last()[0], 'error');
  assert.match(last()[1], /A cable that wobbles/);
  assert.equal(pad.opened, false);
  await client.destroy();
});

test('one that is unplugged comes back by itself, though the browser takes it for another', async () => {
  const {usb, pad, reports, client, last} = setup();
  await client.connect(true);
  usb.pull(pad);
  await soon(5);
  assert.equal(last()[0], 'disconnected');
  usb.plug(Object.assign(new FakePad('Another make', 0x81), {serialNumber: 'A receiver'}));
  await soon(5);
  assert.equal(last()[0], 'disconnected', 'not for one that this page can’t read');
  const again = new FakePad();
  usb.plug(again);
  await soon(5);
  assert.equal(last()[0], 'connected');
  again.does(0x4000);
  await soon(350);
  assert.equal(pressed(reports).at(-1), 0x40);
  assert.equal(last()[0], 'connected', 'the failed read of the old one is no fault');
  await client.destroy();
});

test('one that was allowed before is read without asking, beside HID or without it', async () => {
  const pad = new FakePad();
  const hid = Object.assign(new EventTarget(), {getDevices: async () => []});
  for (const also of [undefined, hid]) {
    const {client, usb, last} = setup({hid: also, granted: [pad]});
    await client.resume();
    assert.deepEqual([last()[0], pad.opened, usb.asked.length], ['connected', true, 0]);
    await client.destroy();
    assert.equal(pad.opened, false);
  }
  const {client, usb, states} = setup();
  await client.resume();
  assert.deepEqual(states, [], 'none is there');
  usb.plug(pad);
  await soon(250);
  assert.equal(states.at(-1)[0], 'connected', 'one that is plugged in later is taken up as well');
  await client.destroy();
});

test('nothing chosen, one that can’t be read, one that is refused and a browser without USB each say so', async () => {
  const {usb, pad, client, last} = setup();
  usb.chosen = null;
  await client.connect(true);
  assert.equal(last()[0], 'idle');
  usb.chosen = new FakePad('8BitDo Dongle', 0x81);
  await client.connect(true);
  assert.match(last()[1], /No compatible controller input found for 8BitDo Dongle \(2dc8:310a\)/);
  usb.chosen = pad;
  pad.refuses = true;
  await client.connect(true);
  assert.match(last()[1], /Allow HID and USB device requests/);
  pad.refuses = false;
  pad.claimInterface = async () => { throw new Error('Another program has it'); };
  await client.connect(true);
  assert.match(last()[1], /Another program has it/);
  assert.equal(pad.opened, false, 'and it is let go');
  await client.destroy();
  const states = [], none = new SteamHid(null, (...state) => states.push(state), {usb: null, hid: undefined, secure: true});
  await none.connect(true);
  assert.match(states.at(-1)[1], /can’t read a controller over USB/);
  await none.connect();
  assert.match(states.at(-1)[1], /WebHID/);
  await none.destroy();
});
