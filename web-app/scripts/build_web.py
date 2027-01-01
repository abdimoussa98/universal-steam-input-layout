#!/usr/bin/env python3
"""Build the shared Rust app into a static, relative-path web bundle."""
from pathlib import Path
import argparse
import hashlib
import re
import shutil
import subprocess
from dependency_notices import write_notices
from release_manifest import ASSETS, SCRIPTS
from layout_downloads import package_layouts

ROOT = Path(__file__).resolve().parents[1]
IMPORT = re.compile(r"(?m)^import .* from '\./[a-z-]+\.js(?=';$)")


def write_web_assets(bundle, source=ROOT / 'web'):
    # A script the page no longer has must not be left behind by an earlier build.
    for old in bundle.glob('*.js'):
        old.unlink()
    for name in ('index.html', 'style.css', 'favicon.svg', 'arrows.woff', *SCRIPTS):
        shutil.copyfile(source / name, bundle / name)
    # The entry URL changes whenever any runtime asset changes. The bootstrap
    # carries this version into every import and the explicit WASM fetch.
    digest = hashlib.sha256()
    for name in ASSETS:
        digest.update(name.encode() + b'\0' + hashlib.sha256((bundle / name).read_bytes()).digest())
    index = bundle / 'index.html'
    html = index.read_text()
    for name in ('src="./start.js"', 'href="./style.css"'):
        if html.count(name) != 1:
            raise ValueError(f'Expected {name} once in index.html')
        html = html.replace(name, f'{name[:-1]}?v={digest.hexdigest()}"')
    index.write_text(html, encoding='utf-8', newline='\n')
    # The page's own modules ask for each other by the same version.
    for name in SCRIPTS:
        script = bundle / name
        # V8 reports offsets in the served text. Use the same LF source on every host.
        code = IMPORT.sub(rf"\g<0>?v={digest.hexdigest()}", script.read_text(encoding='utf-8'))
        script.write_text(code, encoding='utf-8', newline='\n')


def run(module):
    subprocess.run(['python3', '-m', module], cwd=ROOT.parent, check=True)


def build_bundle():
    subprocess.run(['wasm-pack', 'build', '--target', 'web', '--out-dir', 'dist/pkg',
                    str(ROOT), '--no-default-features', '--features', 'web', '--locked'], check=True)
    package_layouts(ROOT / 'dist')
    write_web_assets(ROOT / 'dist')
    write_notices(ROOT / 'dist/THIRD_PARTY_NOTICES.txt', 'wasm32-unknown-unknown', 'web')
    print(f'Static viewer: {ROOT / "dist"}')
    print('Try it with: python3 web-app/scripts/serve_web.py --open')


def build_references():
    """What the tests compare with. They belong to the same releases, or the tests would compare two versions."""
    subprocess.run(['python3', str(ROOT / 'scripts/demo_inheritance.py')], cwd=ROOT.parent, check=True)
    for module in ('tools.demo_traces', 'tools.demo_fuzz', 'tools.demo_labels', 'tools.demo_exits'):
        run(module)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--only', choices=('bundle', 'references'), help='The page, or what its tests compare with; both without this')
    only = parser.parse_args().only
    # Compile exactly the releases packaged below, including workflow_run builds
    # after a layout release. Unknown semantics fail before publishing anything.
    run('tools.compile_demo')
    if only != 'bundle':
        build_references()
    if only != 'references':
        build_bundle()


if __name__ == '__main__':
    main()
