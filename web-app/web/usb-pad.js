// A controller by cable that speaks as an Xbox 360 one does, such as an 8BitDo Ultimate 2C. macOS has no driver for it, so
// there a browser lists no gamepad. Here it is read over WebUSB, and looks like the HID devices that `steam-hid.js` reads.
// It is only read from: nothing is sent to it.
// Linux drives this kind of interface with `xpad.c`: 0xff, 0x5d, and 1 for a pad on a cable or 0x81 for a receiver.
const [VENDOR, XBOX_360, BY_CABLE] = [0xff, 0x5d, 0x01];
const EIGHTBITDO = 0x2dc8;
/** The number these reports go by, which no HID report here has. Rust's `xbox_usb` knows it. */
export const USB_REPORT = 0xff;
/** Nothing is pressed: what such a pad would say if it said anything before its first press. */
const REST = Uint8Array.of(0, 20, ...Array(18).fill(0));
const AGAIN = 400; // It says only what changes. In between its last word is repeated this often, so that it counts as there.
const GONE = 300; // How long after a failed read a pad may still turn out to be unplugged, in milliseconds.

/** Where a pad says what is pressed. */
function reads({configuration, configurations = []}) {
  for (const {interfaces} of [configuration, ...configurations].filter(Boolean)) for (const {interfaceNumber, alternates} of interfaces) {
    const part = alternates.find(a => a.interfaceClass === VENDOR && a.interfaceSubclass === XBOX_360 && a.interfaceProtocol === BY_CABLE);
    const from = part?.endpoints.find(e => e.direction === 'in' && e.type === 'interrupt');
    if (from) return {interfaceNumber, endpoint: from.endpointNumber, size: from.packetSize};
  }
  return null;
}

class UsbPad extends EventTarget {
  opened = false;
  constructor(device) {
    super();
    this.device = device;
  }
  /** Whether it is one that this file can read. */
  get reads() { return Boolean(reads(this.device)); }
  get vendorId() { return this.device.vendorId; }
  get productId() { return this.device.productId; }
  get productName() { return this.device.productName; }
  get first() { return [USB_REPORT, REST]; }
  async open() {
    const {device} = this, {interfaceNumber, ...from} = reads(device);
    await device.open();
    try {
      if (!device.configuration) await device.selectConfiguration(device.configurations[0].configurationValue);
      await device.claimInterface(interfaceNumber);
    } catch (error) {
      await device.close().catch(() => {});
      throw error;
    }
    this.opened = true;
    this.last = REST;
    this.timer = setInterval(() => this.say(this.last), AGAIN);
    this.listen(device, from);
  }
  async close() {
    this.opened = false;
    clearInterval(this.timer);
    await this.device.close();
  }
  async listen(device, {endpoint, size}) {
    const on = () => this.opened && this.device === device;
    try {
      while (on()) {
        const {status, data} = await device.transferIn(endpoint, size);
        if (status === 'stall') await device.clearHalt('in', endpoint);
        else if (on() && data?.byteLength) this.say(new Uint8Array(data.buffer, data.byteOffset, data.byteLength));
      }
    } catch (error) {
      // The browser says by itself that one was unplugged.
      setTimeout(() => { if (on()) this.dispatchEvent(Object.assign(new Event('lost'), {error})); }, GONE);
    }
  }
  say(bytes) {
    if (bytes[0] === 0) this.last = bytes;
    this.dispatchEvent(Object.assign(new Event('inputreport'), {reportId: USB_REPORT, data: new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength)}));
  }
}
/** What `navigator.usb` has, in the words of `navigator.hid`. */
export class UsbPads extends EventTarget {
  constructor(usb) {
    super();
    Object.assign(this, {usb, pads: []});
    this.pass = ({type, device}) => {
      const pad = this.pad(device);
      if (pad.reads) this.dispatchEvent(Object.assign(new Event(type), {device: pad}));
      if (type === 'disconnect') pad.gone = true;
    };
    for (const type of ['connect', 'disconnect']) usb.addEventListener(type, this.pass);
  }
  /** One that was unplugged comes back as another device. Here it is the same one. */
  pad(device) {
    const same = one => one.gone && one.vendorId === device.vendorId && one.productId === device.productId && one.device.serialNumber === device.serialNumber;
    let pad = this.pads.find(one => one.device === device) ?? this.pads.find(same);
    if (!pad) this.pads.push(pad = new UsbPad(device));
    Object.assign(pad, {device, gone: false});
    return pad;
  }
  async requestDevice() {
    try {
      return [this.pad(await this.usb.requestDevice({filters: [{classCode: VENDOR, subclassCode: XBOX_360, protocolCode: BY_CABLE}, {vendorId: EIGHTBITDO}]}))];
    } catch (error) {
      if (error?.name === 'NotFoundError') return []; // Nothing was chosen.
      throw error;
    }
  }
  async getDevices() { return (await this.usb.getDevices()).map(device => this.pad(device)); }
  destroy() { for (const type of ['connect', 'disconnect']) this.usb.removeEventListener(type, this.pass); }
}
