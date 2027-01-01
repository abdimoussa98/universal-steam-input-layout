"""The page Sensitivity: its numbers go together, its pictures follow them, and it says where Steam has them."""
import re
from browser_labels import choose
from browser_navigation import current_page
from browser_look import SIDEWAYS, WIDE, wear
from browser_phone import UPRIGHT
from browser_players import BUTTON, EDGE, does, plug, pull, up

FIELDS = ('sens', 'dots', 'rws', 'zone', 'stick')


def numbers(browser, *names):
    return browser.js('return arguments[0].map(name => Number(document.getElementById(`sens-${name}`).value))', names or FIELDS)


def words(browser, name):
    return browser.text(f'#sens-{name}')


def give(browser, name, value, kind='input'):
    """Type a number into a field, or put a slider or a choice there, as the browser tells the page of it."""
    browser.js("""const node = document.getElementById(`sens-${arguments[0]}`); node.focus();
      if (node.type === 'checkbox') return node.click();
      node.value = arguments[1]; node.dispatchEvent(new Event(arguments[2], {bubbles: true}))""", name, value, kind)


def leave(browser):
    browser.js("const node = document.activeElement; node.dispatchEvent(new Event('change', {bubbles: true})); node.blur()")


def own(browser):
    """What the layout says, from the same place the page has it from."""
    return browser.js('const {layouts, selection} = JSON.parse(keybindApp.catalog()); return layouts[selection].aim')


def together(browser):
    """Aimlabs' sens and the dots are one number, the stick goes with the gyro, and Reset brings the layout's own back."""
    aim = own(browser)
    opened = [aim['dots'], aim['rws'] / 100, aim['zone'] / 100, aim['stick'][0]]
    assert numbers(browser, *FIELDS[1:]) == opened, ('it opens with what the layout has', opened)
    assert browser.js('return document.querySelector("#sens-reset").disabled'), 'nothing to reset'
    said = f"{7200 / aim['dots']:.2f}"
    assert browser.js('return document.querySelector("#sens-sens").value') == said == words(browser, 'built-sens'), said
    def ramps():
        curve = browser.js('return [...document.querySelectorAll("#sens-curve .full")].map(node => Number(node.textContent))')
        edge = browser.js('return [...document.querySelectorAll("#sens-ramps b")].map(node => parseFloat(node.textContent))')
        assert curve == edge, ('At the edge must follow the current curve', curve, edge)
        return curve
    assert ramps() == aim['stick'], ramps()
    def modifiers():
        return browser.js('return [...document.querySelectorAll("#sens-modifier b")].map(n=>parseFloat(n.textContent))')
    assert modifiers() == aim['mod_stick']
    give(browser, 'sens', 1.25)
    turn = 5760 / aim['dots']
    assert numbers(browser, 'dots', 'stick') == [5760, round(aim['stick'][0] * turn)], numbers(browser)
    assert ramps() == [round(v * turn) for v in aim['stick']], 'both ramps go with it'
    give(browser, 'sens', '')
    give(browser, 'sens', 0)
    assert numbers(browser, 'dots') == [5760], 'a field that is empty, or none at all, changes nothing'
    leave(browser)
    assert numbers(browser, 'sens') == [1.25], 'and says again what counts'
    assert words(browser, 'at-dots') == '5760' and words(browser, 'at-stick-1').endswith('1.33× Base'), 'the steps for Steam have the same numbers'
    assert f'{turn * 1:.2f}'.rstrip('0') + '×' in words(browser, 'cursor-note'), words(browser, 'cursor-note')
    give(browser, 'dots', 32000)
    assert 'Steam stops at 32,000' in words(browser, 'dots-note')
    give(browser, 'sens', float(said))
    assert numbers(browser, *FIELDS[1:]) == opened, 'the sens it was built with is the layout’s own dots'
    give(browser, 'rws', aim['rws'] / 200)
    assert numbers(browser, 'stick', 'zone') == [round(aim['stick'][0] / 2), aim['zone'] / 200], 'half the RWS, half the stick and half the zone'
    give(browser, 'keep', None)
    assert numbers(browser, 'stick') == [aim['stick'][0]], 'let go, it goes with the dots alone'
    give(browser, 'stick', 9)
    leave(browser)
    assert numbers(browser, 'stick', 'rws') == [10, aim['rws'] / 200], 'by hand no lower than Steam goes, and it moves alone'
    give(browser, 'keep', None)
    assert numbers(browser, 'stick') == [10], 'what was typed stays when it is tied again'
    assert modifiers() == [10, 10], 'Steam minimum applies to both modifier settings'
    browser.click('#sens-reset')
    for name, twice in (('stick', aim['stick'][0] * 2), ('zone', aim['zone'] / 50), ('rws', aim['rws'] / 50)):
        give(browser, name, twice)
        assert numbers(browser, 'rws', 'zone', 'stick') == [aim['rws'] / 50, aim['zone'] / 50, aim['stick'][0] * 2], (name, 'moves the two others by as much', numbers(browser))
        assert ramps() == [v * 2 for v in aim['stick']], 'with both ramps'
        browser.click('#sens-reset')
    give(browser, 'stick', 113)
    assert modifiers() == [57, 113], 'round the modifier as in the exported file'
    assert words(browser, 'at-stick-2') == '188, 1.67× Base', 'their share is the layout’s, not that of the rounded numbers'
    give(browser, 'stick-slide', 1000)
    assert numbers(browser, 'rws') == [30] and numbers(browser, 'stick') == [round(aim['stick'][0] * 3000 / aim['rws'])], 'its slider goes as far as the RWS does'
    give(browser, 'keep', None)
    give(browser, 'stick-slide', 1000)
    assert numbers(browser, 'stick') == [1500] and ramps() == [1500, 2000, 2500], 'and alone to its end'
    give(browser, 'zone', 5)
    browser.click('#sens-reset')
    assert numbers(browser, *FIELDS[1:]) == opened and browser.js('return document.querySelector("#sens-reset").disabled') and browser.js('return document.querySelector("#sens-keep").checked'), 'all of it is the layout’s own again'


def dead(browser):
    """The stick's two dead zones stand under its curve, change it, and stay apart."""
    assert numbers(browser, 'inner', 'outer') == [10, 97.7]
    line = lambda: browser.js('return document.querySelector("#sens-curve .of-aim").getAttribute("d")')
    before = line()
    give(browser, 'inner-slide', 250)
    assert numbers(browser, 'inner') == [25] and line() != before and words(browser, 'curve-said').startswith('Nothing up to 25%, then evenly faster up to 97.7%.')
    give(browser, 'outer', 9)
    leave(browser)
    assert numbers(browser, 'inner', 'outer') == [25, 30], 'the outer stops short of the inner'
    assert [words(browser, 'at-inner'), words(browser, 'at-outer')] == ['8192', '9830'], 'the steps for Steam have its own numbers'
    give(browser, 'inner', 0)
    assert words(browser, 'curve-said').startswith('Evenly faster up to 30%.')
    browser.reload()
    assert numbers(browser, 'inner', 'outer') == [10, 97.7] and line() == before


def zone(browser):
    """The zone goes with the RWS, or stays where it is once its box is let go."""
    aim = own(browser)
    shown = lambda name: browser.js('return !document.getElementById(`sens-${arguments[0]}`).hidden', name)
    assert not shown('capped')
    give(browser, 'rws', 2)
    good = round(aim['zone'] * 200 / aim['rws'] / 10) / 10
    assert numbers(browser, 'zone') == [good] and f'{good:g}' == words(browser, 'at-zone') and 'feels the same' in words(browser, 'zone-note')
    give(browser, 'keep-zone', None)
    assert numbers(browser, 'zone') == [aim['zone'] / 100] and 'stays at 3 °/s' in words(browser, 'zone-note'), words(browser, 'zone-note')
    give(browser, 'keep-zone', None)
    assert numbers(browser, 'zone') == [good]
    steps = browser.js('return [...document.querySelectorAll("#sens-steps tr")].map(row => [...row.querySelectorAll("td")].map(cell => cell.textContent))')
    assert steps[1][2] == '1.00' and steps[1][5] == '2.00' and steps[2][5] == '1.00' and steps[0][5].endswith('+'), ('half way up is half of it', steps)
    line = lambda name: browser.js('return document.querySelector(`#sens-line .${arguments[0]}`).getAttribute("d")', name)
    before = line('of-aim')
    give(browser, 'zone-slide', 0)
    assert numbers(browser, 'zone', 'rws') == [0, 2] and 'full strength at any speed' in words(browser, 'said') and line('of-aim') != before
    give(browser, 'zone-slide', 600)
    assert numbers(browser, 'zone') == [9]
    give(browser, 'rws-slide', 1000)
    give(browser, 'dots', 32000)
    assert numbers(browser, 'rws') == [30] and shown('capped'), 'a stick that Steam cuts short is said to be'
    browser.click('#sens-reset')


def picture(browser):
    """What the dials show, and what the line says of the place under the pointer."""
    rws = own(browser)['rws'] / 100
    assert words(browser, 'rws-note') == f'{rws:.2f} horizontal, {rws / 2:.2f} vertical.', words(browser, 'rws-note')
    page = browser.text('#sensitivity')
    assert not re.search('gyro cursor', browser.js('return document.querySelector("#sensitivity").innerText'), re.I), 'nothing of Gyro Cursor while its pointer is as the layout has it'
    assert 'Real World Sensitivity' in page and not [word for word in ('ideways', 'p and down') if word in page], 'it says what RWS is, and has one pair of words for the two ways'
    assert f'the game {rws * 10:g}°' in browser.text('#sens-across figcaption') and f'the game {rws * 5:g}°' in browser.text('#sens-up figcaption')
    give(browser, 'rws', 30)
    assert 'the game 300°' in browser.text('#sens-across figcaption') and browser.js('return document.querySelector("#sens-across .game").getAttribute("d")').count(' 1 1 ') == 1, 'more than half way round'
    give(browser, 'rws', 0)
    assert 'full turn' not in browser.text('#sens-across figcaption')
    give(browser, 'keep-zone', None)
    give(browser, 'rws', 4)
    assert browser.text('#sens-line .full') == '4.00', 'the line says where it ends'
    browser.js('document.querySelector("#sens-line").scrollIntoView({block: "center", behavior: "instant"})')
    x, y, width = browser.js('const box = document.querySelector("#sens-line svg").getBoundingClientRect(); return [box.x, box.y, box.width]')
    browser.mouse('Moved', x + 30 + (width - 36) * .15, y + 60)
    browser.wait(lambda: words(browser, 'said').startswith('At 1.5 °/s: 2.00 horizontal, 1.00 vertical.'), f'it reads the line, not "{words(browser, "said")}"')
    browser.mouse('Moved', x + 4, y + 60)
    browser.wait(lambda: words(browser, 'said').startswith('Below 3 °/s'), 'beside the line it says what that is about')
    browser.mouse('Moved', 2, 2)
    browser.click('#sens-reset')


def curve(browser):
    """The stick by how far it is pushed, and right of its edge by how long it is held there."""
    base, first, second = own(browser)['stick']
    told = lambda: words(browser, 'curve-said')
    assert told() == f'Nothing up to 10%, then evenly faster up to 97.7%. Held at the edge, which is from 89% on, it turns at {first}, and after 0.25 s at {second}.', told()
    browser.js('document.querySelector("#sens-curve").scrollIntoView({block: "center", behavior: "instant"})')
    x, y, width = browser.js('const box = document.querySelector("#sens-curve svg").getBoundingClientRect(); return [box.x, box.y, box.width]')
    for at, said in ((.05, r'Pushed 5%: 0 horizontal, 0 vertical\.'), (.5, r'Pushed 50%: (6[78]) horizontal, \1 vertical\.'),
                     (1.1, rf'Held at the edge for 0\.1[23]? s: {first} horizontal, {base} vertical\.'), (1.4, rf'Held at the edge for 0\.5 s: {second} horizontal, {base} vertical\.')):
        browser.mouse('Moved', x + 30 + (width - 36) * at / 1.6, y + 60)
        browser.wait(lambda: re.fullmatch(said, told()), f'it reads "{said}", not "{told()}"')
    browser.mouse('Moved', 2, 2)
    browser.wait(lambda: told().startswith('Nothing'), 'and beside it what it is about')


def store(browser):
    """The way to Aimlabs opens beside the page, which stays as it is."""
    link = browser.js('const {href, target, rel} = document.querySelector("#sensitivity p a"); return [href, target, rel]')
    assert link == ['https://store.steampowered.com/app/714010/Aimlabs/', '_blank', 'noopener'], link


# Before and after the generic layout's first release.
EDGES = (' and DualSense Edge', ', DualSense Edge and Generic controller')


def styles(browser):
    """How a turn becomes a movement in two dimensions, for every controller, by the name that Steam has for it."""
    lines = browser.js('return [...document.querySelectorAll("#sens-styles li")].map(node => node.textContent)')
    assert len(lines) == 2 and lines[0].split(': ')[0] in [f'Player Space on Steam Controller{others}' for others in EDGES] and lines[1].startswith('Yaw + Roll on Steam Deck: '), lines
    told = browser.run("""const {SensitivityPanel} = await import(document.querySelector('script[type=module]').src.replace('start.js', 'sensitivity-panel.js'));
      const list = document.createElement('ul');
      SensitivityPanel.prototype.styles.call({find: () => list}, [['Deck', 'default', 2], ['Deck', 'alternative', 0], ['Edge', 'default', 2], ['Edge', 'alternative', 2]]);
      return [...list.children].map(node => node.textContent.split(':')[0])""")
    assert told == ['Yaw + Roll on Deck (default) and Edge', 'Yaw on Deck (alternative)'], told


def shown(browser):
    """Which page is open: the playground, Sensitivity, or by mistake both or neither."""
    return browser.js('return [".play", "#sensitivity"].filter(name => document.querySelector(name).checkVisibility()).concat(document.title)')


PLAYGROUND, SENSITIVITY = ['.play', 'Layout playground'], ['#sensitivity', 'Sensitivity']


def pages(browser):
    """Each of the two is a page of its own, with an address. The playground lets go and is quiet meanwhile, and is right again after."""
    assert shown(browser) == SENSITIVITY
    browser.click('.pages a')
    browser.wait(lambda: shown(browser) == PLAYGROUND, 'the tab goes to the playground')
    held = lambda: browser.js('return document.querySelectorAll("#stage [data-held]").length')
    x, y = browser.at('control:button_diamond/button_a')
    browser.mouse('Moved', x, y)
    browser.mouse('Pressed', x, y)
    browser.wait(held, 'a button is held')
    browser.js('location.hash = "sensitivity"')
    browser.wait(lambda: shown(browser) == SENSITIVITY, 'the address goes to Sensitivity')
    assert browser.js('return scrollY === 0 && document.activeElement.id === "lesson-row"')
    browser.mouse('Released', x, y)
    browser.size(820, 1100)
    browser.request('POST', f'/session/{browser.session}/back', {})
    browser.wait(lambda: shown(browser) == PLAYGROUND, 'Back goes back')
    browser.wait(lambda: not held(), 'and nothing is held any more')
    assert browser.js('const {width, height} = document.querySelector(".controller").getBoundingClientRect(); return width > 300 && height > 150'), 'the controller fits the window that changed meanwhile'
    browser.size(1440, 900)
    browser.click('.pages a:last-child')
    browser.wait(lambda: shown(browser) == SENSITIVITY, 'Guide returns to the previous topic')
    browser.click('#lesson-row')
    browser.click('#lesson-list [data-topic=sticks] > button')
    browser.click('#guide [data-path=wasd]')
    browser.wait(lambda: browser.js('return document.querySelector("#wasd").checkVisibility()'), 'the example opens')
    browser.js('const lean = document.querySelector("#lean"); lean.value = 60; lean.dispatchEvent(new Event("input"))')
    browser.wait(lambda: browser.text('#result') == 'Modifier + W', 'a gentle lean combines both keys')
    assert browser.js('return document.querySelector(".travel .modifier-zone").hasAttribute("data-on")')
    browser.click('#fast')
    browser.wait(lambda: 'skipped' in browser.text('#result'), 'a quick flick skips the modifier')
    browser.click('#lesson-row')
    browser.click('#guide [data-path=sensitivity]')
    browser.wait(lambda: shown(browser) == SENSITIVITY, 'and so does the tab there')
    # A controller that is used meanwhile brings its own screen, which is there on the way back.
    plug(browser, EDGE)
    does(browser, BUTTON)
    assert shown(browser) == SENSITIVITY, 'it takes nobody away from here'
    browser.wait(lambda: 'DualSense Edge' in browser.text('#layout-choice'), 'the shared header follows the controller')
    browser.click('.pages a')
    up(browser, 'dse default', 'the controller that was used')
    browser.wait(held, 'and what it holds')
    assert browser.js('return document.querySelector(".controller").getBoundingClientRect().width') > 300, 'drawn at its size'
    does(browser)
    pull(browser)
    choose(browser, 'ibex', 'default')
    browser.js('location.hash = "sensitivity"')
    browser.wait(lambda: shown(browser) == SENSITIVITY, 'and on')


def paired(browser):
    """A pairing link starts the page anew, and going to Sensitivity and back keeps the pairing."""
    ready = 'return window.stays === undefined && document.body.classList.contains("ready")'
    link = f'#companion={"a" * 64}&port=9'
    browser.covered()
    browser.js('window.stays = true; location.hash = arguments[0]', link)
    browser.wait(lambda: browser.js(ready), 'a pairing link is a new start')
    current_page(browser, 0)
    browser.js('window.stays = true; location.hash = "sensitivity"')
    browser.wait(lambda: shown(browser) == SENSITIVITY, 'Sensitivity opens beside a pairing')
    current_page(browser, 1)
    browser.click('.pages a')
    browser.wait(lambda: shown(browser) == PLAYGROUND, 'and closes')
    assert browser.js('return window.stays && location.hash') == link, 'with the same pairing, and without a new start'
    current_page(browser, 0)
    browser.covered()
    browser.js('location.hash = ""')
    browser.wait(lambda: browser.js(ready), 'without the link it starts anew, unpaired')
    browser.js('location.hash = "sensitivity"')
    browser.wait(lambda: shown(browser) == SENSITIVITY, 'and on')


def reload_defaults(browser):
    """In-page changes survive navigation. Even a returning visitor starts fresh on reload."""
    browser.click('#sens-reset')
    before = numbers(browser)
    give(browser, 'rws', 3.5)
    browser.click('.pages a')
    choose(browser, 'neptune', 'alternative')
    assert numbers(browser, 'rws') == [3.5]
    choose(browser, 'ibex', 'default')
    browser.js('location.hash = "sensitivity"')
    browser.wait(lambda: shown(browser) == SENSITIVITY, 'back on the page')
    browser.js("""localStorage.setItem('sensitivity', '{"rws":350}');
        localStorage.setItem('download-sensitivity', '{"rws":400}');
        localStorage.setItem('use-custom-sensitivity','true');
        localStorage.setItem('controller-size','60')""")
    browser.reload()
    assert shown(browser) == SENSITIVITY and numbers(browser) == before
    browser.click('#download')
    assert browser.text('#downloads .yours') == 'Using layout defaults.'
    assert browser.js('return Number(document.querySelector("#file-rws").value)') == before[2]
    browser.click('.close-downloads')
    assert browser.js('return document.querySelector("#size").value') == '100'


def fits(browser):
    """Nothing in it is cut off, runs over or lies on something else, in any window."""
    windows = [(1920, 1080), (1440, 900), (1440, 620), (1280, 720), (1100, 900), (760, 900), (320, 460)]
    phones = [UPRIGHT, *SIDEWAYS, (820, 1100), (320, 460)]
    for font, touch, sizes in ((None, False, windows), (None, True, phones), (WIDE, True, phones), (None, False, windows)):
        if font:
            wear(browser, font)
        for size in sizes:
            browser.size(*size, touch)
            wrong = browser.run("""const section = document.querySelector('#sensitivity'), wrong = [], box = node => node.getBoundingClientRect();
              await demoPage.frames(3);
              if (document.documentElement.scrollWidth > innerWidth || innerWidth > args[0]) wrong.push(`the page is ${innerWidth} wide`);
              if (box(section).width < Math.min(280, innerWidth - 30) || box(section).right > innerWidth) wrong.push('the settings must fit beside the Guide contents');
              for (const node of section.querySelectorAll('*')) {
                const {width, x, right} = box(node);
                if (!width) continue;
                if (x < box(section).x - 1 || right > box(section).right + 1) wrong.push(`${node.tagName} ${node.id} sticks out`);
                if (!node.closest('svg') && node.scrollWidth > node.clientWidth + 1 && node.clientWidth) wrong.push(`${node.tagName} ${node.id} is cut off`);
              }
              const all = [...section.querySelectorAll('.graph text')], over = (a, b) => a.right > b.x && b.right > a.x && a.bottom > b.y + 2 && b.bottom > a.y + 2;
              all.forEach((a, i) => all.slice(i + 1).forEach(b => { if (over(box(a), box(b))) wrong.push(`${a.textContent} is on ${b.textContent}`); }));
              return wrong;""", size[0])
            assert not wrong, (font, size, wrong)
    browser.size(1440, 900)


def section(browser):
    browser.js('location.hash = "sensitivity"')
    browser.wait(lambda: shown(browser) == SENSITIVITY, 'the page opens')
    for check in (together, dead, zone, picture, curve, store, styles, pages, paired, reload_defaults, fits):
        check(browser)
    browser.js('location.hash = ""')
    browser.wait(lambda: shown(browser) == PLAYGROUND, 'the playground is back')
    print('PASS: Sensitivity is a page of its own: Aimlabs’ sens, dots, RWS, zone and stick go together, and its pictures, words and limits with them, in windows and on phones', flush=True)
