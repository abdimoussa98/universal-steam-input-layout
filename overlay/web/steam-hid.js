// Browser permissions and raw HID transport only. Rust decodes reports and owns
// controller state, bindings and gesture timing. No input is sent to a server.
// SDL 3.4.18 controller_list.h / usb_ids.h: Deck, Triton USB, Proteus, Nereid.
const PRODUCTS = [0x1205, 0x1302, 0x1304, 0x1305];
const INPUT_REPORTS = new Set([0x42, 0x45, 0x47]);
const WIRELESS_STATUS = new Set([0x46, 0x79]);
const isDeck = device => device.productId === 0x1205;
const isReceiver = device => [0x1304, 0x1305].includes(device.productId);
function hasInput(collections, deck) {
  return collections.some(c => (c.inputReports || []).some(r => deck
    ? c.usagePage >= 0xff00 && r.reportId === 0
    : INPUT_REPORTS.has(r.reportId)) || hasInput(c.children || [], deck));
}
function supported(device) {
  return device.vendorId === 0x28de && PRODUCTS.includes(device.productId)
    && hasInput(device.collections || [], isDeck(device));
}

export class SteamHid {
  constructor(onInput, onState, {hid = globalThis.navigator?.hid, secure = globalThis.isSecureContext} = {}) {
    this.hid = hid;
    this.available = !!secure && !!hid;
    this.supportMessage = !secure ? 'Open this viewer over HTTPS to connect a controller.'
      : !hid ? 'Direct USB connection needs WebHID. Use a desktop browser with WebHID enabled, such as Chrome or Edge.'
      : 'Connect your Steam Controller 2 by USB cable or wireless receiver, or use the Steam Deck’s built-in controller in Desktop Mode. Choose it in the browser picker.';
    this.onInput = onInput;
    this.onState = onState;
    this.generation = 0;
    this.epoch = 0;
    this.device = null;
    this.wantedDevices = new Set();
    this.devices = new Set();
    this.opening = new Map();
    this.initialized = false;
    this.activation = null;
    this.pendingReport = null;
    this.busy = false;
    this.stopped = false;
    this.timer = null;
    this.quiet = false; // whether nobody asked for this connection, and so nobody is told that it failed
    this.soon = 0;
    this.read = event => this.report(event);
    this.removed = event => {
      if (this.wantedDevices.has(event.device)) {
        ++this.generation;
        this.busy = false;
        // Preserve the selected receiver slot across USB reconnects.
        this.release(true);
        this.emit('disconnected', 'Controller or receiver unplugged. Reconnect it to resume.');
      }
    };
    this.added = event => {
      if (!this.stopped && !this.busy && this.wantedDevices.has(event.device)) {
        const generation = this.generation;
        this.open(event.device, generation).catch(error => this.failed(error, generation));
      } else if (!this.stopped && !this.wantedDevices.size && supported(event.device)) {
        // A receiver comes as several devices, one after the other.
        clearTimeout(this.soon);
        this.soon = setTimeout(() => this.resume(), 200);
      }
    };
    hid?.addEventListener('disconnect', this.removed);
    hid?.addEventListener('connect', this.added);
  }
  emit(state, message) {
    if (this.stopped) return;
    const {vendorId, productId} = this.device ?? [...this.wantedDevices][0] ?? {}, hex = value => value.toString(16).padStart(4, '0');
    this.onState?.(state, message, vendorId ? `${hex(vendorId)}-${hex(productId)}-` : '');
  }
  async connect() {
    if (this.stopped || this.busy) return;
    if (!this.available) { this.emit('error', this.supportMessage); return; }
    this.busy = true;
    this.quiet = false;
    const generation = ++this.generation;
    this.emit('requesting', 'Choose your Steam Controller or Steam Deck in the browser picker.');
    try {
      // Invoke directly from the button action, before awaiting any other work.
      // Leave discovery unrestricted. Compatibility is checked only after the
      // user selects a device, so unknown controller/receiver IDs stay visible.
      const devices = await this.hid.requestDevice({filters: []});
      if (this.stopped || generation !== this.generation) return;
      if (!devices.length) {
        this.busy = false;
        this.emit('idle', 'No controller selected. If no picker appeared, allow HID device requests in your browser’s site settings, then try again.');
        return;
      }
      // A receiver has up to four controller interfaces. Listen to them all,
      // excluding keyboard/mouse/management interfaces, and follow the first
      // active controller. Do not assume the first returned slot is occupied.
      const inputs = devices.filter(supported);
      if (!inputs.length) {
        const hex = value => value.toString(16).padStart(4, '0');
        const names = [...new Set(devices.map(device =>
          `${device.productName || 'HID device'} (${hex(device.vendorId)}:${hex(device.productId)})`))];
        const error = new Error(`No compatible controller input found for ${names.join(', ')}. Other gamepads may be available under Settings → Controller.`);
        error.name = 'UnsupportedDeviceError';
        throw error;
      }
      await this.take(inputs, generation);
    } catch (error) { await this.failed(error, generation); }
  }
  /** Read one that this page was allowed to read before. The browser asks for that only once. */
  async resume() {
    if (this.stopped || this.busy || !this.available || this.wantedDevices.size) return;
    this.busy = this.quiet = true;
    const generation = ++this.generation;
    try {
      const inputs = (await this.hid.getDevices()).filter(supported);
      if (this.stopped || generation !== this.generation) return;
      // One on a cable is there. Behind a receiver may be none.
      if (inputs.length) await this.take(inputs.sort((a, b) => isReceiver(a) - isReceiver(b)), generation);
      else this.busy = false;
    } catch (error) { await this.failed(error, generation); }
  }
  async take(inputs, generation) {
    this.device = null;
    this.wantedDevices = new Set(isReceiver(inputs[0]) ? inputs : inputs.slice(0, 1));
    await Promise.all([...this.wantedDevices].map(device => this.open(device, generation)));
    if (generation === this.generation) this.busy = false;
  }
  async open(device, generation) {
    if (this.devices.has(device) || this.opening.get(device) === generation) return;
    this.opening.set(device, generation);
    try {
      await device.open();
      if (this.stopped || generation !== this.generation) { await device.close(); return; }
      this.devices.add(device);
      device.addEventListener('inputreport', this.read);
      if (isReceiver(device)) {
        if (!this.initialized && !this.activation) this.waiting();
      } else {
        await this.activate(device);
      }
    } finally {
      if (this.opening.get(device) === generation) this.opening.delete(device);
    }
  }
  waiting() {
    this.emit('waiting', this.device
      ? 'Receiver connected. Turn on the selected controller to resume. To choose another, disconnect and connect again.'
      : 'Receiver connected. Turn on your paired controller. The first active controller will be shown.');
  }
  report(event) {
    const device = event.target;
    if (this.stopped || !this.devices.has(device) || (this.device && device !== this.device)) return;
    const bytes = new Uint8Array(event.data.buffer, event.data.byteOffset, event.data.byteLength);
    if (isDeck(device) && event.reportId !== 0) return;
    if (isReceiver(device)) {
      // SDL's TritonWirelessStatus_t: one byte, 1 = off, 2 = connected.
      if (WIRELESS_STATUS.has(event.reportId)) {
        if (bytes[0] === 1 && device === this.device) {
          this.suspend();
          this.waiting();
        } else if (bytes[0] === 2) {
          this.activate(device);
        }
        return;
      }
      if (!INPUT_REPORTS.has(event.reportId)) return;
      // Unrelated/truncated data must not claim an empty receiver slot.
      if (!this.device && bytes.length < 45) return;
    }
    if (!this.initialized) {
      this.pendingReport = [event.reportId, bytes.slice()];
      this.activate(device);
    } else {
      this.onInput?.(event.reportId, bytes);
    }
  }
  activate(device) {
    if (this.initialized || this.activation || (this.device && device !== this.device)) return this.activation;
    this.device = device;
    // Deck streams native reports without initialization. Read only: Triton's
    // lizard-mode command is not Deck's protocol, and changing Deck mappings or
    // pressure thresholds would interfere with the Steam Input being viewed.
    if (isDeck(device)) {
      this.initialized = true;
      this.emit('connected', 'Steam Deck connected directly to this browser.');
      const pending = this.pendingReport;
      this.pendingReport = null;
      if (pending) this.onInput?.(...pending);
      return;
    }
    const generation = this.generation;
    const epoch = ++this.epoch;
    const current = () => !this.stopped && generation === this.generation && epoch === this.epoch;
    // Match SDL's transient Triton setting: stop desktop mouse emulation while
    // connected. The controller's watchdog restores it when these writes stop.
    const data = new Uint8Array(63);
    data.set([0x87, 3, 9, 0, 0]); // SET_SETTINGS_VALUES, LIZARD_MODE = OFF.
    const activation = (async () => {
      try {
        await device.sendFeatureReport(1, data);
        if (!current()) return;
        this.initialized = true;
        let writing = false;
        this.timer = setInterval(() => {
          // Behind another page it is a mouse again, as it is without this page.
          if (writing || globalThis.document?.hidden || !current()) return;
          writing = true;
          device.sendFeatureReport(1, data)
            .catch(error => { if (current()) return this.failed(error, generation); })
            .finally(() => { writing = false; });
        }, 3000);
        this.emit('connected', isReceiver(device)
          ? 'Steam Controller connected through its wireless receiver.'
          : 'Steam Controller connected directly to this browser.');
        const pending = this.pendingReport;
        this.pendingReport = null;
        if (pending) this.onInput?.(...pending);
      } catch (error) {
        if (current()) await this.failed(error, generation);
      }
    })();
    this.activation = activation;
    activation.finally(() => { if (this.activation === activation) this.activation = null; });
    return activation;
  }
  async failed(error, generation) {
    if (this.stopped || generation !== this.generation) return;
    const failedGeneration = ++this.generation;
    this.busy = false;
    this.wantedDevices.clear();
    await this.release();
    if (this.stopped || failedGeneration !== this.generation) return;
    const message = error?.name === 'UnsupportedDeviceError' ? error.message
      : error?.name === 'NotAllowedError' || error?.name === 'SecurityError'
      ? 'Controller access was blocked. Allow HID device requests in this site’s browser settings and try again.'
      : `Could not connect to the controller: ${error?.message || error}. Reconnect the controller or receiver and try Connect controller again.`;
    this.emit(this.quiet ? 'idle' : 'error', message);
  }
  suspend() {
    ++this.epoch;
    clearInterval(this.timer);
    this.timer = null;
    this.initialized = false;
    this.activation = null;
    this.pendingReport = null;
  }
  release(keepSelection = false) {
    this.suspend();
    if (!keepSelection) this.device = null;
    const devices = [...this.devices];
    this.devices.clear();
    return Promise.all(devices.map(device => {
      device.removeEventListener('inputreport', this.read);
      return device.close().catch(() => {});
    }));
  }
  async disconnect() {
    const generation = ++this.generation;
    this.busy = true;
    this.wantedDevices.clear();
    this.emit('disconnecting', 'Closing the controller connection…');
    await this.release();
    if (generation !== this.generation) return;
    this.busy = false;
    this.emit('disconnected', 'Controller disconnected. Click Connect controller to choose it again.');
  }
  destroy() {
    this.stopped = true;
    clearTimeout(this.soon);
    this.onInput = null;
    this.onState = null;
    this.hid?.removeEventListener('disconnect', this.removed);
    this.hid?.removeEventListener('connect', this.added);
    return this.disconnect();
  }
}
