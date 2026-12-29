"""Generate/check the executable browser catalog from the latest release tags."""
import argparse
import json
from pathlib import Path
import subprocess

from steam_layout import controllers
from steam_layout.demo_compile import compile_layout
from tools.release import latest_release, tags

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / 'web-app/profiles/demo-layouts.json'


def compile_release(name, variant, version, repo=ROOT, gyro='always'):
    """One released layout, read from its tag."""
    tag = f'{name}-v{version}'
    path = f'versions/{name}/{version}/{controllers.get(name).stem(variant, gyro, version)}_{version}.json'
    raw = subprocess.run(['git', 'show', f'{tag}:{path}'], cwd=repo, check=True, capture_output=True).stdout
    return compile_layout(raw, controller=name, variant=variant, version=version, tag=tag, gyro=gyro)


def catalog(repo=ROOT):
    releases = tags(cwd=repo)
    result = []
    for controller in controllers.CONTROLLERS:
        version = latest_release(controller.name, cwd=repo, every=releases)
        if version is None:
            raise ValueError(f'Missing release tags for {controller.name}; fetch tags first')
        result.extend(compile_release(controller.name, variant, version, repo, gyro)
                      for gyro, variant in controller.layouts(version))
    return json.dumps(result, separators=(',', ':'), ensure_ascii=False) + '\n'


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--check', action='store_true')
    parser.add_argument('--output', type=Path, default=OUTPUT)
    args = parser.parse_args()
    data = catalog()
    if args.check:
        if not args.output.exists() or args.output.read_text() != data:
            parser.error('Stale demo catalog; run python3 -m tools.compile_demo')
    else:
        args.output.write_text(data)
    print(f'{args.output.name}: {len(json.loads(data))} released layouts, reviewed construct inventory, source digests verified')


if __name__ == '__main__':
    main()
