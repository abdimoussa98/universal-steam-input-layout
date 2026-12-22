"""Ibex 1.3: five layout fixes, from the Ibex 1.2 snapshot. Plan: plans/2026-12-21-layout-fixes.md.

The author's list, 2026-12-21, as far as it is Ibex's (the Edge's arrow keys and gyro mask are conversion rules,
steam_layout/convert.py):

1. No momentum on the swipe overrides: every left pad group that types Escape, Enter, Tab and Backspace straight
   from a swipe (R172's known replacement) gets `scroll_friction` 0, the editor's Scroll Wheel Mode Off (A79).
2. The mod layers' right stick states no sensitivity, so it has the speed of the layer under it (Base's 150).
3. The mod layers' hold chord waits 300 ms, where it waited 200. The Steering stick modifiers keep their 200.
4. (Part 5 of the plan.) Only the Fn layers, and the layers after them, turn the gyro off: the ten other menu layers
   lose their disabled gyro group, so the gyro follows the layer under them (R142).
5. (Part 6 of the plan.) Base's gyro speed deadzone is 0.18 deg/s and its precision speed 0.54 deg/s: the file
   counts hundredths of a degree per second, so 18 and 54.
"""

import argparse
import copy
import importlib.util
import json
from pathlib import Path
import re
import sys

ROOT = Path(__file__).resolve().parents[2]
HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(ROOT))

from steam_layout import controllers, convert  # noqa: E402
from steam_layout.fixes import apply_all  # noqa: E402
from steam_layout.model import Layout, actions, entries  # noqa: E402

spec = importlib.util.spec_from_file_location('ibex_1_1', ROOT / 'findings/2026-10-16-fn-right-stick-owner/build_candidate.py')
ibex_1_1 = importlib.util.module_from_spec(spec)
spec.loader.exec_module(ibex_1_1)

BEFORE, AFTER = '1.2', '1.3'
MOD_LAYER = re.compile(r'^(Gyro \| )?(L1|R1|L2|R2)(!(L1|R1|L2|R2))?: Modifier [012]$')
SWIPE_KEYS = {'key_press ESCAPE, , ', 'key_press RETURN, , ', 'key_press TAB, , ', 'key_press BACKSPACE, , '}
SWIPES = ('dpad_west', 'dpad_east', 'dpad_north', 'dpad_south')
MOMENTUM_OFF = {'scroll_friction': '0'}
HOLD_BEFORE, HOLD_AFTER = '200', '300'
RESET_BEFORE, RESET_AFTER = '250', '350'
GYRO_ON_UNDER = ('Menu Left: Entry Point', 'Menu Right: Entry Point', 'Menu Left: Double Tap', 'Menu Right: Double Tap',
                 'Menu Left: Escape', 'Menu Right: Tab', 'Menu Left: Double Tap Cover', 'Menu Right: Double Tap Cover',
                 'Stateful | Menu Left: Entry Point', 'Stateful | Menu Right: Entry Point')
BASE_GYRO = {'gyro_speed_deadzone': '18', 'gyro_precision_speed': '54'}


def swipe_override(group):
    """A left pad group that types the four keys straight from its swipes, with no layer command."""
    if group['mode'] != '2dscroll':
        return False
    inputs = group.get('inputs') or {}
    typed = set()
    for direction in SWIPES:
        found = [a for _, entry in entries((inputs.get(direction) or {}).get('activators') or {}) for a in actions(entry)]
        if len(found) != 1:
            return False
        typed.add(found[0])
    return typed == SWIPE_KEYS


def momentum_off(data):
    """Part 1: `scroll_friction` 0 on every swipe override; the layers, by title."""
    layout, changed = Layout(data), []
    for title in layout.presets:
        group = layout.active(title).get('left_trackpad')
        if title != layout.base and group and swipe_override(group):
            group.setdefault('settings', {}).update(MOMENTUM_OFF)
            changed.append(title)
    assert len(changed) == 22, changed
    return changed


def mod_layers(layout):
    found = [title for title in layout.presets if MOD_LAYER.match(title)]
    assert len(found) == 8, found
    return found


def right_stick_default(data):
    """Part 2: the mod layers' right stick states no sensitivity; the layers that stated one, with its value."""
    layout, changed = Layout(data), {}
    for title in mod_layers(layout):
        group = layout.active(title).get('right_joystick')
        if group and 'sensitivity' in group.get('settings', {}):
            changed[title] = group['settings'].pop('sensitivity')
    assert len(changed) == 4 and set(changed.values()) == {'75'}, changed
    return changed


def hold_chords(data):
    """Part 3: each mod layer's 200 ms chord waits 300 ms, and the reset beside it, the Regular Press on the same
    input that removes only the chord's target, repeats at 350 ms: the delay plus 50 (R121). Left at 250 the reset
    restarts the delay before it ends, and the hold never lands. '<layer>: <source>/<input> adds <layer>' each."""
    layout, changed = Layout(data), []
    for title in mod_layers(layout):
        for source, group in layout.active(title).items():
            for name, value in (group.get('inputs') or {}).items():
                found = list(entries(value.get('activators') or {}))
                for kind, entry in found:
                    if (entry.get('settings') or {}).get('delay_start') != HOLD_BEFORE:
                        continue
                    ops = layout.layer_ops(entry)
                    assert kind == 'chord' and [op for op, _ in ops] == ['add_layer'], (title, source, name, ops)
                    resets = [other for other_kind, other in found if other_kind == 'Full_Press'
                              and layout.layer_ops(other) == [('remove_layer', ops[0][1])]]
                    assert len(resets) == 1, (title, source, name, resets)
                    reset = resets[0]['settings']
                    assert reset.get('hold_repeats') == '1' and reset.get('repeat_rate') == RESET_BEFORE, reset
                    entry['settings']['delay_start'] = HOLD_AFTER
                    reset['repeat_rate'] = RESET_AFTER
                    changed.append(f'{title}: {source}/{name} adds {ops[0][1]}')
    assert len(changed) == 8, changed
    return changed


def gyro_on_under_menus(data):
    """Part 4: the ten menu layers that are not Fn layers, nor after them, lose their disabled gyro group."""
    cm = data['controller_mappings']
    layout, changed = Layout(data), []
    gone = set()
    for title in GYRO_ON_UNDER:
        preset = layout.presets[title]
        (gid,) = [gid for gid, state in preset['group_source_bindings'].items() if state == 'gyro active']
        assert layout.groups[gid]['mode'] == 'disabled', (title, layout.groups[gid]['mode'])
        del preset['group_source_bindings'][gid]
        gone.add(gid)
        changed.append(title)
    cm['group'] = [group for group in cm['group'] if group['id'] not in gone]
    return changed


def base_gyro(data):
    """Part 5: Base's speed deadzone and precision speed; {setting: (before, after)}."""
    layout = Layout(data)
    group = layout.active(layout.base)['gyro']
    assert group['mode'] == 'gyro_to_mouse'
    settings = group['settings']
    changed = {key: (settings.get(key), value) for key, value in BASE_GYRO.items()}
    settings.update(BASE_GYRO)
    return changed


def build(variant):
    source = controllers.IBEX.snapshot(variant, BEFORE)
    numeric = json.loads(source.read_text())
    assert numeric['controller_mappings']['title'].endswith(f' :: {BEFORE}')
    before = convert.readable(numeric)
    data = copy.deepcopy(before)
    cm = data['controller_mappings']
    cm['title'] = cm['title'].rsplit(' :: ', 1)[0] + f' :: {AFTER}'
    parts = {'1 no momentum on the swipe overrides': momentum_off(data),
             '2 the mod layers\' right stick states no sensitivity': right_stick_default(data),
             '3 the hold chords wait 300 ms': hold_chords(data),
             '4 only the Fn layers and those after them turn the gyro off': gyro_on_under_menus(data),
             '5 Base\'s gyro deadzone and precision speed': base_gyro(data)}
    by_hand = copy.deepcopy(data)
    count = ibex_1_1.count
    counts = {'by hand': {'removes': count(by_hand, 'remove_layer'), 'adds': count(by_hand, 'add_layer')}}
    fixes = apply_all(data)
    final = convert.dumps(data)
    counts[BEFORE] = {'removes': count(before, 'remove_layer'), 'adds': count(before, 'add_layer')}
    counts[AFTER] = {'removes': count(data, 'remove_layer'), 'adds': count(data, 'add_layer')}
    return final, {'from': f'ibex {BEFORE}', 'version': AFTER, 'parts': parts, 'counts': counts,
                   'fixes': fixes, 'pipeline changed the layout': data != by_hand}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--install', action='store_true')
    args = parser.parse_args()
    for variant in controllers.VARIANTS:
        text, report = build(variant)
        (HERE / f'{variant}-candidate.json').write_text(text)
        (HERE / f'{variant}-build-report.json').write_text(json.dumps(report, indent=2, default=str) + '\n')
        if args.install:
            controllers.IBEX.working_json(variant).write_text(text)
        print(variant, report['version'], report['counts'], 'pipeline changed:', report['pipeline changed the layout'])


if __name__ == '__main__':
    main()
