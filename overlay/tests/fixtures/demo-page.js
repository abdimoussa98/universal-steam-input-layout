// Browser-test reader of the page: what a person sees on it, and where. It knows the drawing's ids and nothing about
// how labels are made, and it hands the layout no input except pointer events at a point on the screen.
(() => {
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
  const face = node => node.querySelector(':scope > .face, :scope > .well');
  const near = n => Math.round(n * 100) / 100;
  const onScreen = (node, x, y) => {
    const point = new DOMPoint(x, y).matrixTransform(node.getScreenCTM());
    return [near(point.x), near(point.y)];
  };
  /** The point of a target at x and y, from -1 to 1 of its half size. Sticks and pads are turned with the drawing, and
   *  a button is pressed on its word: part of a shoulder is behind the shell. */
  const at = (target, x = 0, y = 0) => {
    const node = find(target);
    if (node.matches('[data-stick],[data-pad],[data-map]')) {
      const box = face(node).getBBox();
      return onScreen(node, x * box.width / 2, y * box.height / 2);
    }
    const word = node.matches('[data-control]') && node.querySelector('.tap');
    if (word) return onScreen(word, Number(word.getAttribute('x')), Number(word.getAttribute('y')));
    const box = node.getBoundingClientRect();
    return [near(box.x + box.width / 2 * (1 + x)), near(box.y + box.height / 2 * (1 + y))];
  };
  const shown = node => node.textContent.trim() && node.checkVisibility({opacityProperty: true, visibilityProperty: true});
  /** Every word on the drawing, whose it is, and where it stands on it, from -1 to 1. */
  const words = () => {
    const svg = document.querySelector('.controller');
    return [...svg.querySelectorAll('text')].filter(node => !node.closest('.flights') && shown(node)).map(node => {
      const owner = node.closest('[data-control],[data-stick],[data-pad],[data-map]');
      const box = node.getBoundingClientRect(), [cx, cy] = [box.x + box.width / 2, box.y + box.height / 2];
      const word = {text: node.textContent, box: [box.x, box.y, box.width, box.height].map(near), owner: null, at: null,
        size: near(parseFloat(getComputedStyle(node).fontSize) * svg.getScreenCTM().a), kind: node.getAttribute('class')};
      if (!owner) return word;
      const {control, stick, pad, map} = owner.dataset;
      word.owner = control ? `control:${control}` : stick ? `stick:${stick}` : pad ? `pad:${pad}` : `map:${map}`;
      const shape = face(owner).getBBox(), point = new DOMPoint(cx, cy).matrixTransform(owner.getScreenCTM().inverse());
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
  /** Do a gesture on the drawn controller by the layout's clock: a right-click takes hold and another lets go. */
  const gesture = async moves => {
    for (const [wait, control, down] of moves) {
      demoClock.advance(wait);
      await frames(2);
      if (!control) continue;
      const held = find(`control:${control}`).hasAttribute('data-held');
      if (held === down) throw new Error(`${control} is ${held ? 'already' : 'not'} held`);
      find(`control:${control}`).scrollIntoView({block: 'nearest', inline: 'nearest'});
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
  window.demoPage = {find, at, words, frames, point, press, gesture, settle, speed, engine};
})();
