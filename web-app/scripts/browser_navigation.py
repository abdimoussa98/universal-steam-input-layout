"""Navigate by the visible links and controls, including a phone's separate gesture picker."""

from browser_page import A, choose, fresh


TOPICS = ('guide', 'turning', 'wasd', 'modes', 'trackpads', 'sensitivity', 'steam', 'gestures')


def current(browser, topic):
    browser.wait(lambda: browser.js('return document.querySelector("#guide nav a[aria-current]")?.hash') == '#' + topic,
                 f'the Guide opens {topic}')
    browser.run('await demoPage.frames(2)')
    wrong = browser.js("""
      const nav = document.querySelector('#guide nav'), current = nav.querySelector('a[aria-current]');
      const panel = document.getElementById(current.hash === '#guide' ? 'which' : current.hash.slice(1));
      const picker = current.hash === '#gestures' && innerWidth <= 800;
      const wrong = [];
      if (document.title !== current.textContent || document.querySelector('.pages [aria-current]').hash !== current.hash)
        wrong.push('title or tab');
      if (!nav.checkVisibility() || nav.scrollWidth > nav.clientWidth + 1) wrong.push('sideways scroll');
      if (document.documentElement.scrollWidth > innerWidth) wrong.push('page overflow');
      if (document.activeElement !== (picker ? current : panel)) wrong.push('focus');
      if (!(picker ? document.querySelector('#scenes') : panel).checkVisibility()) wrong.push('content');
      for (const link of nav.querySelectorAll('a')) {
        const box = link.getBoundingClientRect();
        if (box.height < 35 || box.right > innerWidth || box.x < 0 || link.scrollWidth > link.clientWidth + 1)
          wrong.push(link.textContent);
      }
      return wrong;""")
    assert not wrong, (topic, wrong)


def controls(browser, press):
    assert browser.js("""return !document.querySelector('#pause').checkVisibility() &&
      document.querySelector('#size').clientWidth >= 36 && document.querySelector('#reset').checkVisibility()""")
    press('#tools-button')
    browser.wait(lambda: browser.js("return document.querySelector('#play-tools').matches(':popover-open')"), 'controls open')
    press('#pause')
    browser.wait(lambda: browser.text('#tools-button') == 'Paused', 'pause remains visible')
    press('#play-tools [popovertarget]')
    press('#tools-button')
    press('#pause')
    browser.wait(lambda: browser.text('#tools-button') == 'Controls', 'resumed')
    browser.keys('\ue00c')
    assert not browser.js("return document.querySelector('#pause').checkVisibility()")


def visit(browser, width, height):
    touch = width < 1200
    browser.size(width, height, touch)
    choose(browser, 'ibex', 'default')
    press = browser.tap if touch else browser.click
    controls(browser, press)
    press('.pages a:last-child')
    current(browser, 'guide')
    for topic in TOPICS[1:]:
        press(f'#guide nav a[href="#{topic}"]')
        current(browser, topic)
        if topic == 'modes':
            for i in (1, 2):
                press(f'.phase button:nth-child({i})')
                assert browser.js("return [...document.querySelectorAll('.phaseActive')].map(n=>n.textContent)") == [
                    'Mod 0' if i == 1 else 'Base', 'Gyro']
        if topic == 'trackpads':
            for side in ('right', 'left'):
                press('#lesson-' + side)
                assert browser.js("return demoPage.find(arguments[0]).getAttribute('aria-pressed')", '#lesson-' + side) == 'true'
    if width <= 800:
        press('#scenes [data-scene][aria-current]')
        browser.wait(lambda: browser.js("return demoPage.find('#scene-play').checkVisibility()"), 'watch the chosen gesture')
        press('#all-gestures')
        browser.wait(lambda: browser.js("return demoPage.find('#scenes').checkVisibility()"), 'back to the list')
    press('#guide nav a[href="#wasd"]')
    current(browser, 'wasd')
    press('#fast')
    browser.wait(lambda: 'skipped' in browser.text('#result'), 'a flick skips the modifier')
    press('.pages a:first-child')
    browser.wait(lambda: browser.js("return demoPage.find('#stage').checkVisibility()"), 'back to the Playground')
    press('.pages a:last-child')
    current(browser, 'wasd')
    browser.js('history.back()')
    browser.wait(lambda: browser.js("return !location.hash && demoPage.find('#stage').checkVisibility()"), 'history back')
    browser.js('history.forward()')
    current(browser, 'wasd')
    press('#guide nav a[href="#guide"]')
    current(browser, 'guide')
    press('.pages a:first-child')
    browser.wait(lambda: browser.js("return !location.hash && demoPage.find('#stage').checkVisibility()"), 'back to the Playground')
    print(f'PASS: all eight Guide topics, controls and history at {width} × {height}', flush=True)


def rotation(browser):
    """Turning a phone sideways and back preserves the list or the demo the reader chose."""
    browser.size(390, 844, touch=True)
    choose(browser, 'ibex', 'default')
    browser.js("location.hash = 'gestures'")
    current(browser, 'gestures')
    for player in (False, True):
        if player:
            browser.tap('#scenes [data-scene][aria-current]')
            browser.wait(lambda: browser.js("return demoPage.find('#gestures').checkVisibility()"), 'gesture open')
        browser.size(932, 430, touch=True)
        assert browser.js("return ['#scenes','#gestures'].every(id => demoPage.find(id).checkVisibility())")
        browser.size(390, 844, touch=True)
        visible = browser.js("return ['#scenes','#gestures'].map(id => demoPage.find(id).checkVisibility())")
        assert visible == [not player, player], ('rotation changed the selected view', visible)
    browser.js("location.hash = ''")
    browser.wait(lambda: browser.js("return demoPage.find('#stage').checkVisibility()"), 'playground after rotation')


def landscape(browser):
    """When the page is beside the controller, all layer names stay inside their buttons."""
    for width, height in ((901, 414), (932, 430), (980, 510), (1024, 448)):
        browser.size(width, height, touch=True)
        choose(browser, 'ibex', 'default')
        outside = browser.js("""return [...document.querySelectorAll('#chips button')].filter(button => {
            const rect = button.getBoundingClientRect(), name = button.querySelector('b').getBoundingClientRect();
            return name.x < rect.x - 1 || name.right > rect.right + 1 || rect.right > innerWidth;
        }).map(button => button.textContent)""")
        assert not outside, (width, outside)


def overlays(browser):
    """The previous page's dialogs and popovers must not block or steal focus from a history destination."""
    browser.size(1440, 900)
    browser.js("location.hash = 'modes'")
    current(browser, 'modes')
    for button, panel in (('#download', '#downloads'), ('#layout-choice', '#layouts'), ('#connection', '#help')):
        browser.click('#guide nav a[href="#steam"]')
        current(browser, 'steam')
        browser.click(button)
        browser.wait(lambda: browser.js('return demoPage.find(arguments[0]).checkVisibility()', panel), 'opened ' + panel)
        browser.js('history.back()')
        browser.wait(lambda: browser.js('return location.hash') == '#modes', 'back to Modes')
        browser.run('await demoPage.frames(3)')
        assert not browser.js('return demoPage.find(arguments[0]).checkVisibility()', panel), panel
        current(browser, 'modes')
    browser.click('.pages a:first-child')
    browser.wait(lambda: browser.js("return demoPage.find('#stage').checkVisibility()"), 'playground after overlays')


def reselect(browser):
    """Following an active topic again should focus its visible content without restarting it."""
    for width in (1440, 390):
        browser.size(width, 844, touch=width < 800)
        for topic in TOPICS:
            browser.js('location.hash = arguments[0]', topic)
            current(browser, topic)
            if topic == 'trackpads':
                browser.js("""const bar = demoPage.find('#lesson-bar');
                    bar.value = 1200; bar.dispatchEvent(new Event('input'))""")
            for link in ('#guide nav a[aria-current]', '.pages a:last-child'):
                browser.js('document.querySelector(arguments[0]).focus()', link)
                browser.keys('\ue007')
                current(browser, topic)
                assert browser.js('return scrollY') == 0, (width, topic, link)
                if topic == 'trackpads':
                    assert browser.js("return demoPage.find('#lesson-bar').valueAsNumber") == 1200
        browser.js("location.hash = ''")
        browser.wait(lambda: browser.js("return demoPage.find('#stage').checkVisibility()"), 'playground after reselect')


def navigation(browser):
    browser.size(1440, 900)
    choose(browser, 'ibex', 'default')
    fresh(browser)
    place = browser.at(A)
    browser.mouse('Pressed', *place)
    try:
        browser.wait(lambda: browser.js("""return [...document.querySelectorAll('#keyboard [data-down]')]
                     .some(key => key.textContent === 'F')"""), 'F lights up while held')
    finally:
        browser.mouse('Released', *place)
    browser.wait(lambda: not browser.js("return !!document.querySelector('#keyboard [data-down]')"), 'live keys clear')
    assert browser.text('#keyboard-title') == 'Keyboard'
    browser.size(1440, 800)
    fresh(browser)
    browser.click('layer:gyro')
    browser.wait(lambda: browser.snapshot()['stack'][-1] == 'Gyro' and
                 not browser.js("return demoPage.find('layer:cursor').disabled"), 'Gyro settles')
    browser.click('control:switch/left_bumper', button=2)
    browser.wait(lambda: browser.js("return !!document.querySelector('#routes button:nth-child(2)')"), 'two exits')
    assert browser.js("""const routes = document.querySelector('#routes');
        return routes.children[1].getBoundingClientRect().bottom <= routes.getBoundingClientRect().bottom""")
    fresh(browser)
    reselect(browser)
    overlays(browser)
    landscape(browser)
    rotation(browser)
    for size in ((1440, 900), (820, 1100), (390, 844), (320, 535), (667, 331)):
        visit(browser, *size)
