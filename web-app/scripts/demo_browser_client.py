"""Small real-Chrome test driver shared by browser demo scenarios."""
import base64
import json
from pathlib import Path
import socket
import subprocess
import threading
import time
import urllib.request
import urllib.error

from page_coverage import Coverage
import serve_web


# A machine without a screen has no mouse either, and a page there shows nothing for one: this gives it one, as people have.
MOUSE = '--blink-settings=primaryHoverType=2,availableHoverTypes=2,primaryPointerType=4,availablePointerTypes=4'


class Browser:
    def __init__(self, args):
        self.args = args
        # The suite runs under the container's own headers, so a policy that breaks the page fails here.
        self.server = serve_web.server(args.bundle.resolve())
        threading.Thread(target=self.server.serve_forever, daemon=True).start()
        with socket.socket() as sock:
            sock.bind(('127.0.0.1', 0))
            port = sock.getsockname()[1]
        self.driver = subprocess.Popen([args.driver, f'--port={port}'], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        self.endpoint = f'http://127.0.0.1:{port}'
        self.session = None
        self.touch = False
        self.coverage = Coverage() if args.coverage else None
        self.url = f'http://127.0.0.1:{self.server.server_port}/'

    def request(self, method, path, data=None):
        body = json.dumps(data).encode() if data is not None else None
        request = urllib.request.Request(self.endpoint + path, data=body, method=method, headers={'Content-Type': 'application/json'})
        try:
            with urllib.request.urlopen(request, timeout=250) as response:
                value = json.load(response).get('value')
        except urllib.error.HTTPError as error:
            raise RuntimeError(error.read().decode()) from error
        if self.args.webdriver_delay_ms:
            time.sleep(self.args.webdriver_delay_ms / 1000)
        return value

    def start(self):
        self.wait(lambda: self.request('GET', '/status'), 'driver startup')
        options = {'args': ['--headless=new', '--no-sandbox', '--window-size=1440,900', MOUSE]}
        if self.args.browser_binary:
            options['binary'] = self.args.browser_binary
        result = self.request('POST', '/session', {'capabilities': {'alwaysMatch': {'browserName': 'chrome', 'goog:chromeOptions': options}}})
        self.session = result['sessionId']
        self.request('POST', f'/session/{self.session}/timeouts', {'script': 240000})
        print('Browser:', result['capabilities']['browserVersion'], result['capabilities']['platformName'], flush=True)
        fixtures = Path(__file__).resolve().parents[1] / 'tests/fixtures'
        for name in ('demo-audio.js', 'demo-clock.js', 'demo-page.js', 'gamepads.js', 'usb.js'):
            self.cdp('Page.addScriptToEvaluateOnNewDocument', {'source': (fixtures / name).read_text()})
        self.cdp('Page.addScriptToEvaluateOnNewDocument', {'source': '''
          window.demoViolations = [];
          document.addEventListener('securitypolicyviolation',
            e => demoViolations.push([e.violatedDirective, e.blockedURI, e.sourceFile, e.lineNumber]));'''})
        if self.args.webhid:
            self.cdp('Page.addScriptToEvaluateOnNewDocument', {'source': (fixtures / 'webhid.js').read_text()})
        if self.coverage:
            self.cdp('Profiler.enable', {})
            self.cdp('Profiler.startPreciseCoverage', {'callCount': True, 'detailed': True})
        self.request('POST', f'/session/{self.session}/url', {'url': self.url})
        self.wait(lambda: self.js('return document.body.classList.contains("ready")'), 'WASM startup')
        self.hovers(True)

    def js(self, script, *args):
        return self.request('POST', f'/session/{self.session}/execute/sync', {'script': script, 'args': list(args)})

    def cdp(self, command, params):
        return self.request('POST', f'/session/{self.session}/goog/cdp/execute', {'cmd': command, 'params': params})

    def snapshot(self):
        return self.js('return window.keybindApp ? JSON.parse(keybindApp.diagnostic_snapshot()) : {}') or {}

    def wait(self, predicate, message, timeout=20):
        deadline = time.monotonic() + timeout
        last = None
        while time.monotonic() < deadline:
            try:
                value = predicate()
                if value:
                    return value
            except Exception as error:
                last = error
            time.sleep(0.04)
        raise AssertionError(f'{message}: {last}')

    def run(self, script, *args):
        """Run a script that waits for the page: its frames, its clock."""
        body = """const done = arguments[arguments.length - 1], given = [...arguments].slice(0, -1);
          (async (...args) => { %s })(...given).then(value => done({value}), error => done({error: `${error.stack}`}));""" % script
        result = self.request('POST', f'/session/{self.session}/execute/async', {'script': body, 'args': list(args)})
        assert 'error' not in result, result.get('error')
        return result.get('value')

    def size(self, width, height, touch=False):
        """A window of this size, or with `touch` a phone or tablet of it: fingers, no mouse, and a phone's own way with pages."""
        self.cdp('Emulation.setDeviceMetricsOverride', {'width': width, 'height': height, 'deviceScaleFactor': 2 if touch else 1, 'mobile': touch})
        if touch != self.touch:
            self.touch = touch
            self.cdp('Emulation.setTouchEmulationEnabled', {'enabled': touch, 'maxTouchPoints': 5})
            self.reload()
            self.hovers(not touch)
        self.run('await demoPage.frames(3)')

    def hovers(self, mouse):
        assert self.js('return matchMedia("(hover:hover) and (pointer:fine)").matches') == mouse, 'the page is told whether there is a mouse'

    def covered(self):
        """Note what ran of the page's scripts since the last time. A page that is left takes that with it."""
        if self.coverage:
            self.coverage.report(self.cdp('Profiler.takePreciseCoverage', {})['result'], self.args.bundle)

    def reload(self):
        self.covered()
        self.request('POST', f'/session/{self.session}/refresh', {})
        self.wait(lambda: self.js('return document.body.classList.contains("ready")'), 'the page is back')
        self.run('await demoPage.frames(2)')

    def fingers(self, kind, *points):
        """Real touches, through the browser's own scrolling and hit testing. A finger's number is its place in the
        list, and None leaves it as it is. `touchEnd` lifts the fingers it names, or all of them."""
        self.cdp('Input.dispatchTouchEvent', {'type': kind, 'touchPoints': [
            {'x': point[0], 'y': point[1], 'id': i} for i, point in enumerate(points) if point]})

    def tap(self, target, x=0, y=0, hold=0.04):
        place = self.at(target, x, y)
        self.fingers('touchStart', place)
        time.sleep(hold)
        self.fingers('touchEnd')

    def drag(self, start, end, steps=8):
        """One finger from a place on the screen to another. It stays down: lift it with `fingers('touchEnd')`."""
        self.fingers('touchStart', start)
        for i in range(1, steps + 1):
            self.fingers('touchMove', [a + (b - a) * i / steps for a, b in zip(start, end)])
            time.sleep(0.016)

    def at(self, target, x=0, y=0):
        """Where a target is on the screen, brought into view first."""
        return self.js("""const [target, x, y] = arguments, node = demoPage.find(target);
          node.scrollIntoView({block: 'nearest', inline: 'center'}); return demoPage.at(target, x, y);""", target, x, y)

    def actions(self, actions):
        self.request('POST', f'/session/{self.session}/actions', {'actions': [{'type': 'pointer', 'id': 'mouse', 'parameters': {'pointerType': 'mouse'}, 'actions': actions}]})

    def mouse(self, kind, x, y):
        """The left button `Pressed`, `Moved` or `Released` at a place. ChromeDriver's own actions leave the button out of a
        move, and Chrome then ends a drag that a hand would go on with."""
        self.cdp('Input.dispatchMouseEvent', {'type': f'mouse{kind}', 'x': x, 'y': y, 'button': 'left', 'buttons': int(kind != 'Released'), 'clickCount': int(kind != 'Moved')})

    def click(self, target, button=0, x=0, y=0):
        """A real mouse click, through the browser's own hit testing."""
        left, top = self.at(target, x, y)
        self.actions([{'type': 'pointerMove', 'x': round(left), 'y': round(top), 'duration': 0},
                      {'type': 'pointerDown', 'button': button}, {'type': 'pause', 'duration': 50},
                      {'type': 'pointerUp', 'button': button}])

    def keys(self, *keys):
        """Real key presses, to whatever has the focus."""
        moves = [{'type': kind, 'value': key} for key in keys for kind in ('keyDown', 'keyUp')]
        self.request('POST', f'/session/{self.session}/actions', {'actions': [{'type': 'key', 'id': 'keys', 'actions': moves}]})

    def text(self, target):
        return self.js('return demoPage.find(arguments[0]).textContent', target)

    def screenshot(self, path):
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_bytes(base64.b64decode(self.request('GET', f'/session/{self.session}/screenshot')))

    def close(self):
        if self.session:
            try:
                self.request('DELETE', f'/session/{self.session}')
            except Exception:
                pass
        self.driver.terminate()
        self.driver.wait(timeout=10)
        self.server.shutdown()
        self.server.server_close()
