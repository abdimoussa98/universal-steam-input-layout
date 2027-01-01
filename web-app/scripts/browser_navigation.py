"""Navigate by the visible links and controls, including the phone's inline gesture player."""

from browser_page import A, choose, fresh


TOPICS = ('gestures', 'trackpads', 'right-pad', 'wasd', 'turning', 'sensitivity')


def current(browser, topic):
    section = 'trackpads' if topic=='right-pad' else topic
    browser.wait(lambda: browser.js("return demoPage.find('#'+arguments[0]).checkVisibility()",section),
                 f'the Guide opens {topic}')
    browser.run('await demoPage.frames(2)')
    wrong = browser.js("""
      const nav = document.querySelector('#guide nav'), path = arguments[0], wrong = [];
      const active = nav.querySelectorAll('[aria-current]');
      if(active.length!==1 || !active[0].dataset.path.startsWith(path)) wrong.push('selection');
      if(innerWidth>800 && path==='gestures'){
        const box = q=>demoPage.find(q).getBoundingClientRect();
        for (const [control,area,edge] of [['.pages','#guide nav','left'],['.pages','#guide nav','right'],
             ['#layout-choice','#gestures','left'],['.actions','#gestures','right']])
          if(Math.abs(box(control)[edge]-box(area)[edge])>1) wrong.push(control+' alignment');
      }
      if (innerWidth<=800 && !demoPage.find('#lesson-list').hidden) wrong.push('open');
      if(document.querySelector('.pages [aria-current]').hash!==location.hash) wrong.push('tab');
      if(!nav.checkVisibility() || nav.scrollWidth>nav.clientWidth+1) wrong.push('nav overflow');
      if(document.documentElement.scrollWidth>innerWidth) wrong.push('overflow');
      for(const link of nav.querySelectorAll('button')){
        if(!link.checkVisibility())continue;
        const box = link.getBoundingClientRect();
        if(box.height<(innerWidth<=800?44:35) || link.scrollWidth>link.clientWidth+1)wrong.push(link.textContent);
      }
      return wrong;
    """,topic)
    assert not wrong,(topic,wrong)


def open_lesson(browser,path):
    mobile = browser.js('return innerWidth<=800')
    press = browser.tap if mobile else browser.click
    if mobile:
        press('#lesson-row')
    button = f'#lesson-list [data-path="{path}"]'
    for selector in browser.js("""
      let node = demoPage.find(arguments[0]), result = [];
      for(const key of ['topic','group']){
        const parent=node.closest('[data-'+key+']');
        if (parent && parent.firstChild.getAttribute('aria-expanded')!=='true')
          result.push('[data-'+key+'='+parent.dataset[key]+'] > button');
      }
      return result;
    """,button):
        press(selector)
    press(button)
    if mobile:
        assert browser.js("return document.activeElement.id === 'lesson-row'")
    else:
        assert browser.js("return document.activeElement===demoPage.find(arguments[0])", button)


def controls(browser, touch):
    assert browser.js("""return !document.querySelector('#pause,#step,#replay,#play-tools,#tools-button,#sound') &&
      ['#size','#speed'].every(id => demoPage.find(id).clientWidth >= 36 && demoPage.find(id).checkVisibility()) &&
      demoPage.find('#reset').checkVisibility()""")
    fresh(browser)
    def positions():
        return browser.js("""return [...document.querySelectorAll('#chips .hold-row > *')].map(el => {
            const {x, y, width, height} = el.getBoundingClientRect();
            return [x + scrollX, y + scrollY, width, height].map(Math.round);
        })""")
    before = positions()
    for side, name in [('left', 'Caps Lock'), ('right', 'Middle Click')]:
        selector = f'[data-center={side}]'
        assert browser.js("return demoPage.find(arguments[0]).getAttribute('aria-label')", selector) == f'{side} pad, {name}'
        if touch:
            browser.tap(selector)
        else:
            browser.js('demoPage.find(arguments[0]).focus()', selector)
            browser.keys('\ue007')
        browser.wait(lambda: browser.js("""return demoPage.find('.center-choices').inert &&
            !demoPage.find('layer:middle').disabled && demoPage.find('.center-binding').textContent === arguments[0]""",
            name), f'{name} held')
        assert positions() == before, side
        if touch:
            browser.tap('layer:middle')
        else:
            assert browser.js("return document.activeElement === demoPage.find('layer:middle')")
            browser.keys('\ue007')
        browser.wait(lambda: browser.js('return !demoPage.find(arguments[0]).disabled', selector), 'choices restored')
        if not touch:
            assert browser.js('return document.activeElement === demoPage.find(arguments[0])', selector)
        assert positions() == before, side


def visit(browser, width, height):
    touch = width < 1200
    browser.size(width, height, touch)
    choose(browser, 'ibex', 'default')
    press = browser.tap if touch else browser.click
    controls(browser, touch)
    press('.pages a:last-child')
    current(browser, 'gestures')
    for path in TOPICS[1:]:
        open_lesson(browser,path)
        current(browser,path)
    open_lesson(browser,'gestures/stateful/gamepad/right')
    current(browser,'gestures')
    press('#scene-next')
    assert browser.text('#scene .step-info b').startswith('Step 2')
    if width <= 800:
        press('#lesson-row')
        press('#lesson-list [data-group=held] > button')
        press('#lesson-row')
    else:
        press('#scenes [data-group=stateful] > button')
        press('#scenes [data-group=held] > button')
    assert browser.text('#scene .step-info b').startswith('Step 2')
    open_lesson(browser,'wasd')
    browser.js('history.back()')
    current(browser,'gestures')
    assert browser.text('#scene .step-info b').startswith('Step 2')
    browser.js('history.forward()')
    current(browser,'wasd')
    press('.pages a:first-child')
    browser.wait(lambda: browser.js("return !location.hash"), 'back to Playground')
    press('.pages a:last-child')
    current(browser,'wasd')
    open_lesson(browser,'gestures/stateful/gyro')
    press('.pages a:first-child')
    browser.wait(lambda: browser.js("return !location.hash"), 'return from Gestures')
    print(f'PASS: Guide, controls and history at {width} × {height}',flush=True)


def rotation(browser):
    browser.size(390,844,touch=True)
    choose(browser,'ibex','default')
    browser.js("location.hash='gestures'")
    current(browser,'gestures')
    browser.tap('#scene-next')
    for by in ('escape','outside','rotate'):
        browser.tap('#lesson-row')
        if by=='escape':
            browser.keys('\ue00c')
        elif by=='outside':
            browser.js("demoPage.find('#scene-play').click()")
        else:
            browser.size(932,430,touch=True)
            assert browser.js("return demoPage.find('#lesson-list').checkVisibility()")
            browser.size(390,844,touch=True)
        current(browser,'gestures')
        assert browser.text('#scene .step-info b').startswith('Step 2')
        assert browser.text('#scene-play')=='Play'
    browser.js("location.hash=''")
    browser.wait(lambda:browser.js("return demoPage.find('#stage').checkVisibility()"),'home')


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
    browser.js("location.hash='modes'")
    current(browser,'gestures')
    for button,panel in (('#download','#downloads'),('#layout-choice','#layouts'),('#connection','#help')):
        open_lesson(browser,'wasd')
        browser.click(button)
        browser.wait(lambda:browser.js('return demoPage.find(arguments[0]).checkVisibility()',panel),'opened '+panel)
        browser.js('history.back()')
        current(browser,'gestures')
        assert not browser.js('return demoPage.find(arguments[0]).checkVisibility()',panel),panel
    browser.click('.pages a:first-child')
    browser.wait(lambda:browser.js("return demoPage.find('#stage').checkVisibility()"),'home')


def reselect(browser):
    for width in (1440,390):
        browser.size(width,844,touch=width<800)
        for topic in TOPICS:
            browser.js('location.hash=arguments[0]',topic)
            current(browser,topic)
            if topic=='trackpads':
                browser.js("const bar=demoPage.find('#lesson-bar');bar.value=1200;bar.dispatchEvent(new Event('input'))")
            active=browser.js("return demoPage.find('#lesson-list [aria-current]').dataset.path")
            open_lesson(browser,active)
            browser.js("demoPage.find('.pages a:last-child').focus()")
            browser.keys('\ue007')
            current(browser,topic)
            assert browser.js('return scrollY')==0
            if topic=='trackpads':
                assert browser.js("return demoPage.find('#lesson-bar').valueAsNumber")==1200
        browser.js("location.hash=''")
        browser.wait(lambda:browser.js("return demoPage.find('#stage').checkVisibility()"),'home')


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
    assert browser.js("return document.querySelector('.pages a:last-child').hash") == '#gestures'
    browser.click('#layout-choice')
    browser.js("demoPage.find('#controllers button').focus()")
    browser.keys('\ue015')
    browser.keys('\ue00c')
    browser.click('#download')
    browser.click('#system-choice')
    browser.click('#systems button:nth-child(3)')
    assert browser.js("return demoPage.find('#template-os').value")=='linux'
    browser.click('.close-downloads')
    for old in ['steam','controls','guide','modes','gestures/held/unknown']:
        browser.js('location.hash=arguments[0]',old)
        current(browser,'gestures')
    browser.js("location.hash='turning'")
    current(browser,'turning')
    for i, result in enumerate(('Gyro pauses', 'Gyro keeps aiming', 'No speed ramps'), 1):
        browser.click(f'#sens-case button:nth-child({i})')
        assert browser.text('#sens-turn strong') == result
    browser.js("location.hash = ''")
    browser.wait(lambda: browser.js("return demoPage.find('#stage').checkVisibility()"), 'home')
    reselect(browser)
    overlays(browser)
    landscape(browser)
    rotation(browser)
    for size in ((1440, 900), (820, 1100), (390, 844), (320, 535), (667, 331)):
        visit(browser, *size)
