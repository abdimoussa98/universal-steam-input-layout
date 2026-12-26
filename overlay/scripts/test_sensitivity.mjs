import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {Sensitivity, dotsFor, mixed, sensFor} from '../web/sensitivity.js';
import {places, renamed, rewritten, suffixFrom, written} from '../web/sensitivity-file.js';

const OWN = {rws: 466, dots: 2479, mixer: 200, zone: 300, stick: [150, 200, 250], vertical: [100, 75, 60]};
const own = (chosen = {}) => new Sensitivity(OWN, chosen);
const CONTROLLERS = {ibex: 'ibex_', neptune: '', dse: 'dse_'};
const FILES = Object.entries(CONTROLLERS).flatMap(([controller, prefix]) => ['default', 'alternative'].map(variant =>
  `${controller}/${prefix}single-set-${variant}_hold-gyro_latest`));
const file = name => readFileSync(new URL(`../../${name}`, import.meta.url));
const near = (found, wanted) => assert(Math.abs(found - wanted) < 0.006, `${found}, not ${wanted}`);

test('a sensitivity of Aimlabs is the dots of a full turn, and the other way round', () => {
  assert.deepEqual([1, 0.5, 3].map(sens => Math.round(dotsFor(sens))), [7200, 14400, 2400]);
  assert.deepEqual([2400, 7200, 14400].map(sensFor), [3, 1, 0.5]);
  for (const dots of [1, 700, 2479, 5455, 27058, 32000]) assert.equal(Math.round(dotsFor(sensFor(dots))), dots, String(dots));
});
test('the layout’s own dots are 2.90 in Aimlabs, and 2.90 is the layout’s own dots', () => {
  const sens = own();
  assert.equal(sens.sens, '2.90');
  sens.set('sens', 3);
  assert.deepEqual([sens.dots, sens.sens, sens.stick], [2400, '3', [145, 194, 242]]);
  sens.set('sens', 2.9);
  assert.deepEqual([sens.dots, sens.sens, sens.values], [2479, '2.90', null]);
});
test('it opens with what the layout has, and then there is nothing to write', () => {
  const sens = own();
  assert.deepEqual([sens.rws, sens.dots, sens.zone, sens.stick, sens.keep], [466, 2479, 300, [150, 200, 250], true]);
  assert.equal(sens.values, null);
  for (const [kind, value] of [['rws', 350], ['dots', 5455], ['zone', 130]]) {
    sens.set(kind, value);
    assert.equal(sens.values[kind], value);
    sens.set(kind, OWN[kind]);
    assert.equal(sens.values, null, `${kind} back where it was`);
  }
});
test('the stick goes with the gyro, and only with the dots where it is let go', () => {
  const sens = own({dots: 5455});
  assert.deepEqual(sens.stick, [330, 440, 550]);
  sens.set('rws', 233);
  assert.deepEqual(sens.stick, [165, 220, 275], 'half the RWS is half the stick');
  sens.set('keep', false);
  assert.deepEqual(sens.stick, [330, 440, 550], 'and that no longer counts');
  assert.deepEqual(own({rws: 233, keep: false}).stick, OWN.stick);
  sens.set('keep', true);
  assert.deepEqual([sens.stick, sens.chosen], [[165, 220, 275], {dots: 5455, rws: 233}]);
});
test('a stick value by hand stays when the box is ticked or not, and follows from there', () => {
  const sens = own({rws: 233});
  sens.type(0, 100);
  assert.deepEqual(sens.stick, [100, 100, 125]);
  sens.set('keep', false);
  assert.deepEqual(sens.stick, [100, 200, 250]);
  sens.set('dots', 4958);
  assert.deepEqual(sens.stick, [200, 400, 500]);
});
test('nothing goes past Steam’s own limits, and a stick cut short is said to be', () => {
  const sens = own();
  for (const [kind, low, high] of [['rws', 0, 3000], ['dots', 1, 32000], ['zone', 0, 1500]]) {
    sens.set(kind, -5);
    assert.equal(sens[kind], low);
    sens.set(kind, 1e9);
    assert.equal(sens[kind], high);
  }
  assert.deepEqual([sens.stick, sens.capped], [[10000, 10000, 10000], true]);
  assert.deepEqual([own({rws: 0}).stick, own({rws: 0}).capped, own().capped], [[10, 10, 10], true, false]);
});
test('the zone: how strong the gyro is at each speed, and what goes with an RWS', () => {
  for (const [speed, across, up] of [[0, 0, 0], [0.5, 0.78, 0.39], [1, 1.55, 0.78], [1.5, 2.33, 1.17], [2, 3.11, 1.55], [2.5, 3.88, 1.94], [3, 4.66, 2.33], [40, 4.66, 2.33]]) {
    const at = own().at(speed * 100);
    near(at[0] / 100, across);
    near(at[1] / 100, up);
  }
  assert.deepEqual(own({zone: 0}).at(1), [466, 233], 'no zone is full strength at once');
  assert.deepEqual([200, 466, 800].map(rws => own({rws}).suggested), [130, 300, 520]);
  assert.deepEqual([0, 200, 400, 600, 800].map(mixed), [[1, 0], [1, 0.5], [1, 1], [0.5, 1], [0, 1]]);
});

const CHOICES = [{dots: 5455}, {rws: 350}, {zone: 130}, {rws: 350, dots: 1234, zone: 0, keep: false}, {stick: [null, 1, null]}];
test('in all six files only the chosen values and the title change', () => {
  for (const name of FILES) {
    const text = file(`${name}.vdf`).toString(), before = places(text);
    const [rws, dots, zone, ...stick] = [before.rws, before.dots, before.zone, ...before.stick].map(place => Number(place.value));
    for (const choice of CHOICES) {
      const values = {...new Sensitivity({...OWN, rws, dots, zone, stick}, structuredClone(choice)).values, suffix: 'my aim'}, next = written(text, values), after = places(next);
      assert.deepEqual([after.rws, after.dots, after.zone, ...after.stick].map(place => Number(place.value)), [values.rws, values.dots, values.zone, ...values.stick]);
      assert.equal(after.title.value, `${before.title.value}${values.named.map(([name, value]) => ` :: ${name} ${value}`).join('')} :: my aim`);
      const [old, now] = [text, next].map(all => all.split('\n')), changed = [before.title, before.rws, before.dots, before.zone, ...before.stick];
      const lines = new Set(changed.map(place => text.slice(0, place.at[0]).split('\n').length - 1));
      assert.equal(old.length, now.length);
      for (const [i, line] of old.entries()) if (line !== now[i]) assert(lines.has(i), `${name}, line ${i + 1}: ${line} → ${now[i]}`);
    }
  }
});
test('the bytes are the text, and the name says what is in it, and then the suffix', () => {
  const bytes = file(`${FILES[0]}.vdf`), values = {...own({rws: 350}).values, suffix: 'my aim'};
  assert.equal(Buffer.from(rewritten(bytes, values)).toString(), written(bytes.toString(), values));
  const name = values => renamed('ibex_single-set-default_hold-gyro_1.6.vdf', values);
  assert.equal(name(values), 'ibex_single-set-default_hold-gyro_1.6_rws-3.50_dots-2479_my-aim.vdf');
  for (const suffix of ['', undefined]) {
    assert.equal(name({...values, suffix}), 'ibex_single-set-default_hold-gyro_1.6_rws-3.50_dots-2479.vdf', 'it can be left out');
    assert(places(written(bytes.toString(), {...values, suffix})).title.value.endsWith(' :: rws 3.50 :: dots 2479'));
  }
  assert.equal(name(own({zone: 130}).values), 'ibex_single-set-default_hold-gyro_1.6_rws-4.66_dots-2479_zone-1.3.vdf');
  assert.equal(name(own({dots: 5455, keep: false}).values), 'ibex_single-set-default_hold-gyro_1.6_rws-4.66_dots-5455_stick-330-440-550.vdf');
  assert.throws(() => rewritten(new Uint8Array([0xff, 0xfe, 0x22]), values), 'what is no text is left alone');
});
test('a suffix keeps only what a title and a file name can both have', () => {
  for (const [typed, suffix] of [['my aim', 'my aim'], ['  Rocket   League ', 'Rocket League'], ['v1.2_low-sens', 'v1.2_low-sens'], ['a" "b\\c\n{d}', 'a b c d'],
    ['../../x:y*?', 'x y'], ['...', ''], [' :: ', ''], ['', ''], ['🎮', ''], ['Zie\u0301l 狙い', 'Zi\u00e9l 狙い'], ['हिन्दी', 'हिन्दी'], ['cost $& 5', 'cost 5']]) {
    assert.equal(suffixFrom(typed), suffix, typed);
    assert.equal(suffixFrom(suffix), suffix, 'and it stays so');
  }
});
test('a file that keeps them somewhere else is not written to, and it says what is missing', () => {
  const text = file(`${FILES[0]}.vdf`).toString(), values = {...own({rws: 350}).values, suffix: 'my aim'};
  for (const [change, says] of [
    [all => all.replace('"gyro_natural_sensitivity"', '"gyro_sensitivity"'), /no gyro_natural_sensitivity in Base/],
    [all => all.replace(/("flickstick_rotation_sensitivity"\s*"2479")/, '$1\n$1'), /more than one flickstick_rotation_sensitivity in Base/],
    [all => all.replace('"Turning Ramp Up 1"', '"Turning"'), /no layer called Turning Ramp Up 1/],
    [all => all.replace(/("gyro_natural_sensitivity"\s*)"466"/, '$1"fast"'), /no number/],
    [all => all.replace('"action_layers"', '"action_layers" "" "other"'), /its action_layers is empty/],
    [all => all.slice(0, -20), /not a whole file/],
    [all => `${all}}`, /not a whole file/],
    [all => `{${all}`, /not a whole file/],
    [() => '', /no controller_mappings/],
  ]) {
    const broken = change(text);
    assert.notEqual(broken, text);
    assert.throws(() => written(broken, values), says);
  }
});
