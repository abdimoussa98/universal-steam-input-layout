"""Release packaging uses tagged bytes, excluding local edits and candidates."""
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile
import unittest
from layout_downloads import package_layouts
from steam_layout import controllers


class LayoutDownloadsTests(unittest.TestCase):
    def test_tagged_versions_are_flat_distinct_and_newer_releases_replace_old_ones(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            def git(*args):
                return subprocess.run(['git', *args], cwd=root, check=True, capture_output=True)
            git('init')
            git('config', 'user.name', 'Test')
            git('config', 'user.email', 'test@example.invalid')
            older = [c for c in controllers.CONTROLLERS if c.last_single_set]     # a newer one may have no release yet
            for controller in older:
                last = controller.last_single_set
                for gyro, variant in controller.layouts(last):
                    path = root / 'versions' / controller.name / last / f'{controller.stem(variant, gyro, last)}_{last}.vdf'
                    path.parent.mkdir(parents=True, exist_ok=True)
                    path.write_bytes(f'{controller.name} {variant} release\n"title"\t"Menu Keys"'.encode())
            git('add', 'versions'); git('commit', '-m', 'release')
            for controller in older:
                git('tag', f'{controller.name}-v{controller.last_single_set}')
            bundle = root / 'dist'
            entries = package_layouts(bundle, root)
            self.assertEqual(len(entries), 6)
            self.assertEqual(len({e['filename'] for e in entries}), 6)
            self.assertEqual({e['gyro'] for e in entries}, {'always'})
            for entry in entries:
                data = (bundle / 'layouts' / entry['filename']).read_bytes()
                self.assertTrue(data.endswith(b'"title"\t"Menu"'))
                self.assertEqual(hashlib.sha256(data).hexdigest(), entry['sha256'])
            controller = controllers.IBEX
            for gyro, variant in controller.layouts('1.10'):
                path = root / 'versions/ibex/1.10' / f'{controller.stem(variant, gyro, "1.10")}_1.10.vdf'
                path.parent.mkdir(parents=True, exist_ok=True)
                path.write_bytes(b'new released template')
            git('add', 'versions'); git('commit', '-m', 'next release'); git('tag', 'ibex-v1.10')
            path.write_bytes(b'local changes must not ship')
            entries = package_layouts(bundle, root)
            latest = [e for e in entries if e['version'] == '1.10']
            self.assertEqual([(e['gyro'], e['variant']) for e in latest], list(controller.layouts('1.10')))
            self.assertEqual(len(latest), 4)
            self.assertEqual((bundle / 'layouts' / latest[0]['filename']).read_bytes(), b'new released template')
            self.assertEqual(len(list((bundle / 'layouts').glob('*.vdf'))), 8)
            self.assertEqual(json.loads((bundle / 'layouts/index.json').read_text())['layouts'], entries)
