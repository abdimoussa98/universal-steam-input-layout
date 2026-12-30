"""What a quick tap does to the words and lines on the drawing, read on every frame by the browser's own clock."""
from browser_labels import choose, shown
from browser_page import fresh, mode
from browser_ways import pointers

# A word that is new may come up slowly, and one that no longer holds may stand back slowly. What none of them may do is go
# down as it arrives, or go away and come back the same, unless its button said something else in between. The line round a pad says how long a second tap counts: it starts
# once, full, when the thumb has left, and only gets shorter.
WATCH = '''
  const [target, scale] = args, {find, at, point, frames} = demoPage, wrong = new Set();
  find('#reset').click(); demoPage.speed(scale); await frames(12);
  const words = [...document.querySelectorAll('.controller .legend')], pads = [...document.querySelectorAll('.surface[data-pad]')];
  const where = node => { const on = node.closest('[data-control],[data-stick],[data-pad],[data-map]'); return demoPage.owner(on) + (node.matches('.felt') ? ' felt' : ''); };
  const seen = words.map(node => ({text: node.textContent, light: +getComputedStyle(node).opacity, since: -Infinity, gone: null})), lines = pads.map(() => ({left: 0, runs: 0}));
  let thumb = false, most = 0, news = 0;
  const look = now => {
    const changed = words.map((node, i) => node.textContent && node.textContent !== seen[i].text ? node.closest('[data-control]') : null).filter(Boolean);
    words.forEach((node, i) => {
      const was = seen[i], text = node.textContent, light = +getComputedStyle(node).opacity;
      if (text !== was.text) {
        if (!text) was.gone = changed.includes(node.closest('[data-control]')) ? null : {text: was.text, now};
        else if (was.gone?.text === text && now - was.gone.now < 400 * scale) wrong.add(`${where(node)}: "${text}" went away and came back`);
        news++;
        Object.assign(was, {text, since: now, light: 0});
      }
      if (text && now - was.since < 140 && light < was.light - .3) wrong.add(`${where(node)}: "${text}" fades as it arrives`);
      was.light = Math.max(was.light, light);
    });
    pads.forEach((pad, i) => {
      const left = parseFloat(pad.querySelector(':scope > .timer').getAttribute('stroke-dasharray')) || 0, was = lines[i];
      if (left > was.left + .01) was.runs++;
      if (left && thumb && where(pad) === target) wrong.add(`${where(pad)}: its line runs under the thumb`);
      if (was.runs > 1) wrong.add(`${where(pad)}: its line starts again`);
      most = Math.max(most, left);
      was.left = left;
    });
  };
  const stay = async ms => { const until = performance.now() + ms; for (;;) { const now = await new Promise(requestAnimationFrame); look(now); if (now > until) return; } };
  point('pointerdown', at(target)); thumb = true; await stay(70 * scale);
  point('pointerup', at(target)); thumb = false; await stay(500 * scale + 250);
  return {wrong: [...wrong], most, news};
'''


def tapping(browser):
    """Each pad, stick and bumper, tapped once, on each controller."""
    count, news, lines = 0, 0, 0
    browser.size(1440, 900)
    for controller in shown(browser):
        choose(browser, controller, 'default')
        for pointer in pointers(browser):
            mode(browser, pointer)
            fresh(browser)
            targets = browser.js("return [...document.querySelectorAll('.surface[data-pad],.stick')].map(node => node.dataset.pad ? `pad:${node.dataset.pad}` : `stick:${node.dataset.stick}`)")
            for target in (*targets, 'control:switch/left_bumper', 'control:right_trigger/edge', 'control:button_diamond/button_a'):
                for scale in (1, 4):
                    found = browser.run(WATCH, target, scale)
                    assert not found['wrong'], f"{controller}, {pointer}, a tap on {target} at 1/{scale}: {found['wrong']}"
                    count, news, lines = count + 1, news + found['news'], lines + (found['most'] > .5)
    assert news and lines, 'some taps change words, and on a pad some run a line'
    choose(browser, 'ibex', 'default')
    print(f'PASS: after each of {count} quick taps no word blinks and no line runs twice', flush=True)
