// Browser-test reader of the page: what a person sees on it, and where. It knows the drawing's ids and nothing about
// how labels are made, and it hands the layout no input except pointer events at a point on the screen.
(() => {
  // What went wrong on the page, for the end of a part. It outlives a reload.
  const fault = what => { sessionStorage.demoFaults = `${sessionStorage.demoFaults ?? ''}${what?.stack ?? what}\n`; };
  addEventListener('error', event => fault(event.error ?? event.message));
  addEventListener('unhandledrejection', event => fault(event.reason));
  const selectors = {
    control: name => `[data-control="${name}"]`, stick: name => `[data-stick="${name}"]`, pad: name => `[data-pad="${name}"]`,
    map: name => `[data-map="${name}"]`, layer: name => `[data-goal="${name}"]`, key: name => `[data-key="${name}"]`,
  };
  const find = target => {
    const [, kind, name] = /^(\w+):(.+)$/.exec(target) ?? [];
    const node = document.querySelector(selectors[kind]?.(name) ?? target);
    if (!node) throw new Error(`Nothing on the page is ${target}`);
    return node;
  };
  const parts = '[data-control],[data-stick],[data-pad],[data-map]';
  /** Whose a node is, as `find` would be asked for it: `map` is the keys on a pad. */
  const owner = node => {
    const [[kind, name]] = Object.entries(node?.closest(parts)?.dataset ?? {}).filter(([kind]) => kind in selectors).concat([[]]);
    if (node?.closest(".pad-keys")) return `map:${name}`;
    return kind ? `${kind}:${name}` : null;
  };
  /** The shape a node's words stand on. The keys on a pad stand on the pad. */
  const face = node => node.closest('[data-control],[data-stick],[data-pad]')?.querySelector(':scope > .face, :scope > .well');
  const near = n => Math.round(n * 100) / 100;
  const onScreen = (node, x, y) => {
    const point = new DOMPoint(x, y).matrixTransform(node.getScreenCTM());
    return [near(point.x), near(point.y)];
  };
  /** The point of a target at x and y, from -1 to 1 of its half size. Sticks and pads are turned with the drawing, a
   *  button is pressed on its word, since part of a shoulder is behind the shell, and of a pad's keys it is the one there. */
  const at = (target, x = 0, y = 0) => {
    const node = find(target);
    if (node.matches('[data-map]')) return at(`[data-map="${node.dataset.map}"] [data-way="${y < 0 ? 0 : x > 0 ? 1 : y > 0 ? 2 : x < 0 ? 3 : 4}"]`);
    if (node.matches('[data-stick],[data-pad]')) {
      const box = face(node).getBBox();
      return onScreen(node, x * box.width / 2, y * box.height / 2);
    }
    const word = node.matches('[data-control]') && node.querySelector('.tap');
    if (word) return onScreen(word, Number(word.getAttribute('x')), Number(word.getAttribute('y')));
    const box = node.getBoundingClientRect();
    return [near(box.x + box.width / 2 * (1 + x)), near(box.y + box.height / 2 * (1 + y))];
  };
  /** Where the letters of a word that goes round a ring stand. */
  const round = node => Array.from({length: node.getNumberOfChars()}, (_, i) => node.getEndPositionOfChar(i)).map(({x, y}) => {
    const middle = 1 + .36 * parseFloat(node.getAttribute('font-size')) / Math.hypot(x, y);
    return onScreen(node, x * middle, y * middle);
  });
  const shown = node => node.textContent.trim() && node.checkVisibility({opacityProperty: true, visibilityProperty: true});
  /** Every word on the drawing, whose it is, and where it stands on it, from -1 to 1. */
  const words = () => {
    const svg = document.querySelector('.controller');
    return [...svg.querySelectorAll('text')].filter(node => !node.closest('.flights') && shown(node)).map(node => {
      const box = node.getBoundingClientRect(), {x, y, width, height} = node.getBBox(), [cx, cy] = [box.x + box.width / 2, box.y + box.height / 2];
      const word = {text: node.textContent, box: [box.x, box.y, box.width, box.height].map(near), owner: owner(node), at: null,
        // Its corners as it stands, tilted with its pad, by the height of its letters rather than its line.
        corners: node.matches('.bow') ? round(node) : [[1, .22], [width - 1, .22], [1, .78], [width - 1, .78], [width / 2, .5]].map(([dx, share]) => onScreen(node, x + dx, y + share * height)),
        size: near(parseFloat(getComputedStyle(node).fontSize) * svg.getScreenCTM().a), kind: node.getAttribute('class')};
      if (!word.owner) return word;
      const own = face(node), shape = own.getBBox(), point = new DOMPoint(cx, cy).matrixTransform(own.getScreenCTM().inverse());
      word.at = [(point.x - shape.x - shape.width / 2) / shape.width * 2, (point.y - shape.y - shape.height / 2) / shape.height * 2].map(near);
      return word;
    });
  };
  const frames = n => new Promise(done => {
    const next = left => requestAnimationFrame(() => left > 1 ? next(left - 1) : done());
    next(n);
  });
  const buttons = {0: 1, 2: 2};
  /** One pointer event at a point, given to whatever is on top there. */
  const point = (type, [x, y], button = 0, more = {}) => {
    const node = more.target ?? document.elementFromPoint(x, y);
    if (!node) throw new Error(`Nothing at ${x}, ${y}`);
    node.dispatchEvent(new PointerEvent(type, {bubbles: true, cancelable: true, composed: true, clientX: x, clientY: y, button,
      buttons: type === 'pointerup' ? 0 : buttons[button], pointerType: 'mouse', pointerId: 1, isPrimary: true, ...more}));
    return node;
  };
  const press = async (target, x, y, button) => {
    const place = Array.isArray(target) ? target : at(target, x, y);
    point('pointerdown', place, button);
    await frames(1);
    point('pointerup', place, button);
    await frames(1);
  };
  /** Say what the pointer is for: to `click` or to `touch`. */
  const mode = async pointer => {
    find(`[data-pointer=${pointer}]`).click();
    await frames(1);
  };
  /** Slide a finger over a pad, from a little before its middle outwards. `held` runs while it is still down. */
  const swipe = async (target, [dx, dy], held = () => {}) => {
    point('pointerdown', at(target, -dx * .3, -dy * .3));
    for (const far of [0, .3, .6]) {
      await settle(20);
      point('pointermove', at(target, dx * far, dy * far), 0, {target: find(target)});
    }
    await frames(2);
    const seen = held();
    point('pointerup', at(target, dx * .6, dy * .6), 0, {target: find(target)});
    await frames(2);
    return seen;
  };
  /** Do a gesture on the drawn controller by the layout's clock: a right-click takes hold and another lets go. */
  const gesture = async moves => {
    for (const [wait, control, down] of moves) {
      demoClock.advance(wait);
      await frames(2);
      if (!control) continue;
      const held = find(`control:${control}`).hasAttribute('data-held');
      if (held === down) throw new Error(`${control} is ${held ? 'already' : 'not'} held`);
      find(`control:${control}`).scrollIntoView({block: 'nearest'});
      point('pointerdown', at(`control:${control}`), 2);
    }
  };
  const settle = async ms => {
    demoClock.advance(ms);
    await frames(2);
  };
  /** Move the speed slider to so many times slower than life. */
  const speed = scale => {
    const slider = find('#speed');
    slider.value = slider.max - Math.log2(scale);
    slider.dispatchEvent(new Event('input', {bubbles: true}));
  };
  const engine = () => JSON.parse(keybindApp.diagnostic_snapshot());
  // Start the next sample with the test's chosen pointer and speed after a full UI reset.
  const restart = (scale = 1) => {
    const pointer = document.querySelector('#pointer [aria-pressed=true]');
    find('#reset').click();
    pointer?.click();
    speed(scale);
  };
  window.demoPage = {find, at, owner, face, words, frames, point, press, mode, swipe, gesture, settle, speed, engine, restart};
})();
