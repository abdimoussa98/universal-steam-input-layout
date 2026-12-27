"""What a test run covered is counted right, and too little of it fails."""
import contextlib
import io
import json
from pathlib import Path
import tempfile
import unittest
from unittest import mock

import page_coverage
from page_coverage import Coverage, FLOORS, ran, unversioned
from release_manifest import SCRIPTS


def spans(*ranges):
    return {'ranges': [{'startOffset': start, 'endOffset': end, 'count': count} for start, end, count in ranges]}


class PageCoverageTests(unittest.TestCase):
    def test_every_script_has_to_reach_at_least_90_percent(self):
        floors = json.loads(FLOORS.read_text())
        self.assertEqual(set(floors), {'rust', *SCRIPTS})
        self.assertEqual({name: floor for name, floor in floors.items() if not 90 <= floor <= 100}, {})

    def test_the_innermost_stretch_says_whether_it_ran(self):
        self.assertEqual(list(ran([spans((0, 8, 1), (2, 6, 0), (3, 4, 5)), spans((7, 8, 0))], 8)), [1, 1, 0, 1, 0, 0, 1, 0])

    def test_a_bundled_script_lines_up_with_its_source(self):
        source, version = "import './a.js';x", '?v=' + '0' * 64
        bundled = source.replace('.js', '.js' + version)
        self.assertEqual(len(unversioned(bundled, bytearray(len(bundled)))), len(source))
        self.assertEqual(unversioned(bundled, ran([spans((bundled.index(';'), len(bundled), 1))], len(bundled))), bytearray(source.index(';')) + b'\x01\x01')

    def test_runs_add_up_and_too_little_of_them_fails(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            (root / 'web').mkdir()
            for name in SCRIPTS:
                (root / 'web' / name).write_text('// A comment.\nabcde\n\nfghij\n')
            (root / 'coverage.json').write_text(json.dumps({'rust': 90, **dict.fromkeys(SCRIPTS, 90)}))
            whole = {name: [[14, 19], [21, 26]] for name in SCRIPTS}
            for index, name in enumerate((SCRIPTS[0], None)):
                run = root / f'run{index}'
                run.mkdir()
                (run / 'a.json').write_text(json.dumps({**whole, name: [[14, 19]]} if name else whole))
                (run / 'b.json').write_text(json.dumps({SCRIPTS[0]: [[14, 18]]}))
            with mock.patch.multiple(page_coverage, ROOT=root, FLOORS=root / 'coverage.json'), \
                    mock.patch.object(Coverage.__init__, '__defaults__', (root / 'web',)):
                self.assertIn(f'| {SCRIPTS[0]} | 50.0% | 90% | **too little**', self.report(root / 'run0', fails=SCRIPTS[0]))
                self.assertNotIn('too little', self.report(root / 'run1'))

    def report(self, folder, fails=None):
        said = io.StringIO()
        with mock.patch('sys.argv', ['page_coverage.py', '--browser', str(folder)]), contextlib.redirect_stdout(said):
            if fails:
                with self.assertRaisesRegex(SystemExit, f'Not enough of this ran: {fails}'):
                    page_coverage.main()
            else:
                page_coverage.main()
        return said.getvalue()


if __name__ == '__main__':
    unittest.main()
