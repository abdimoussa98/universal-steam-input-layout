"""The sensitivity section: its numbers go together, its pictures follow them, and it says where Steam has them."""
from browser_labels import choose
from browser_look import SIDEWAYS, WIDE, wear
from browser_phone import UPRIGHT

FIELDS = ('sens', 'dots', 'rws', 'zone', 'stick-0', 'stick-1', 'stick-2')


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
    """A game's sens and the dots are one number, the stick goes with the gyro, and Reset brings the layout's own back."""
    aim = own(browser)
    opened = [aim['dots'], aim['rws'] / 100, aim['zone'] / 100, *aim['stick']]
    assert numbers(browser, *FIELDS[1:]) == opened, ('it opens with what the layout has', opened)
    assert browser.js('return document.querySelector("#sens-reset").disabled'), 'nothing to reset'
    give(browser, 'game', 'cs2', 'change')
    assert numbers(browser, *FIELDS[1:]) == opened, 'another game is the same until its sens is another'
    give(browser, 'sens', 3)
    turn = 5455 / aim['dots']
    assert numbers(browser, 'dots', 'stick-0', 'stick-1', 'stick-2') == [5455, *(round(v * turn) for v in aim['stick'])], numbers(browser)
    give(browser, 'sens', '')
    give(browser, 'sens', 0)
    assert numbers(browser, 'dots') == [5455], 'a field that is empty, or none at all, changes nothing'
    leave(browser)
    assert numbers(browser, 'sens') == [3], 'and says again what counts'
    assert words(browser, 'at-dots') == '5455' and words(browser, 'at-stick-1').endswith('1.33× Base'), 'the steps for Steam have the same numbers'
    assert f'{turn * 1:.2f}'.rstrip('0') + '×' in words(browser, 'cursor-note'), words(browser, 'cursor-note')
    give(browser, 'dots', 32000)
    assert 'Steam stops at 32,000' in words(browser, 'dots-note')
    give(browser, 'game', 'other', 'change')
    assert browser.js('return document.querySelector("#sens-sens").parentNode.hidden'), 'a game it does not know has only dots'
    give(browser, 'dots', aim['dots'])
    give(browser, 'rws', aim['rws'] / 200)
    assert numbers(browser, 'stick-0') == [round(aim['stick'][0] / 2)], 'half the RWS, half the stick'
    give(browser, 'keep', None)
    assert numbers(browser, 'stick-0') == [aim['stick'][0]], 'let go, it goes with the dots alone'
    give(browser, 'stick-0', 9)
    leave(browser)
    assert numbers(browser, 'stick-0') == [10], 'and by hand no lower than Steam goes'
    give(browser, 'stick-0', 60)
    leave(browser)
    give(browser, 'keep', None)
    assert numbers(browser, 'stick-0') == [60], 'and what was typed stays when the stick goes with the RWS again'
    browser.click('#sens-reset')
    assert numbers(browser, *FIELDS[1:]) == opened and browser.js('return document.querySelector("#sens-keep").checked'), 'all of it is the layout’s own again'


def zone(browser):
    """The zone stays where it is until it is moved. The page only says which one goes with an RWS."""
    aim = own(browser)
    shown = lambda name: browser.js('return !document.getElementById(`sens-${arguments[0]}`).hidden', name)
    assert not shown('suggest') and not shown('capped')
    give(browser, 'rws', 2)
    good = round(aim['zone'] * 200 / aim['rws'] / 10) / 10
    assert numbers(browser, 'zone') == [aim['zone'] / 100] and f'{good:g} °/s' in words(browser, 'suggest'), words(browser, 'suggest')
    browser.click('#sens-suggest')
    assert numbers(browser, 'zone') == [good] and not shown('suggest')
    steps = browser.js('return [...document.querySelectorAll("#sens-steps tr")].map(row => [...row.querySelectorAll("td")].map(cell => cell.textContent))')
    assert steps[1][2] == '1.00' and steps[1][5] == '2.00' and steps[2][5] == '1.00' and steps[0][5].endswith('+'), ('half way up is half of it', steps)
    line = lambda name: browser.js('return document.querySelector(`#sens-line .${arguments[0]}`).getAttribute("d")', name)
    cursor, before = line('of-cursor'), line('of-aim')
    give(browser, 'zone-slide', 0)
    assert numbers(browser, 'zone') == [0] and 'full strength at any speed' in words(browser, 'said') and line('of-aim') != before
    give(browser, 'zone-slide', 600)
    assert numbers(browser, 'zone') == [9]
    give(browser, 'zone', 3)
    assert line('of-cursor') == cursor and f"always {aim['cursor'] / 100:g} °/s" in words(browser, 'cursor-key'), 'the one of Cursor Gyro never moves'
    give(browser, 'rws-slide', 1000)
    give(browser, 'dots', 32000)
    assert numbers(browser, 'rws') == [30] and shown('capped'), 'a stick that Steam cuts short is said to be'
    browser.click('#sens-reset')


def picture(browser):
    """What the dials show, and what the line says of the place under the pointer."""
    rws = own(browser)['rws'] / 100
    assert f'the game {rws * 10:g}°' in browser.text('#sens-across figcaption') and f'the game {rws * 5:g}°' in browser.text('#sens-up figcaption')
    give(browser, 'rws', 30)
    assert 'the game 300°' in browser.text('#sens-across figcaption') and browser.js('return document.querySelector("#sens-across .game").getAttribute("d")').count(' 1 1 ') == 1, 'more than half way round'
    give(browser, 'rws', 0)
    assert 'full turn' not in browser.text('#sens-across figcaption')
    give(browser, 'rws', 4)
    assert browser.text('#sens-line .full') == '4.00', 'the line says where it ends'
    browser.js('document.querySelector("#sens-line").scrollIntoView({block: "center", behavior: "instant"})')
    x, y, width = browser.js('const box = document.querySelector("#sens-line svg").getBoundingClientRect(); return [box.x, box.y, box.width]')
    browser.mouse('Moved', x + 30 + (width - 36) * .15, y + 60)
    browser.wait(lambda: words(browser, 'said').startswith('At 1.5 °/s: 2.00 sideways, 1.00 up and down. Cursor Gyro 0.80'), f'it reads the line, not "{words(browser, "said")}"')
    browser.mouse('Moved', x + 4, y + 60)
    browser.wait(lambda: words(browser, 'said').startswith('Below 3 °/s'), 'beside the line it says what that is about')
    browser.mouse('Moved', 2, 2)
    browser.click('#sens-reset')


def kept(browser):
    """What was chosen is there on the next visit and on every controller, and the header's button goes to it."""
    give(browser, 'rws', 3.5)
    browser.reload()
    assert numbers(browser, 'rws') == [3.5]
    choose(browser, 'neptune', 'alternative')
    assert numbers(browser, 'rws') == [3.5]
    browser.js('scrollTo(0, 0)')
    browser.click('#aim')
    browser.wait(lambda: browser.js('return Math.abs(document.querySelector("#sensitivity").getBoundingClientRect().y) < 40 && document.activeElement.id === "sensitivity"'), 'the section comes into view')
    browser.run('let y; do { y = scrollY; await demoPage.frames(6); } while (scrollY !== y)')   # It glides there.
    browser.click('#sens-reset')
    choose(browser, 'ibex', 'default')


def fits(browser):
    """Nothing in it is cut off, runs over or lies on something else, in any window, and it starts where the playground ends."""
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
              const main = document.querySelector('main'), above = box(main).top + main.scrollHeight;
              if (box(section).top < above - 1) wrong.push(`it starts ${above - box(section).top} px too high`);
              for (const node of section.querySelectorAll('*')) {
                const {width, x, right} = box(node);
                if (!width) continue;
                if (x < box(section).x - 1 || right > box(section).right + 1) wrong.push(`${node.tagName} ${node.id} sticks out`);
                if (!node.closest('svg') && node.scrollWidth > node.clientWidth + 1 && node.clientWidth) wrong.push(`${node.tagName} ${node.id} is cut off`);
              }
              const all = [...section.querySelectorAll('#sens-line text')], over = (a, b) => a.right > b.x && b.right > a.x && a.bottom > b.y + 2 && b.bottom > a.y + 2;
              all.forEach((a, i) => all.slice(i + 1).forEach(b => { if (over(box(a), box(b))) wrong.push(`${a.textContent} is on ${b.textContent}`); }));
              return wrong;""", size[0])
            assert not wrong, (font, size, wrong)
    browser.size(1440, 900)


def section(browser):
    for check in (together, zone, picture, kept, fits):
        check(browser)
    print('PASS: a sensitivity is chosen by game, dots, RWS, zone and stick, and its pictures, words and limits go with it, in windows and on phones', flush=True)
