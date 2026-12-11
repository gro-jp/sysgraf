"""Global preferences remain usable from a project-scoped sgf client."""
import http.server
import json
from pathlib import Path
import subprocess
import threading
import unittest


class AssistantCliTests(unittest.TestCase):
    def test_global_preferences_do_not_inherit_the_cli_project(self):
        requests = []

        class Handler(http.server.BaseHTTPRequestHandler):
            def do_POST(self):
                body = json.loads(self.rfile.read(int(self.headers['Content-Length'])))
                requests.append(body)
                response = json.dumps({'engine': 'codex', 'revision': 'fixture'}).encode()
                self.send_response(200)
                self.send_header('Content-Type', 'application/json')
                self.send_header('Content-Length', str(len(response)))
                self.end_headers()
                self.wfile.write(response)

            def log_message(self, *_):
                pass

        with http.server.HTTPServer(('127.0.0.1', 0), Handler) as server:
            thread = threading.Thread(target=server.serve_forever, daemon=True)
            thread.start()
            binary = Path(__file__).resolve().parents[1] / 'target/debug/sgf'
            try:
                result = subprocess.run([str(binary), '--url', f'http://127.0.0.1:{server.server_port}', '--project', 'demo', 'preferences_get'], capture_output=True, text=True, timeout=10)
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(json.loads(result.stdout)['engine'], 'codex')
                self.assertEqual(requests, [{'name': 'preferences_get', 'arguments': {}}])
            finally:
                server.shutdown()
                thread.join(timeout=5)
