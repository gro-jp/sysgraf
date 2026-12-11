"""A live unrelated server must never satisfy the disposable harness readiness gate."""
import http.server
import os
import pathlib
import shutil
import subprocess
import tempfile
import threading
import unittest


class HarnessTests(unittest.TestCase):
    def test_occupied_port_cannot_run_tests_against_an_unrelated_preview(self):
        class Handler(http.server.BaseHTTPRequestHandler):
            def do_GET(self):
                self.send_response(200)
                self.end_headers()
                self.wfile.write(b'{}')

            def log_message(self, *_):
                pass

        with http.server.ThreadingHTTPServer(('127.0.0.1', 0), Handler) as server:
            thread = threading.Thread(target=server.serve_forever, daemon=True)
            thread.start()
            try:
                with tempfile.TemporaryDirectory() as directory:
                    root = pathlib.Path(directory)
                    for name in ['scripts', 'models', 'static', 'target/debug', 'tests/fixtures/generation', 'fake-bin']:
                        (root / name).mkdir(parents=True, exist_ok=True)
                    shutil.copyfile(pathlib.Path(__file__).resolve().parents[1] / 'scripts/e2e.sh', root / 'scripts/e2e.sh')
                    for name in ['codex.py', 'assistant.py', 'generation/runtime.py']:
                        (root / 'tests/fixtures' / name).write_text('# fixture\n')
                    for name, source in [
                        ('target/debug/sysgraf', '#!/bin/sh\nsleep 1\nexit 1\n'),
                        ('fake-bin/cargo', '#!/bin/sh\nexit 0\n'),
                        ('fake-bin/npm', '#!/bin/sh\ntouch npm-ran\n'),
                    ]:
                        path = root / name
                        path.write_text(source)
                        path.chmod(0o700)
                    result = subprocess.run(['sh', 'scripts/e2e.sh'], cwd=root,
                                            env=dict(os.environ, PATH=str(root / 'fake-bin') + os.pathsep + os.environ['PATH'],
                                                     SYSGRAF_TEST_PORT=str(server.server_port)),
                                            capture_output=True, timeout=10)
                    self.assertNotEqual(result.returncode, 0)
                    self.assertFalse((root / 'npm-ran').exists())
            finally:
                server.shutdown()
                thread.join()
