#!/usr/bin/env python3
"""Run the built playground on this computer, under the same headers as the container.

    python3 web-app/scripts/serve_web.py              # serve web-app/dist and print the address
    python3 web-app/scripts/serve_web.py --open       # and open it in the browser
    python3 web-app/scripts/serve_web.py --build      # build it first

Only this computer can reach it: it listens on 127.0.0.1 and answers no other host name.
"""
import argparse
import functools
import http.server
from pathlib import Path
import re
import subprocess
import sys
import webbrowser

ROOT = Path(__file__).resolve().parents[1]
POLICY = ROOT / 'deploy/security-headers.conf'
DIRECTIVE = re.compile(r'^add_header (\S+) "([^"]*)" always;$', re.M)


def security_headers(path=POLICY):
    """The container's headers, read from the file Nginx includes."""
    text = path.read_text()
    headers = dict(DIRECTIVE.findall(text))
    if not headers or len(headers) != len(re.findall(r'^add_header ', text, re.M)):
        raise ValueError(f'Unreadable header policy: {path}')
    return headers


class Handler(http.server.SimpleHTTPRequestHandler):
    """Static files, GET and HEAD, no listings and nothing outside the bundle."""
    protocol_version = 'HTTP/1.1'
    timeout = 30
    extensions_map = {**http.server.SimpleHTTPRequestHandler.extensions_map,
                      '.wasm': 'application/wasm', '.js': 'text/javascript', '.svg': 'image/svg+xml',
                      '.woff': 'font/woff', '.vdf': 'application/octet-stream'}

    def log_message(self, *args):
        pass

    def version_string(self):
        return 'viewer'

    def end_headers(self):
        self.send_header('Cache-Control', 'no-cache')
        for name, value in security_headers().items():
            self.send_header(name, value)
        super().end_headers()

    def send_head(self):
        # A page elsewhere can point its own name at 127.0.0.1. Answer only to this server's.
        port = self.server.server_port
        if self.headers.get('Host') not in (f'127.0.0.1:{port}', f'localhost:{port}'):
            self.send_error(403)
            return None
        root = Path(self.directory).resolve()
        target = Path(self.translate_path(self.path)).resolve()
        if root != target and root not in target.parents or any(p.startswith('.') for p in target.relative_to(root).parts):
            self.send_error(404)
            return None
        return super().send_head()

    def list_directory(self, path):
        self.send_error(404)


def server(bundle, port=0):
    return http.server.ThreadingHTTPServer(('127.0.0.1', port), functools.partial(Handler, directory=str(bundle)))


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('--bundle', type=Path, default=ROOT / 'dist')
    parser.add_argument('--port', type=int, default=8080)
    parser.add_argument('--build', action='store_true', help='Build the bundle first')
    parser.add_argument('--open', action='store_true', help='Open the page in the default browser')
    args = parser.parse_args()
    if args.build:
        subprocess.run([sys.executable, str(ROOT / 'scripts/build_web.py')], check=True)
    if not (args.bundle / 'index.html').is_file():
        parser.error(f'No built viewer in {args.bundle}. Add --build to make one.')
    try:
        site = server(args.bundle, args.port)
    except OSError as error:
        parser.error(f'Port {args.port} is not available ({error.strerror}). Choose another with --port.')
    url = f'http://127.0.0.1:{site.server_port}/'
    print(f'Layout playground: {url}\nPress Ctrl+C to stop.', flush=True)
    if args.open:
        webbrowser.open(url)
    try:
        site.serve_forever()
    except KeyboardInterrupt:
        print()
    finally:
        site.server_close()


if __name__ == '__main__':
    main()
