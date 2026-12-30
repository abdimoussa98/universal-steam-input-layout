"""Package each controller's latest tagged VDFs as loose, versioned files."""
import hashlib
import json
import re
from pathlib import Path
import subprocess
import sys

REPO = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(REPO))
from steam_layout.model import current_title
from tools.release import released


def package_layouts(bundle, repo=REPO):
    destination = bundle / 'layouts'
    destination.mkdir(parents=True, exist_ok=True)
    entries = []
    for controller, version in released(cwd=repo):
        tag = f'{controller.name}-v{version}'
        for gyro, variant in controller.layouts(version):
            filename = f'{controller.stem(variant, gyro, version)}_{version}.vdf'
            path = f'versions/{controller.name}/{version}/{filename}'
            # Read the immutable release, never an uncommitted working layout.
            data = subprocess.run(['git', 'show', f'{tag}:{path}'], cwd=repo,
                                  check=True, capture_output=True).stdout
            if not data:
                raise ValueError(f'Empty release layout: {path}')
            # Only change display text. Preserve IDs, commands and original line endings.
            data = re.sub(rb'("title"[ \t]+")([^"]*)"', lambda m: m[1] + current_title(m[2].decode()).encode() + b'"', data)
            data = data.replace(b'Cursor Gyro', b'Gyro Cursor')
            (destination / filename).write_bytes(data)
            entries.append(dict(controller=controller.label, gyro=gyro, variant=variant, version=version,
                                filename=filename, bytes=len(data), sha256=hashlib.sha256(data).hexdigest()))
    (destination / 'index.json').write_text(json.dumps({'layouts': entries}, indent=2) + '\n')
    # A reused dist directory should contain only this build's latest files.
    for old in destination.glob('*.vdf'):
        if old.name not in {entry['filename'] for entry in entries}:
            old.unlink()
    return entries
