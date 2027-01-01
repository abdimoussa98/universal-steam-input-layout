"""The packaged page in a real Chrome: its policy, what a person can do on it, every word on it, and how it looks."""
import argparse
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
import shutil
import traceback
from demo_browser_client import Browser
import browser_files as files
import browser_flicker
import browser_gyro as gyro
import browser_labels
import browser_look
import browser_page as page
import browser_navigation
import browser_phone
import browser_players as players
import browser_scenes as scenes
import browser_sensitivity
import browser_ways as ways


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
                         geolocation=False, usb=True, hid=True), tried
    log = [entry['message'] for entry in browser.request('POST', f'/session/{browser.session}/se/log', {'type': 'browser'})]
    noise = [line for line in log if 'example.com' not in line and 'Content Security Policy' not in line
             and 'TrustedHTML' not in line and 'GPU' not in line and 'GL Driver' not in line
             # Chrome on Linux has no Web Bluetooth, so it doesn't know the name being refused.
             and "Unrecognized feature: 'bluetooth'" not in line]
    assert noise == [], noise
    print('PASS: the page runs inside its policy, which stops inline code, other sites and unused powers', flush=True)


def faultless(browser):
    """The page itself reported no error, whatever the checks saw."""
    faults = browser.js('return sessionStorage.demoFaults')
    assert not faults, f'an error on the page: {faults}'


def each(*checks):
    def part(browser):
        for check in checks:
            check(browser)
    return part


PARTS = {
    'policy': policy,
    'navigation': browser_navigation.navigation,
    'page': each(page.layouts, page.speed, page.timing, page.one_ring, page.countdown, page.pace, page.sizing, page.clock, page.slow, page.hands, page.lookup),
    'files': files.downloads,
    'sensitivity': browser_sensitivity.section,
    'layers': each(page.layers, page.clicking, page.touching, page.resting, page.aiming, page.tilt),
    'gyro': each(gyro.colours, gyro.stacking, gyro.edge, gyro.stepping),
    'scenes': each(scenes.sorted_out, scenes.put_away, scenes.walked, scenes.linked),
    'scenes-art': scenes.same_controller,
    **{f'scenes-{controller}': scenes.played(controller, variant) for controller, variant in scenes.LAYOUTS},
    'scenes-room': scenes.roomy((*scenes.SIZES, (1400, 800))),
    'scenes-upright': scenes.roomy(scenes.UPRIGHT, touch=True),
    'scenes-sideways': scenes.roomy((*scenes.SIDEWAYS, *scenes.TABLET), touch=True),
    'pads': each(page.pad_alignment, page.pad_views, page.pads, page.brightness, page.plain, page.double_tap, page.rings),
    'flicker': browser_flicker.tapping,
    'truth': browser_labels.truth,
    'presses': browser_labels.presses,
    'fit': browser_look.fits,
    'look': each(browser_look.outputs, browser_look.anatomy, browser_look.shapes, browser_look.shoulders, browser_look.steady, browser_look.look, browser_look.steady),   # look leaves the wide font on
    'upright': lambda browser: browser_look.look(browser, browser_look.UPRIGHT, touch=True),
    'sideways': lambda browser: browser_look.look(browser, browser_look.SIDEWAYS, touch=True),
    'tablet': lambda browser: browser_look.look(browser, browser_look.TABLET, touch=True),
    **{f'ways-{kind}': ways.hands(kind) for kind in ('mouse', 'pen', 'finger')},
    'ways-keys': ways.keyboard,
    'touch': browser_phone.touch,
    'players': players.kinds,
    'players-two': each(players.gamepad_access, players.arrivals, players.swaps, players.odd, players.told),
    'cable': players.cable,
    'hid': each(page.hardware, players.reader),
    'hid-edge': players.edge,
}


def check(name, args):
    """One part in a browser of its own, so parts can't lean on what another left behind."""
    browser = Browser(args)
    try:
        browser.start()
        PARTS[name](browser)
        faultless(browser)
        if args.coverage:
            browser.covered()
            browser.coverage.save(args.coverage / f'{name}.json')
        if args.screenshot and name == 'page':
            browser.screenshot(args.screenshot)
        return None
    except Exception as error:
        report = [f'FAIL: {name}', ''.join(traceback.format_exception(type(error), error, error.__traceback__))]
        if browser.session:
            report.append(f'The layout then: {browser.snapshot()}')
            report.append(f'The page reported: {browser.js("return sessionStorage.demoFaults")}')
            if args.screenshot:
                browser.screenshot(args.screenshot)
        return '\n'.join(report)
    finally:
        browser.close()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--bundle', type=Path, default=Path('web-app/dist'))
    parser.add_argument('--driver', default=shutil.which('chromedriver'))
    parser.add_argument('--browser-binary')
    parser.add_argument('--webhid', action='store_true')
    parser.add_argument('--webdriver-delay-ms', type=int, default=0)
    parser.add_argument('--screenshot', type=Path)
    parser.add_argument('--coverage', type=Path, help='A folder for what ran of the page, one file for each part. See page_coverage.py')
    parser.add_argument('--part', choices=PARTS, action='append', help='Run only this part; repeatable')
    parser.add_argument('--jobs', type=int, default=3, help='Browsers to run at the same time')
    args = parser.parse_args()
    if not args.driver:
        parser.error('ChromeDriver required')
    names = args.part or [name for name in PARTS if not name.startswith('hid') or args.webhid]
    with ThreadPoolExecutor(args.jobs) as pool:
        failures = [report for report in pool.map(lambda name: check(name, args), names) if report]
    for report in failures:
        print(report, flush=True)
    raise SystemExit(bool(failures))


if __name__ == '__main__':
    main()
