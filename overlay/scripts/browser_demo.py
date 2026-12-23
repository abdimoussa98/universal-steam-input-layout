"""Packaged-browser acceptance tests of executable layout outputs and mouse UI."""
import argparse
from concurrent.futures import ThreadPoolExecutor
import math
from pathlib import Path
import shutil
import traceback
from demo_browser_client import Browser
import browser_viewer
import browser_responsive
import browser_bindings
import browser_play


def basics(browser):
    browser_bindings.slider(browser)
    browser_viewer.lifecycle(browser)
    state = browser.snapshot()
    assert state['demo']['layout'] == 'ibex 1.4 · default', state
    assert state['demo']['timers'] == []
    browser.click('button_diamond/button_a')
    browser.wait(lambda: 'f' in browser.snapshot()['demo']['output']['text'], 'A must type its released-layout F binding')
    assert browser.snapshot()['demo']['output']['down'] == []
    browser.click('reset')
    # Stateful cursor entry uses the diagram's buttons and the layout's releases.
    browser.click('switch/button_menu', button=2)
    browser.click('right_joystick/click')
    browser.click('switch/button_menu', button=2)
    browser.wait(lambda: browser.snapshot()['demo']['mode'] == 'Cursor Gyro', 'cursor entry')
    assert browser.snapshot()['demo']['gyro']['status'] == 'Off'
    browser.click('right_joystick/touch', button=2)
    browser.wait(lambda: browser.snapshot()['demo']['gyro']['active'], 'gyro activation selector')
    browser.click('fine-motion')
    browser.click('sound')
    browser.wait(lambda: browser.snapshot()['sound'], 'sound enabled by user gesture')
    gyro = [('gyro', 0., 0.), ('gyro', .02, 0.), ('gyro', .04, 0.), ('gyro', .4, 0.)]
    events = [(30, 'gyro', 'mousedown', 0, 0)]
    events += [(30, t, 'mousemove', x, y) for t, x, y in gyro[1:]]
    events += [(30, 'gyro', 'mouseup', .4, 0)]
    result = browser.sequence(events)
    assert result['demo']['gyro']['motion']['ticks'] > 0, result
    assert result['demo']['output']['pointer'] != [0, 0], result
    browser.wait(lambda: browser.js('return demoAudio.events.some(e=>e.frequency===720)'), 'audible threshold feedback')
    browser.click('sound')
    browser.wait(lambda: not browser.snapshot()['sound'], 'sound muted')
    audio_count = browser.js('return demoAudio.events.length')
    browser.sequence(events)
    assert browser.js('return demoAudio.events.length') == audio_count, 'Muted motion scheduled sound'
    pointer = browser.snapshot()['demo']['output']['pointer']
    browser.click('recenter')
    assert browser.snapshot()['demo']['output']['pointer'] == pointer, 'Recenter emitted output'
    print('PASS: mouse buttons, stateful Cursor Gyro, activation, cuboid motion and threshold output', flush=True)
    for scale, frame_delay in ((1, 0), (10, 0), (1, 200)):
        browser.click('reset')
        browser.click(f'speed:{scale}')
        events = [(30, 'right_trackpad', 'mousedown', 0, 0), (60*scale, 'right_trackpad', 'mouseup', 0, 0),
                  (50*scale, 'right_trackpad', 'mousedown', 0, -.9)]
        events += [(30*scale, 'right_trackpad', 'mousemove', .9*math.cos(a), .9*math.sin(a))
                   for a in [(-90+i*30)*math.pi/180 for i in range(1, 10)]]
        events += [(30*scale, 'right_trackpad', 'mouseup', 0, .9)]
        result = browser.sequence(events, frame_delay_ms=frame_delay)
        assert result['demo']['output']['wheel'] > 0, result
        assert f'Scroll {result["demo"]["output"]["wheel"]:+}' in result['output_preview'][1], result
        browser_viewer.geometry(result)
        assert not any('RTP:' in layer for layer in result['demo']['stack']), result
        assert result['demo']['output']['down'] == [], result
        assert result['demo']['error'] is None, result
        edges = [e for e in result['demo']['output']['events'] if e['detail'] == 'right_trackpad/touch' and e['kind'] in ('press', 'release')]
        assert abs(edges[1]['at'] - edges[0]['at'] - 60) <= 1, edges
        assert abs(edges[2]['at'] - edges[1]['at'] - 50) <= 1, edges
    print('PASS: mouse double-touch scroll at 1x and 10x, exact input timing and 200 ms slow-frame regression', flush=True)


def layouts(browser):
    browser.click('pause')
    frozen = browser.snapshot()['demo']['now']
    browser.click('button_diamond/button_b')
    assert browser.snapshot()['demo']['now'] == frozen
    browser.click('pause')
    browser.click('reset')
    for index in range(6):
        browser.click('layout')
        browser.click(f'layout:{index}')
        expected = ['ibex 1.4', 'neptune 90.80', 'dse 1.4'][index // 2] + (' · alternative' if index % 2 else ' · default')
        browser.wait(lambda: browser.snapshot()['demo']['layout'] == expected, 'selected layout rendered')
        assert browser.snapshot()['demo']['error'] is None
        browser_viewer.selected_layout(browser, index)
        browser_bindings.inherited(browser, index)
    assert browser.snapshot()['demo']['layout'].startswith('dse')
    assert 'center_trackpad' in browser.snapshot()['targets']
    print('PASS: pause, reset and six layout selections', flush=True)
    print('PASS: all six layouts show and emit Mod 0 G/T/Z/X at 1x/10x, preserve labels through covers, and restore base labels', flush=True)
    browser_viewer.explorer(browser)


def policy(browser):
    """The page's own policy, seen from inside it: what it may not do."""
    reports = browser.js('return window.demoViolations')
    assert reports == [], ('the page breaks its own policy', reports)
    tried = browser.request('POST', f'/session/{browser.session}/execute/async', {'script': '''
      const done = arguments[arguments.length - 1], tried = {};
      const inline = document.createElement('div');
      inline.setAttribute('style', 'color: rgb(1, 2, 3)'); document.body.append(inline);
      tried.style = getComputedStyle(inline).color === 'rgb(1, 2, 3)'; inline.remove();
      try { inline.innerHTML = '<b>x</b>'; tried.html = true; } catch { tried.html = false; }
      const frame = document.createElement('iframe'); frame.src = 'https://example.com/';
      (async () => {
        try { await fetch('https://example.com/', {mode: 'no-cors'}); tried.elsewhere = true; }
        catch { tried.elsewhere = false; }
        tried.isolated = crossOriginIsolated;
        for (const name of ['camera', 'microphone', 'geolocation', 'usb'])
          tried[name] = document.featurePolicy ? document.featurePolicy.allowsFeature(name) : false;
        tried.hid = document.featurePolicy ? document.featurePolicy.allowsFeature('hid') : true;
        done(tried);
      })();
    ''', 'args': []})
    assert tried == dict(style=False, html=False, elsewhere=False, isolated=True, camera=False, microphone=False,
                         geolocation=False, usb=False, hid=True), tried
    log = [entry['message'] for entry in browser.request('POST', f'/session/{browser.session}/se/log', {'type': 'browser'})]
    noise = [line for line in log if 'example.com' not in line and 'Content Security Policy' not in line
             and 'TrustedHTML' not in line and 'GPU' not in line and 'GL Driver' not in line
             # Chrome on Linux has no Web Bluetooth, so it doesn't know the name being refused.
             and "Unrecognized feature: 'bluetooth'" not in line]
    assert noise == [], noise
    print('PASS: the page runs inside its policy, which stops inline code, other sites and unused powers', flush=True)


def sizes(browser):
    browser_viewer.narrow(browser)
    browser_responsive.responsive(browser)


def time_and_downloads(browser):
    browser_responsive.gyro_meter(browser)
    browser_responsive.playback(browser)
    browser.click('downloads')
    browser.wait(lambda: browser.js("return document.querySelector('#downloads').open"), 'downloads dialog')
    assert browser.js("return document.querySelector('.demo-identity').textContent.includes('The demo runs')")
    browser.js("document.querySelector('.close-downloads').click()")


def hardware(browser):
    browser.click('layout'); browser.click('layout:0')
    browser.wait(lambda: browser.snapshot()['demo']['layout'] == 'ibex 1.4 · default', 'HID layout selected')
    browser.click('speed:1')
    browser.click('connect')
    browser.wait(lambda: browser.snapshot()['browser_connection']['connected'], 'WebHID connection')
    browser.click('source')
    browser.click('source:webhid:steam-controller-usb')
    browser.wait(lambda: browser.snapshot()['source'] == 'webhid:steam-controller-usb', 'source selection rendered')
    # Two reports within one JS task must both reach the layout engine.
    browser.js('fakeHid.device.frame(1); fakeHid.device.frame(0)')
    browser.wait(lambda: browser.snapshot()['demo']['output']['text'] == 'f', 'queued HID press/release')
    assert browser.snapshot()['demo']['output']['down'] == []
    browser.js('fakeHid.device.frame(0x4000);fakeHid.device.frame(0x4020);fakeHid.device.frame(0x4000);fakeHid.device.frame(0);fakeHid.device.frame(0x100000)')
    browser.wait(lambda: browser.snapshot()['demo']['mode'] == 'Cursor Gyro', 'HID stateful gesture')
    browser.js('fakeHid.device.frame(0x100000,{31:1000,43:16384})')
    browser.wait(lambda: browser.snapshot()['demo']['gyro']['motion']['ticks'] > 0, 'HID gyro motion')
    browser.click('connect')
    browser.wait(lambda: not browser.snapshot()['browser_connection']['connected'], 'HID disconnect')
    browser.wait(lambda: browser.snapshot()['demo']['output']['down'] == [], 'disconnect output cleanup')
    print('PASS: queued WebHID button edges, real layer transitions, decoded gyro and disconnect', flush=True)


PARTS = {'policy': policy, 'basics': basics, 'layouts': layouts, 'play': browser_play.run, 'sizes': sizes,
         'time': time_and_downloads, 'hid': hardware}


def check(name, args):
    """One part in a browser of its own, so parts can't lean on what another left behind."""
    browser = Browser(args)
    try:
        browser.start()
        PARTS[name](browser)
        if args.screenshot and name == 'basics':
            browser.screenshot(args.screenshot)
        return None
    except Exception as error:
        report = [f'FAIL: {name}', ''.join(traceback.format_exception(type(error), error, error.__traceback__))]
        if browser.session:
            report += [f"Browser diagnostic: {browser.snapshot().get('demo')}",
                       f"Sequence timing: {browser.js('return window.demoSequenceTiming')}"]
            if args.screenshot:
                browser.screenshot(args.screenshot)
        return '\n'.join(report)
    finally:
        browser.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--bundle', type=Path, default=Path('overlay/dist'))
    parser.add_argument('--driver', default=shutil.which('chromedriver'))
    parser.add_argument('--browser-binary')
    parser.add_argument('--webhid', action='store_true')
    parser.add_argument('--webdriver-delay-ms', type=int, default=0)
    parser.add_argument('--screenshot', type=Path)
    parser.add_argument('--part', choices=PARTS, action='append', help='Run only this part; repeatable')
    parser.add_argument('--jobs', type=int, default=3, help='Browsers to run at the same time')
    args = parser.parse_args()
    if not args.driver:
        parser.error('ChromeDriver required')
    names = args.part or [name for name in PARTS if name != 'hid' or args.webhid]
    with ThreadPoolExecutor(args.jobs) as pool:
        failures = [report for report in pool.map(lambda name: check(name, args), names) if report]
    for report in failures:
        print(report, flush=True)
    raise SystemExit(bool(failures))


if __name__ == '__main__':
    main()
