#!/usr/bin/env python3
"""Check a running viewer's answers: its headers, and what it refuses.

    python3 web-app/scripts/check_site_security.py http://127.0.0.1:18091/

Works on the container, the local server, and your public address through the tunnel. It only sends a few
ordinary requests.
"""
import argparse
import http.client
from urllib.parse import urlsplit

from release_manifest import SCRIPTS
from serve_web import security_headers

REFUSED = ('/.git/config', '/.env', '/layouts/', '/pkg/', '/api/state', '/missing.js',
           '/%2e%2e/%2e%2e/etc/passwd', '/..%2f..%2fetc/passwd', '/index.html/')
FILES = {'/': 'text/html', **{f'/{name}': 'javascript' for name in SCRIPTS}, '/style.css': 'text/css', '/favicon.svg': 'image/svg+xml',
         '/arrows.woff': 'woff',
         '/pkg/keybind_overlay_bg.wasm': 'application/wasm', '/layouts/index.json': 'application/json'}


def ask(base, path, method='GET', body=None):
    parts = urlsplit(base)
    kind = http.client.HTTPSConnection if parts.scheme == 'https' else http.client.HTTPConnection
    connection = kind(parts.hostname, parts.port, timeout=15)
    try:
        connection.request(method, path, body=body)
        response = connection.getresponse()
        response.read()
        return response.status, response.headers
    finally:
        connection.close()


def problems(base):
    found = []
    wanted = security_headers()

    def headers_on(path, headers):
        for name, value in wanted.items():
            sent = headers.get_all(name) or []
            if sent != [value]:
                found.append(f'{path}: {name} is {sent or "missing"}')
        if any(c.isdigit() for c in headers.get('Server', '')):
            found.append(f'{path}: Server tells its version, {headers["Server"]}')

    for path, mime in FILES.items():
        status, headers = ask(base, path)
        if status != 200 or mime not in headers.get('Content-Type', ''):
            found.append(f'{path}: answered {status} as {headers.get("Content-Type")}')
        headers_on(path, headers)
    for path in REFUSED:
        status, headers = ask(base, path)
        if status not in (400, 403, 404):
            found.append(f'{path}: answered {status} instead of refusing')
        if status != 400:
            headers_on(path, headers)
    for method in ('POST', 'PUT', 'DELETE', 'OPTIONS', 'TRACE'):
        status, _ = ask(base, '/', method)
        if status not in (400, 403, 405, 501):
            found.append(f'{method} /: answered {status} instead of refusing')
    return found


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument('url')
    args = parser.parse_args()
    found = problems(args.url)
    print('\n'.join(found) if found else f'PASS: {args.url} sends the whole policy and refuses what it should')
    raise SystemExit(bool(found))


if __name__ == '__main__':
    main()
