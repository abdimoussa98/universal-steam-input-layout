"""Navigate by the visible links and controls, including the phone's inline gesture player."""

from browser_page import A, choose, fresh


TOPICS = ('gestures', 'trackpads', 'right-pad', 'wasd', 'turning', 'sensitivity')


def current_page(browser, index):
    """Exactly one tab carries both the current-page state and the selected fill."""
    selected = browser.js("""
      const tabs = [...document.querySelectorAll('.pages a')], active = tabs[arguments[0]];
      const fill = getComputedStyle(active).backgroundColor;
      return tabs.map(link => [link.getAttribute('aria-current'),
        getComputedStyle(link).backgroundColor === fill && fill !== 'rgba(0, 0, 0, 0)']);
    """, index)
    assert selected == [['page', True] if i == index else [None, False] for i in range(2)], selected


def current(browser, topic):
    section = 'trackpads' if topic=='right-pad' else topic
    browser.wait(lambda: browser.js("return demoPage.find('#'+arguments[0]).checkVisibility()",section),
                 f'the Guide opens {topic}')
    browser.run('await demoPage.frames(2)')
    current_page(browser, 1)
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
    assert browser.js("""return [...document.querySelectorAll('#guide button[aria-expanded]')].every(button => {
        const panel = document.getElementById(button.getAttribute('aria-controls'));
        const label = button.querySelector('.control-action');
        const action = panel.hidden ? 'Show' : 'Hide';
        return label.textContent === action + (button.id === 'lesson-row' ? ' lessons' : '') &&
          button.getAttribute('aria-expanded') === String(!panel.hidden);
    })""")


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
    current_page(browser, 0)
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
        press('#lesson-row')
    else:
        press('#scenes [data-group=stateful] > button')
        press('#scenes [data-group=held] > button')
        press('#lesson-list [data-topic=gestures] > button')
        press('#lesson-list [data-topic=gestures] > button')
    assert browser.js("""const item=document.querySelector('#lesson-list [aria-current=page]');
        const r=item.getBoundingClientRect();
        return item.dataset.path==='gestures/stateful/gamepad/right' && r.height &&
          item.contains(document.elementFromPoint(r.x+r.width/2,r.y+r.height/2))"""), 'current shortcut visible on reopen'
    if width <= 800:
        press('#lesson-row')
    assert browser.text('#scene .step-info b').startswith('Step 2')
    open_lesson(browser,'wasd')
    browser.js('history.back()')
    current(browser,'gestures')
    assert browser.text('#scene .step-info b').startswith('Step 2')
    browser.js('history.forward()')
    current(browser,'wasd')
    press('.pages a:first-child')
    # The hash can change before the browser has delivered hashchange and moved the landscape header.
    browser.wait(lambda: browser.js("return !location.hash && demoPage.find('#stage').checkVisibility()"),
                 'back to Playground')
    current_page(browser, 0)
    press('.pages a:last-child')
    current(browser,'wasd')
    open_lesson(browser,'gestures/stateful/gyro')
    press('.pages a:first-child')
    browser.wait(lambda: browser.js("return !location.hash && demoPage.find('#stage').checkVisibility()"),
                 'return from Gestures')
    current_page(browser, 0)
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
            browser.wait(lambda:browser.js("return demoPage.find('#lesson-row').checkVisibility() && demoPage.find('#lesson-list').hidden"),'closed after rotation')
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
        # The sticky header's document offset grows with scroll. Its height alone
        # determines where the fixed drawing starts, including after a resize.
        browser.js('scrollTo(0,400)')
        browser.size(width-2, height, touch=True)
        browser.run('await demoPage.frames(3)')
        assert browser.js("""const box=s=>demoPage.find(s).getBoundingClientRect();
            return box('#stage').height>0 && Math.abs(box('.top').bottom-box('#stage').top)<=1""")
        browser.js('scrollTo(0,0)')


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


def picker_labels(browser, width, height):
    """Read the same state a visitor sees, including a nested menu in Download."""
    mobile = width <= 800
    browser.size(width, height, touch=mobile)
    press = browser.tap if mobile else browser.click

    def check(trigger, expanded):
        browser.wait(lambda: browser.js("""
          const button = demoPage.find(arguments[0]), open = arguments[1];
          const panel = document.getElementById(button.getAttribute('popovertarget'));
          const labels = button.querySelectorAll('.control-action');
          if (labels.length !== 1 || labels[0].textContent !== (open ? 'Close' : 'Change') ||
              button.getAttribute('aria-expanded') !== String(open) ||
              panel.matches(':popover-open') !== open) return false;
          if (!open) return true;
          const box = button.getBoundingClientRect(), menu = panel.getBoundingClientRect();
          return (menu.bottom <= box.top || menu.top >= box.bottom) &&
            menu.left >= 0 && menu.right <= innerWidth + 1 && menu.top >= 0 && menu.bottom <= innerHeight + 1;
        """, trigger, expanded), f'{trigger} label, visibility and placement at {width}')

    for button in ('#layout-choice', '#system-choice'):
        if button == '#system-choice':
            press('#download')
        check(button, False)
        # On a quick reopen, a delayed toggle event must never let the first click
        # land on the Playground or the download dialog behind the menu.
        assert browser.run("""const button = demoPage.find(args[0]);
          const panel = document.getElementById(button.getAttribute('popovertarget'));
          button.click();
          await Promise.resolve();
          const item = panel.querySelector('button');
          const r = item.getBoundingClientRect();
          const hit = item.contains(document.elementFromPoint(r.x + r.width/2, r.y + r.height/2));
          panel.hidePopover();
          await demoPage.frames(2);
          return hit;""",button), (button,width,'first choice obscured')
        press(button)
        check(button, True)
        if button == '#layout-choice' and width == 667:
            # A longer field can increase the height of the narrow landscape header.
            for variant in ['alternative', 'default']:
                press(f'[data-variant={variant}]')
                browser.run('await demoPage.frames(2)')
                check(button, True)
        press(button)
        check(button, False)
        press(button)
        check(button, True)
        if button == '#layout-choice' and width == 667:
            assert browser.js("""const menu=demoPage.find('#layouts').getBoundingClientRect();
                const last=demoPage.find('[data-variant=default]').getBoundingClientRect();
                return last.top >= menu.top && last.bottom <= menu.bottom"""), 'reveal the last changed field'
        browser.keys('\ue00c')
        check(button, False)
    assert browser.js("return demoPage.find('#downloads').open")
    press('.close-downloads')


def anchors(browser):
    """Check the same header grid at the same scroll position on both pages."""
    for w,h in ((2560,1440),(1920,1080),(1440,900),(801,900),(800,900),(390,844),(320,460),(844,390),(667,331)):
        browser.size(w,h,touch=w<1000)
        def boxes():
            browser.run("scrollTo(0,0); await demoPage.frames(2)")
            return browser.js("""return [...document.querySelectorAll('.pages a,#layout-choice,.field,.actions')].flatMap(el=>{
                const {x,y,width,height}=el.getBoundingClientRect();
                return [x,y,width,height];
            })""")
        start = boxes()
        browser.js("location.hash='gestures'")
        browser.wait(lambda:browser.js("return !document.querySelector('#guide').hidden"), 'Guide')
        guide = boxes()
        browser.js("location.hash=''")
        browser.wait(lambda:browser.js("return !document.querySelector('.play').hidden"), 'Playground')
        for other in (guide,boxes()):
            assert max(abs(x-y) for x,y in zip(start,other))<=1,(w,h,start,other)
        assert browser.js("return document.querySelector('#chips').offsetWidth <= 1564")


def reset_playground(browser):
    browser.size(1440,900)
    choose(browser,'ibex','default')
    browser.run("""const {find,frames}=demoPage;
      find('#size').value=120; find('#size').dispatchEvent(new Event('input'));
      demoPage.speed(2); find('[data-pointer=touch]').click();
      find('#keep').click(); find('layer:gyro').click(); await frames(5);""")
    browser.wait(lambda:browser.js("return !demoPage.find('#show-exits').hidden"), 'Ways out')
    browser.click('#show-exits')
    browser.click('#reset')
    browser.run("await demoPage.frames(3)")
    assert browser.snapshot()['stack']==['Base'] and not browser.snapshot()['held']
    assert browser.js("""const {find}=demoPage;
      return find('#size').value==='100' && find('#speed-now').textContent==='1/8×' &&
        find('#pointer [aria-pressed=true]').dataset.pointer==='click' &&
        find('#keep').getAttribute('aria-pressed')==='false' && !find('#log').childElementCount &&
        find('#reset-status').textContent==='Playground reset'""")
    browser.click('layer:gyro')
    browser.wait(lambda:browser.js("return !demoPage.find('#routes').hidden"),'Ways out opens after reset')
    x, y = browser.at('#routes button')
    browser.cdp('Input.dispatchMouseEvent', {'type':'mouseMoved', 'x':x, 'y':y})
    browser.wait(lambda:browser.js("return !!document.querySelector('#routes [data-preview]')"), 'preview exit')
    browser.js("demoPage.find('#reset').click()")
    browser.wait(lambda:browser.js("return !document.querySelector('#stage [data-exit]') && demoPage.find('#routes').hidden"),'reset clears preview')
    browser.run("""const {find,at,point,frames}=demoPage;
      point('pointerdown',at('pad:right_trackpad')); await frames(3);
      find('#reset').click(); find('#reset').click();
      point('pointerup',at('pad:right_trackpad')); await frames(3);""")
    assert not browser.snapshot()['held'] and not browser.snapshot()['timers']
    assert not browser.snapshot()['output']['down'] and browser.snapshot()['stack']==['Base']
    fresh(browser)


def navigation(browser):
    current_page(browser, 0)
    browser.run("""for (const el of document.querySelectorAll('details')) {
        const summary = el.querySelector('summary');
        const labels = summary.querySelectorAll('.control-action');
        if (labels.length !== 1) throw Error('expected one action per summary');
        const original = el.open;
        for (const open of [!original, original]) {
            const toggled = new Promise(resolve => el.addEventListener('toggle',resolve,{once:true}));
            if (open === original) el.open = open;
            else summary.click();
            await toggled;
            if (labels[0].textContent !== (open ? 'Hide' : 'Show')) throw Error('wrong summary state');
        }
    }""")
    browser.reload()
    current_page(browser, 0)
    anchors(browser)
    reset_playground(browser)
    for size in ((1440, 900), (393, 880), (667, 331), (320, 568)):
        picker_labels(browser, *size)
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
    browser.wait(lambda: browser.js("return demoPage.find('#layout-choice').getAttribute('aria-expanded')==='true'"),
                 'picker is positioned before keyboard navigation')
    browser.js("demoPage.find('#controllers button').focus()")
    browser.keys('\ue015')
    assert browser.js("return document.activeElement === demoPage.find('#controllers button:nth-child(2)')")
    browser.keys('\ue010')
    assert browser.js("return document.activeElement === demoPage.find('#variants button:last-child')")
    browser.keys('\ue011')
    assert browser.js("return document.activeElement === demoPage.find('#controllers button')")
    browser.keys('\ue00c')
    browser.click('#download')
    browser.click('#system-choice')
    browser.click('#systems button:nth-child(3)')
    assert browser.js("return demoPage.find('#template-os').value")=='linux'
    assert browser.text('#system-choice .system-name') == 'Linux / SteamOS'
    browser.click('.close-downloads')
    for old in ['steam','controls','guide','modes','gestures/held/unknown']:
        browser.js('location.hash=arguments[0]',old)
        current(browser,'gestures')
    browser.js("location.hash='turning'")
    current(browser,'turning')
    for i, result in enumerate(('Gyro pauses at the edge', 'Gyro stays on through both ramps', 'Normal speed'), 1):
        browser.click(f'#sens-case button:nth-child({i})')
        assert result in browser.text('#sens-turn strong')
    def chart():
        return browser.js("return [...document.querySelectorAll('#sens-ramps b')].map(n=>n.textContent)")
    assert chart()==['150%','Off','Off']
    browser.click('#sens-layer button:first-child')
    assert chart()==['75%','Off','Off']
    browser.click('#sens-case button:first-child')
    assert chart()==['150%','200%','250%']
    browser.js("location.hash = ''")
    browser.wait(lambda: browser.js("return demoPage.find('#stage').checkVisibility()"), 'home')
    reselect(browser)
    overlays(browser)
    landscape(browser)
    rotation(browser)
    for size in ((1440, 900), (820, 1100), (390, 844), (320, 535), (667, 331)):
        visit(browser, *size)
