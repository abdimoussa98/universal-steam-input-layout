// A made-up controller on a USB cable, as an 8BitDo Ultimate 2C is in its Xbox mode. It is made at the edge of the browser:
// how it is read, and what becomes of it, is the page's own.
(() => {
  class Pad {
    vendorId = 0x2dc8;
    productId = 0x310a;
    serialNumber = 'E4';
    configuration = null;
    claimed = null;
    said = [];
    waiting = [];
    constructor(productName = '8BitDo Ultimate 2C Wireless Controller', protocol = 1) {
      this.productName = productName;
      const endpoints = [{direction: 'out', type: 'interrupt', endpointNumber: 2, packetSize: 32}, {direction: 'in', type: 'interrupt', endpointNumber: 1, packetSize: 32}];
      const part = (interfaceNumber, interfaceClass, interfaceSubclass, interfaceProtocol) => ({interfaceNumber, alternates: [{interfaceClass, interfaceSubclass, interfaceProtocol, endpoints}]});
      this.configurations = [{configurationValue: 1, interfaces: [part(0, 3, 0, 0), part(1, 0xff, 0x5d, protocol)]}];
    }
    async open() { if (this.refuses) throw new DOMException('Access denied.', 'SecurityError'); this.opened = true; }
    async close() { this.opened = false; this.claimed = null; this.waiting.splice(0).forEach(one => one.reject(new DOMException('The transfer was cancelled.', 'AbortError'))); }
    async selectConfiguration(value) { this.configuration = this.configurations.find(one => one.configurationValue === value); }
    async claimInterface(number) { this.claimed = number; }
    async clearHalt(...what) { this.cleared = what; }
    transferIn(endpoint, size) {
      this.asked = [endpoint, size];
      if (this.said.length) return Promise.resolve(this.said.shift());
      return new Promise((resolve, reject) => this.waiting.push({resolve, reject}));
    }
    answer(result) { this.waiting.length ? this.waiting.shift().resolve(result) : this.said.push(result); }
    /** What its hand does: two bytes of buttons, two triggers and four axes, as the cable carries them. */
    does(buttons = 0, pulls = [0, 0], axes = [0, 0, 0, 0]) {
      const data = new DataView(new ArrayBuffer(20));
      data.setUint8(1, 20);
      data.setUint16(2, buttons, true);
      pulls.forEach((pull, i) => data.setUint8(4 + i, pull));
      axes.forEach((axis, i) => data.setInt16(6 + 2 * i, axis, true));
      this.answer({status: 'ok', data});
    }
    fails(error) { this.waiting.splice(0).forEach(one => one.reject(error)); }
  }
  class Usb extends EventTarget {
    granted = [];
    asked = [];
    chosen = null;
    async getDevices() { return this.granted; }
    async requestDevice(options) {
      this.asked.push(options);
      if (!this.chosen) throw new DOMException('No device selected.', 'NotFoundError');
      if (!this.granted.includes(this.chosen)) this.granted.push(this.chosen);
      return this.chosen;
    }
    tell(type, device) { this.dispatchEvent(Object.assign(new Event(type), {device})); }
    pull(device) {
      this.granted = this.granted.filter(one => one !== device);
      device.fails(new DOMException('The device was disconnected.', 'NetworkError'));
      this.tell('disconnect', device);
    }
    plug(device) { this.granted.push(device); this.tell('connect', device); }
  }
  globalThis.FakePad = Pad;
  globalThis.FakeUsb = Usb;
  if (globalThis.document) {
    globalThis.fakeUsb = new Usb();
    Object.defineProperty(navigator, 'usb', {configurable: true, value: globalThis.fakeUsb});
  }
})();
