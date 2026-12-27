// Synthetic USB boundary for the real browser/WASM test. Production decoding
// and gesture processing are not replaced.
(() => {
  class Device extends EventTarget {
    vendorId = 0x28de;
    productId = 0x1302;
    productName = 'Steam Controller';
    collections = [{usagePage: 0xff00, inputReports: [{reportId: 0x47}]}];
    opened = false;
    report = new Uint8Array(45);
    constructor(productId = 0x1302) {
      super();
      this.productId = productId;
      this.powered = [0x1302, 0x1205].includes(productId);
      if (productId === 0x1205) {
        this.collections = [{usagePage: 0xffff, inputReports: [{reportId: 0}]}];
        this.frame();
      }
    }
    async open() { this.opened = true; this.timer = setInterval(() => this.emit(), 8); }
    async close() { this.opened = false; clearInterval(this.timer); }
    /** A Steam Controller says nothing of how it moves until it is asked to: setting 48, with the bit for the raw gyro. */
    async sendFeatureReport(id, bytes) {
      if (bytes[0] !== 0x87) return;
      for (let at = 2; at < 2 + bytes[1]; at += 3) if (bytes[at] === 48) this.moves = Boolean(bytes[at + 1] & 0x10);
    }
    async receiveFeatureReport(id) {
      this.asked = id;
      throw new DOMException('This one says nothing of it', 'NotAllowedError');
    }
    emit() {
      if (!this.opened || !this.powered) return;
      const event = new Event('inputreport');
      event.reportId = this.vendorId === 0x054c ? 1 : this.productId === 0x1205 ? 0 : 0x47;
      const report = this.report.slice();
      if (event.reportId === 0x47 && !this.moves) report.fill(0, 33, 45);
      event.data = new DataView(report.buffer);
      this.dispatchEvent(event);
    }
    frame(buttons = 0, values = {}, touches = 0) {
      const deck = this.productId === 0x1205;
      this.report = new Uint8Array(deck ? 64 : 45);
      const view = new DataView(this.report.buffer);
      if (deck) {
        this.report.set([1, 0, 9, 64]);
        view.setUint32(12, touches, true);
      }
      view.setUint32(deck ? 8 : 1, buttons, true);
      for (const [offset, value] of Object.entries(values)) view.setInt16(Number(offset), value, true);
      this.emit();
    }
    /** A DualSense by cable, with these bytes in its report. At rest its sticks are in the middle and nothing touches it. */
    sony(bytes = {}) {
      this.report = new Uint8Array(63);
      const rest = {0: 128, 1: 128, 2: 128, 3: 128, 7: 8, 32: 0x80, 36: 0x80};
      for (const [at, value] of Object.entries({...rest, ...bytes})) this.report[at] = value;
      this.emit();
    }
    radio(on) {
      this.powered = on;
      const event = new Event('inputreport');
      event.reportId = 0x79;
      event.data = new DataView(Uint8Array.of(on ? 2 : 1).buffer);
      if (this.opened) this.dispatchEvent(event);
      this.emit();
    }
  }
  class Hid extends EventTarget {
    cancel = false;
    deny = false;
    granted = false;
    requests = [];
    device = new Device();
    get devices() { return this.slots || [this.device]; }
    receiver(productId = 0x1304) {
      this.slots = Array.from({length: 4}, () => new Device(productId));
      this.device = this.slots[2];
    }
    deck() {
      this.slots = null;
      this.device = new Device(0x1205);
    }
    edge(productId = 0x0df2) {
      this.slots = null;
      this.device = Object.assign(new Device(productId), {vendorId: 0x054c, powered: true, productName: 'DualSense Edge Wireless Controller',
        collections: [{usagePage: 1, usage: 5, inputReports: [{reportId: 1}]}]});
      this.device.sony();
    }
    async requestDevice(options) {
      this.requests.push({options, activated: navigator.userActivation.isActive});
      if (this.deny) throw new DOMException('Permission denied', 'NotAllowedError');
      this.granted = !this.cancel;
      return this.cancel ? [] : this.devices.filter(d => !options.filters.length || options.filters.some(f => f.vendorId === d.vendorId && f.productId === d.productId));
    }
    async getDevices() { return this.granted ? this.devices : []; }
    remove() {
      for (const device of this.devices) {
        device.close();
        const event = new Event('disconnect'); event.device = device;
        this.dispatchEvent(event);
      }
    }
    reconnect() {
      for (const device of this.devices) {
        const event = new Event('connect'); event.device = device;
        this.dispatchEvent(event);
      }
    }
  }
  window.fakeHid = new Hid();
  Object.defineProperty(navigator, 'hid', {value: window.fakeHid, configurable: true});
})();
