import test from 'node:test';
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
import {Sensitivity, dotsFor, mixed, sensFor} from '../web/sensitivity.js';
import {places, renamed, rewritten, written} from '../web/sensitivity-file.js';

const OWN = {rws: 466, dots: 2479, mixer: 200, zone: 300, stick: [150, 200, 250], vertical: [100, 75, 60], after: 250, reach: [3280, 32000, 29031]};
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
  assert.deepEqual([sens.rws, sens.dots, sens.zone, sens.stick, sens.keep, sens.keepZone], [466, 2479, 300, [150, 200, 250], true, true]);
  assert.equal(sens.values, null);
  for (const [kind, value, back] of [['rws', 350, 466], ['dots', 5455, 2479], ['zone', 130, 300], ['stick', 90, 150]]) {
    sens.set(kind, value);
    assert.equal([sens.values[kind]].flat()[0], value);
    sens.set(kind, back);
    assert.deepEqual([sens.values, sens.chosen], [null, {}], `${kind} back where it was`);
  }
});
test('the zone goes with the RWS, so that a small movement feels the same, and stays where it is let go', () => {
  for (const [rws, zone] of [[200, 130], [350, 230], [466, 300], [800, 520], [3000, 1500]]) assert.equal(own({rws}).zone, zone, String(rws));
  const slow = rws => own({rws}).at(100)[0];
  for (const rws of [300, 800, 1600]) assert(Math.abs(slow(rws) / slow(466) - 1) < 0.02, String(rws));
  assert.equal(own({dots: 5455}).zone, 300, 'the dots have nothing to do with it');
  const sens = own({rws: 932});
  assert.equal(sens.zone, 600);
  sens.set('keepZone', false);
  assert.deepEqual([sens.zone, sens.values.named.at(-1)], [300, ['zone', '3']]);
  sens.set('zone', 200);
  assert.equal(sens.rws, 932, 'let go, it moves alone');
  sens.set('keepZone', true);
  assert.equal(sens.zone, 200, 'one by hand stays as the box is ticked');
  sens.set('rws', 466);
  assert.equal(sens.zone, 100, 'and goes with the RWS from there');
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
test('one number moves all three speeds of the stick by as much, and stays when the box is ticked or not', () => {
  const sens = own({rws: 233, keep: false});
  sens.set('stick', 180);
  sens.set('keep', true);
  assert.deepEqual(sens.stick, [180, 240, 300]);
  sens.set('keep', false);
  assert.deepEqual(sens.stick, [180, 240, 300]);
  sens.set('dots', 4958);
  assert.deepEqual(sens.stick, [360, 480, 600]);
  sens.set('stick', 60);
  assert.deepEqual([sens.stick, sens.rws], [[60, 80, 100], 233]);
});
test('all that is tied moves by as much, whichever of them is moved, and ends where it began', () => {
  const all = sens => [sens.rws, sens.zone, sens.stick[0]];
  for (const [kind, value] of [['rws', 932], ['zone', 600], ['stick', 300]]) {
    const sens = own();
    sens.set(kind, value);
    assert.deepEqual([all(sens), sens.values.named.length], [[932, 600, 300], 2], kind);
    for (const other of [1e9, 0, 10, value / 2]) sens.set(kind, other);
    assert.deepEqual([all(sens), sens.chosen], [[466, 300, 150], {}], `${kind} there and back`);
  }
  const loose = own({keep: false});
  loose.set('zone', 600);
  assert.deepEqual(all(loose), [932, 600, 150], 'a stick that is let go stays');
  loose.set('stick', 90);
  assert.deepEqual(all(loose), [932, 600, 90], 'and moves nothing else');
  const sped = own({dots: 4958});
  sped.set('stick', 600);
  assert.deepEqual([all(sped), sped.dots], [[932, 600, 600], 4958], 'the dots stay as they are');
});
test('no zone turns only the zone off, and the ratio from before comes back with it', () => {
  const sens = own({slow: 200});
  sens.set('zone', 0);
  assert.deepEqual([sens.zone, sens.rws, sens.stick[0], sens.values.named.at(-1)], [0, 466, 150, ['zone', '0']]);
  sens.set('rws', 932);
  sens.set('keepZone', false);
  sens.set('keepZone', true);
  assert.equal(sens.zone, 0, 'and it stays off');
  sens.set('zone', 200);
  assert.deepEqual([sens.zone, sens.rws], [200, 466]);
});
test('the dead zones are typed in percent, stay apart, and shape the curve', () => {
  const sens = own();
  assert.deepEqual(sens.zones, {inner: 10, outer: 97.7});
  for (const kind of ['inner', 'outer']) sens.set(kind, sens.zones[kind]);
  assert.deepEqual([sens.chosen, sens.values], [{}, null], 'the layout’s own, typed, is the layout’s own');
  sens.set('inner', 20);
  assert.deepEqual([sens.values.inner, sens.values.outer, sens.values.named.at(-1)], [6553, 32000, ['deadzone', '20-97.7']]);
  sens.set('outer', 60);
  assert.deepEqual([0.2, 0.4, 0.6, 1].map(share => Math.round(sens.pushed(share)[0])), [0, 75, 150, 150]);
  sens.set('inner', 99);
  assert.deepEqual(sens.zones, {inner: 55, outer: 60});
  sens.set('outer', 1);
  assert.deepEqual(sens.zones, {inner: 55, outer: 60});
  for (const [kind, value, kept] of [['outer', 200, 100], ['inner', 99, 80], ['inner', -5, 0], ['outer', 1, 20]]) {
    sens.set(kind, value);
    assert.equal(sens.zones[kind], kept);
  }
  near(sens.pushed(0.1)[0], 75, 'none at all rises from the start');
});
test('the stick rises evenly from its dead zone, and held at its edge it turns faster, and then faster still', () => {
  const sens = own();
  assert.deepEqual([0, 0.1, 0.3, 0.5, 0.98, 1].map(share => Math.round(sens.pushed(share)[0])), [0, 0, 34, 68, 150, 150]);
  assert.deepEqual([0, 249, 250, 9e3].map(ms => sens.held(ms)), [[200, 150], [200, 150], [250, 150], [250, 150]], 'and vertically it is the same throughout');
  assert.deepEqual([own({dots: 4958}).pushed(1), own({dots: 4958}).held(300)], [[300, 300], [500, 300]]);
});
test('what an earlier visit kept is there as it was', () => {
  assert.deepEqual([own({rws: 233, zone: 130}).zone, own({rws: 233, keepZone: false}).zone], [130, 300]);
  assert.deepEqual(own({rws: 233, stick: [200, null, 90]}).stick, [100, 133, 167], 'the ramps go with Base now');
  assert.deepEqual(own({stick: [null, 90, null]}).stick, OWN.stick);
});
test('nothing goes past Steam’s own limits, and a stick cut short is said to be', () => {
  const sens = own();
  for (const [kind, low, high] of [['dots', 1, 32000], ['zone', 0, 1500], ['rws', 0, 3000]]) {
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
  assert.deepEqual([0, 200, 400, 600, 800].map(mixed), [[1, 0], [1, 0.5], [1, 1], [0.5, 1], [0, 1]]);
});

const CHOICES = [{dots: 5455}, {rws: 350}, {zone: 130}, {rws: 350, dots: 1234, zone: 0, keep: false}, {base: 61}, {base: 11}, {inner: 5000}, {rws: 350, inner: 0, outer: 30000}];
test('in all six files only the chosen values and the title change', () => {
  for (const name of FILES) {
    const text = file(`${name}.vdf`).toString(), before = places(text);
    const [rws, dots, zone, ...stick] = [before.rws, before.dots, before.zone, ...before.stick].map(place => Number(place.value));
    for (const choice of CHOICES) {
      const values = new Sensitivity({...OWN, rws, dots, zone, stick}, structuredClone(choice)).values, next = written(text, values), after = places(next);
      assert.deepEqual([after.rws, after.dots, after.zone, after.inner, after.outer, ...after.stick].map(place => Number(place.value)), [values.rws, values.dots, values.zone, values.inner, values.outer, ...values.stick]);
      assert.equal(after.title.value, `${before.title.value}${values.named.map(([name, value]) => ` :: ${name} ${value}`).join('')}`);
      assert.deepEqual(after.held.map(place => Number(place.value)), before.held.map(place => Math.max(10, Math.round(place.value * values.stick[0] / stick[0]))));
      const [old, now] = [text, next].map(all => all.split('\n')), changed = [before.title, before.rws, before.dots, before.zone, before.inner, before.outer, ...before.stick, ...before.held];
      const lines = new Set(changed.map(place => text.slice(0, place.at[0]).split('\n').length - 1));
      assert.equal(old.length, now.length);
      for (const [i, line] of old.entries()) if (line !== now[i]) assert(lines.has(i), `${name}, line ${i + 1}: ${line} → ${now[i]}`);
    }
  }
});
test('a held bumper or trigger has half of Base’s stick, and none of its own in Gyro', () => {
  for (const name of FILES) {
    const text = file(`${name}.vdf`).toString(), held = file => places(file).held.map(place => Number(place.value));
    assert.deepEqual(held(text), [75, 75], name);
    assert.deepEqual(held(written(text, own({dots: 4958}).values)), [150, 150], name);
    const without = text.replace(/"sensitivity"\s+"75"/g, '"layer" "1"');
    assert.deepEqual(held(written(without, own({dots: 4958}).values)), [], 'a release without any keeps it so');
  }
});
test('the bytes are the text, and the name says what is in it', () => {
  const bytes = file(`${FILES[0]}.vdf`), values = own({rws: 350}).values;
  assert.equal(Buffer.from(rewritten(bytes, values)).toString(), written(bytes.toString(), values));
  const name = values => renamed('ibex_single-set-default_hold-gyro_1.6.vdf', values);
  assert.equal(name(values), 'ibex_single-set-default_hold-gyro_1.6_rws-3.50_dots-2479.vdf');
  assert(places(written(bytes.toString(), values)).title.value.endsWith(' :: rws 3.50 :: dots 2479'));
  assert.equal(name(own({inner: 5000}).values), 'ibex_single-set-default_hold-gyro_1.6_rws-4.66_dots-2479_deadzone-15.3-97.7.vdf');
  assert.equal(name(own({zone: 130}).values), 'ibex_single-set-default_hold-gyro_1.6_rws-4.66_dots-2479_zone-1.3.vdf');
  assert.equal(name(own({dots: 5455, keep: false}).values), 'ibex_single-set-default_hold-gyro_1.6_rws-4.66_dots-5455_stick-330.vdf');
  assert.throws(() => rewritten(new Uint8Array([0xff, 0xfe, 0x22]), values), 'what is no text is left alone');
});
test('a file that keeps them somewhere else is not written to, and it says what is missing', () => {
  const text = file(`${FILES[0]}.vdf`).toString(), values = own({rws: 350}).values;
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
