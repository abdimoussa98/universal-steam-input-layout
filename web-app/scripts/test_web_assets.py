"""A changed browser bundle must stop reusing the previous release's URLs."""
from pathlib import Path
import re
import shutil
import tempfile
import unittest

from build_web import write_web_assets
from release_manifest import SCRIPTS


class WebAssetTests(unittest.TestCase):
    def test_every_runtime_dependency_changes_the_entry_url(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            source = root / 'web'
            shutil.copytree(Path(__file__).resolve().parents[1] / 'web', source)
            bundle = root / 'dist'
            (bundle / 'pkg').mkdir(parents=True)
            (bundle / 'layouts').mkdir()
            (bundle / 'layouts/index.json').write_text('{"layouts": []}')
            (bundle / 'pkg/keybind_overlay.js').write_text('glue')
            (bundle / 'pkg/keybind_overlay_bg.wasm').write_bytes(b'\0asmtest')

            def entry_url():
                write_web_assets(bundle, source)
                return re.search(r'<script type="module" src="([^"]+)"',
                                 (bundle / 'index.html').read_text()).group(1)

            previous = entry_url()
            self.assertRegex(previous, r'^\./start\.js\?v=[0-9a-f]{64}$')
            self.assertEqual(entry_url(), previous, 'Unchanged builds keep stable URLs')
            for path in (*(source / name for name in SCRIPTS), bundle / 'layouts/index.json',
                         bundle / 'pkg/keybind_overlay.js',
                         bundle / 'pkg/keybind_overlay_bg.wasm'):
                with self.subTest(asset=path.name):
                    path.write_bytes(path.read_bytes() + b'\nchanged')
                    updated = entry_url()
                    self.assertNotEqual(updated, previous)
                    previous = updated

    def test_the_desktop_app_serves_the_same_scripts(self):
        server = (Path(__file__).resolve().parents[1] / 'src/platform/server/request.rs').read_text()
        served = re.search(r'const SCRIPTS: &\[&str\] = &\[(.*?)\];', server, re.S).group(1)
        self.assertEqual(sorted(re.findall(r'"([^"]+)"', served)), sorted(SCRIPTS))

    def test_every_script_is_shipped_and_asked_for_by_version(self):
        web = Path(__file__).resolve().parents[1] / 'web'
        self.assertEqual(sorted(SCRIPTS), sorted(path.name for path in web.glob('*.js')))
        with tempfile.TemporaryDirectory() as directory:
            bundle = Path(directory)
            for path in ('pkg/keybind_overlay.js', 'pkg/keybind_overlay_bg.wasm', 'layouts/index.json'):
                (bundle / path).parent.mkdir(exist_ok=True)
                (bundle / path).write_text('x')
            write_web_assets(bundle)
            for name in SCRIPTS:
                # V8 reports offsets in the served source. CRLF would shift every line on Windows.
                self.assertFalse(b'\r\n' in (bundle / name).read_bytes(), name)
                asked = re.findall(r"^import .* from '([^']+)';$", (bundle / name).read_text(), re.M)
                for path in asked:
                    self.assertRegex(path, r'^\./[a-z-]+\.js\?v=[0-9a-f]{64}$', name)
                self.assertEqual(len(asked), (web / name).read_text().count("\nimport ") + (web / name).read_text().startswith('import '), name)


if __name__ == '__main__':
    unittest.main()
