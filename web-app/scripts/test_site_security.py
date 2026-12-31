"""The served page's policy, checked over real requests, and the files that promise it."""
import http.client
from pathlib import Path
import re
import tempfile
import threading
import unittest

import check_site_security
from release_manifest import SCRIPTS
import serve_web

ROOT = Path(__file__).resolve().parents[1]


def bundle(directory):
    for path in ('index.html', *SCRIPTS, 'style.css', 'favicon.svg', 'arrows.woff', 'pkg/keybind_overlay_bg.wasm', 'layouts/index.json',
                 '.env', '.git/config'):
        file = Path(directory) / path
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text('x')


class LocalServer(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        bundle(folder.name)
        self.site = serve_web.server(folder.name)
        self.addCleanup(self.site.server_close)
        self.addCleanup(self.site.shutdown)
        threading.Thread(target=self.site.serve_forever, daemon=True).start()

    def test_it_sends_the_whole_policy_and_refuses_the_rest(self):
        self.assertEqual(check_site_security.problems(f'http://127.0.0.1:{self.site.server_port}/'), [])

    def test_it_answers_only_its_own_name(self):
        connection = http.client.HTTPConnection('127.0.0.1', self.site.server_port)
        connection.request('GET', '/', headers={'Host': 'rebound.example'})
        self.assertEqual(connection.getresponse().status, 403)
        connection.close()

    def test_it_listens_on_this_computer_only(self):
        self.assertEqual(self.site.server_address[0], '127.0.0.1')


class Policy(unittest.TestCase):
    def test_scripts_and_styles_come_from_the_site_alone(self):
        policy = serve_web.security_headers()['Content-Security-Policy']
        rules = dict(rule.strip().split(' ', 1) for rule in policy.split(';'))
        self.assertEqual(rules['default-src'], "'none'")
        self.assertEqual(rules['script-src'], "'self' 'wasm-unsafe-eval'")
        self.assertEqual(rules['style-src'], "'self'")
        self.assertEqual(rules['font-src'], "'self'")
        self.assertNotIn('unsafe-inline', policy)
        self.assertNotIn(" 'unsafe-eval'", policy)

    def test_the_page_has_nothing_inline_for_the_policy_to_break(self):
        page = (ROOT / 'web/index.html').read_text()
        self.assertNotRegex(page, r'<style|\sstyle=|\son\w+=|javascript:|src="data:|href="data:')
        self.assertTrue(all('src=' in tag for tag in re.findall(r'<script[^>]*>', page)))
        for script in (ROOT / 'web').glob('*.js'):
            self.assertNotRegex(script.read_text(), r'innerHTML|insertAdjacentHTML|document\.write|\beval\(|new Function')

    def test_no_nginx_location_drops_the_headers(self):
        # One add_header inside a location makes Nginx forget every inherited one there.
        config = (ROOT / 'deploy/nginx.conf').read_text()
        self.assertIn('include /etc/nginx/security-headers.conf;', config)
        self.assertEqual(re.findall(r'location[^{]*\{[^}]*add_header', config), [])
        self.assertIn('server_tokens off;', config)

    def test_the_container_is_pinned_and_unprivileged(self):
        image = (ROOT / 'deploy/Dockerfile').read_text()
        *bases, last = re.findall(r'(?m)^FROM (\S+)', image)
        self.assertEqual(last, 'scratch')
        self.assertTrue(all(re.search(r'@sha256:[a-f0-9]{64}$', base) for base in bases))
        self.assertIn('USER 101:101', image)
        stack = (ROOT / 'deploy/compose.yaml').read_text()
        for line in ('read_only: true', '- ALL', 'no-new-privileges:true', 'pids_limit:', 'mem_limit:', '127.0.0.1', 'dns: 127.0.0.1', 'enable_ip_masquerade: "false"'):
            self.assertIn(line, stack)

    def test_every_action_is_pinned_to_a_commit(self):
        for workflow in ('overlay.yml',):
            text = (ROOT.parent / '.github/workflows' / workflow).read_text()
            for action in re.findall(r'uses: (\S+)', text):
                self.assertRegex(action, r'@[a-f0-9]{40}$')


if __name__ == '__main__':
    unittest.main()
