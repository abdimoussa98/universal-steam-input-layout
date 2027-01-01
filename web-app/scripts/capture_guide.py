"""Refresh the reader guide from a locally built viewer. Requires Playwright and Chrome."""
import functools
import hashlib
import json
import sys
import threading
from pathlib import Path

from record_guide import Quiet, Server

ROOT = Path(__file__).resolve().parents[1]
DOCS = ROOT.parent / "docs" / "guide"
SHOTS = [
    ("gamepad", "ibex", "gestures/stateful/gamepad/left", False),
    ("lesson", "ibex", "gestures/stateful/gamepad/right", True),
    ("lessons", "ibex", "gestures/stateful/gamepad/right", True),
    ("exits", "ibex", "gestures/held/temp/left", True),
    ("edge-exit", "dse", "gestures/held/temp/right", False),
    ("swipe", "ibex", "", False),
    ("deck", "neptune", "right-pad", False),
    ("touchpad", "dse", "touchpad", False),
    ("turning", "generic", "turning", False),
]


def capture(browser, url, name, model, path, mobile):
    width, height = (390, 844) if mobile else (1366, 900)
    page = browser.new_page(viewport=dict(width=width, height=height), is_mobile=mobile, has_touch=mobile)
    page.goto(url)
    page.wait_for_selector('#stage .controller')
    errors = []
    page.on('pageerror', lambda e: errors.append(str(e)))
    profile = page.evaluate("""model=>{
        document.querySelector('[data-controller="'+model+'"]').click();
        const cat=JSON.parse(keybindApp.catalog()), profile=cat.layouts[cat.selection];
        if(profile.controller!==model) throw Error('Wrong controller');
        const hash=JSON.parse(keybindApp.diagnostic_snapshot()).sha256;
        return {model,gyro:profile.gyro,buttons:profile.variant,version:profile.version,hash};
    }""", model)
    if path:
        page.evaluate('path=>location.hash=path',path)
        page.wait_for_selector(f'[data-path="{path}"][aria-current=page]',state="attached")
    if name in ('exits', 'edge-exit'):
        page.locator('#scene .steps [data-part=leave] button').first.click()
        if name == 'edge-exit':
            page.locator('#scene-exits [data-kind=press]').first.click()
            page.locator('#scene-exits [aria-label="Press Cross"]').click()
            assert 'sends H' in page.locator('#scene .line').inner_text()
    if name == 'lessons':
        page.tap('#lesson-row')
        assert page.locator('#lesson-list [aria-current=page]').is_visible()
    if name == 'swipe':
        page.locator('[data-pointer=touch]').click()
        x, y = page.locator('#stage [data-pad=left_trackpad]').evaluate('''el=>{
            const p=new DOMPoint(0,0).matrixTransform(el.getScreenCTM());
            return [p.x,p.y];
        }''')
        page.mouse.move(x,y)
        page.mouse.down()
        page.mouse.move(x+5,y-45,steps=6)
        page.wait_for_selector('#stage .pad-map [data-release]')
        assert 'TAB' in page.evaluate("JSON.parse(keybindApp.diagnostic_snapshot()).output.down")
    if name == 'deck':
        page.locator('#lesson-topics [data-topic=scroll]').click()
        page.evaluate("""()=>{
            const bar=document.querySelector('#lesson-bar');
            bar.value=3500;
            bar.dispatchEvent(new Event('input'));
        }""")
    page.evaluate("async()=>{await document.fonts.ready;document.activeElement.blur();scrollTo(0,0)}")
    page.wait_for_timeout(550)
    assert not errors, errors
    file = DOCS / (name+'.png')
    page.screenshot(path=file,full_page=name in ('lessons','deck','turning','exits','edge-exit'))
    page.close()
    return {**profile, 'file':file.name,'viewport':[width,height], 'lesson':path or 'Playground',
            'sha256':hashlib.sha256(file.read_bytes()).hexdigest()}


def main(bundle):
    from playwright.sync_api import sync_playwright
    DOCS.mkdir(exist_ok=True)
    server = Server(('127.0.0.1',0),functools.partial(Quiet, directory=str(bundle)))
    threading.Thread(target=server.serve_forever,daemon=True).start()
    with sync_playwright() as pw:
        browser=pw.chromium.launch(channel='chrome',headless=True)
        url=f'http://127.0.0.1:{server.server_port}/'
        results=[capture(browser,url,*args) for args in SHOTS]
        browser.close()
    (DOCS/'captures.json').write_text(json.dumps(results,indent=2)+'\n',encoding='utf8',newline='\n')


if __name__ == '__main__':
    main(Path(sys.argv[1]) if len(sys.argv)>1 else ROOT/'dist')
