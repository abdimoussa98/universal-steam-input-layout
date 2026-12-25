"""How much of each of the page's scripts ran, from what Chrome and Node report, and how much has to."""
import argparse
import json
from pathlib import Path
import re
import sys
from urllib.parse import unquote, urlparse

from release_manifest import SCRIPTS

ROOT = Path(__file__).resolve().parents[1]
FLOORS = ROOT / 'coverage.json'
VERSION = re.compile(r'\?v=[0-9a-f]{64}')
COMMENT = re.compile(r'\s*(//|/\*|\*)')


def ran(functions, length):
    """Which characters ran. V8 names nested stretches of code from the outside in, each with how often it ran."""
    seen = bytearray(length)
    for function in functions:
        for span in function['ranges']:
            seen[span['startOffset']:span['endOffset']] = bytes([span['count'] > 0]) * (min(span['endOffset'], length) - span['startOffset'])
    return seen


def unversioned(text, seen):
    """The same without the version that a bundled script asks for the others by, which its source doesn't have."""
    kept, at = bytearray(), 0
    for found in VERSION.finditer(text):
        kept += seen[at:found.start()]
        at = found.end()
    return kept + seen[at:]


class Coverage:
    """What ran of each script, all runs taken together."""
    def __init__(self, source=ROOT / 'web'):
        self.text = {name: (source / name).read_text() for name in SCRIPTS}
        self.seen = {name: bytearray(len(text)) for name, text in self.text.items()}

    def add(self, name, seen):
        if len(seen) != len(self.text[name]):
            raise ValueError(f'{name} is not the one in web/: build the page again')
        self.seen[name] = bytearray(a | b for a, b in zip(self.seen[name], seen))

    def report(self, scripts, folder):
        """One report of V8, on scripts that `folder` holds as they were run."""
        for script in scripts:
            path = Path(unquote(urlparse(script['url']).path))
            if path.name in self.text and (folder / path.name).is_file():
                text = (folder / path.name).read_text()
                self.add(path.name, unversioned(text, ran(script['functions'], len(text))))

    def save(self, path):
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps({name: [[m.start(), m.end()] for m in re.finditer(b'\x01+', bytes(seen))] for name, seen in self.seen.items()}))

    def load(self, path):
        for name, spans in json.loads(path.read_text()).items():
            seen = bytearray(len(self.text[name]))
            for start, end in spans:
                seen[start:end] = b'\x01' * (end - start)
            self.add(name, seen)

    def lines(self, name):
        """Each line of code: its number, its text, and how many of its letters ran. The lines here are long, so a line
        isn't what is counted."""
        at = 0
        for number, line in enumerate(self.text[name].splitlines(keepends=True), 1):
            if line.strip() and not COMMENT.match(line):
                letters = [i for i, letter in enumerate(line) if not letter.isspace()]
                yield number, line.strip(), sum(self.seen[name][at + i] for i in letters), len(letters)
            at += len(line)

    def share(self, name):
        lines = list(self.lines(name))
        return 100 * sum(line[2] for line in lines) / sum(line[3] for line in lines)


def rust(path):
    """The same of the Rust that a page is made of, by the line, from `cargo llvm-cov --json --summary-only`."""
    return json.loads(path.read_text())['data'][0]['totals']['lines']['percent']


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--browser', type=Path, help='What browser_smoke.py --coverage wrote')
    parser.add_argument('--node', type=Path, help='What Node wrote with NODE_V8_COVERAGE')
    parser.add_argument('--rust', type=Path, help='What cargo llvm-cov wrote with --json --summary-only')
    parser.add_argument('--missing', action='store_true', help='Show what never ran')
    args = parser.parse_args()
    floors, shares = json.loads(FLOORS.read_text()), {}
    if args.rust:
        shares['rust'] = rust(args.rust)
    if args.browser:
        page = Coverage()
        for path in sorted(args.browser.glob('*.json')):
            page.load(path)
        for path in sorted(args.node.glob('*.json')) if args.node else ():
            page.report(json.loads(path.read_text())['result'], ROOT / 'web')
        shares |= {name: page.share(name) for name in SCRIPTS}
        if args.missing:
            for name in SCRIPTS:
                for number, text, some, whole in page.lines(name):
                    if some < whole:
                        print(f'{name}:{number} {whole - some}/{whole} {text[:150]}', file=sys.stderr)
    print('| Code | Ran in the tests | Has to |\n|---|---:|---:|')
    for name, share in shares.items():
        print(f'| {name} | {share:.1f}% | {floors[name]}% |' + (' **too little**' if share < floors[name] else ''))
    short = [name for name, share in shares.items() if share < floors[name]]
    if short:
        sys.exit(f'Not enough of this ran: {", ".join(short)}. Write the test that is missing; `--missing` shows where.')


if __name__ == '__main__':
    main()
