"""Release archives carry generator setup without developer caches or local work."""
import contextlib
import io
import json
from pathlib import Path
import runpy
import shutil
import sys
import tarfile
import tempfile
import tomllib
import unittest
from unittest.mock import patch


class GeneratorPackageTests(unittest.TestCase):
    def test_release_contains_reproducible_generator_context_without_local_artifacts(self):
        repository = Path(__file__).resolve().parents[1]
        with tempfile.TemporaryDirectory() as folder:
            root = Path(folder)
            (root / 'scripts').mkdir()
            shutil.copy2(repository / 'scripts/package.py', root / 'scripts/package.py')
            for directory in ['static', 'models', 'docs', 'target/release']:
                (root / directory).mkdir(parents=True)
            for name in ['README.md', 'CHANGELOG.md', 'CONTRIBUTING.md', 'SECURITY.md',
                         'AGENTS.md', 'intent.md', 'LICENSE', 'LICENSE-MIT', 'LICENSE-APACHE',
                         'THIRD_PARTY_NOTICES.md', 'start.sh', 'Start SysGraf.command']:
                (root / name).write_text(name)
            for binary in ['sysgraf', 'sgf', 'sgf-model']:
                (root / 'target/release' / binary).write_text('synthetic executable fixture')
            profile = root / 'generators/rust-harm'
            shutil.copytree(repository / 'generators/rust-harm', profile,
                            ignore=shutil.ignore_patterns('target', '.sysgraf', '.tools'))
            for name in ['target', '.sysgraf', '.tools']:
                (profile / name).mkdir(exist_ok=True)
                (profile / name / 'private-sentinel').write_text('must never enter release')
            (root / '.sysgraf').mkdir()
            (root / '.sysgraf/private-sentinel').write_text('local project history')
            sema = repository / 'vendor/kcl-sema'
            manifest = tomllib.loads((sema / 'Cargo.toml').read_text())['package']
            self.assertEqual(manifest['license'], 'Apache-2.0')
            dependency = {**manifest, 'manifest_path': str(sema / 'Cargo.toml')}
            with patch.object(sys, 'argv', ['package.py', 'v0.0.27', 'test-platform']), \
                 patch('subprocess.check_output', return_value=json.dumps({'packages': [dependency]}).encode()), \
                 contextlib.redirect_stdout(io.StringIO()):
                runpy.run_path(str(root / 'scripts/package.py'), run_name='__main__')
            prefix = 'sysgraf-v0.0.27-test-platform/'
            with tarfile.open(root / 'dist/sysgraf-v0.0.27-test-platform.tar.gz') as archive:
                names = archive.getnames()
                for name in ['Dockerfile', '.dockerignore', 'Cargo.toml', 'Cargo.lock',
                             'src/lib.rs', 'src/main.rs', 'tests/acceptance.rs']:
                    path = prefix + 'generators/rust-harm/' + name
                    self.assertIn(path, names)
                    self.assertEqual(archive.extractfile(path).read(), (profile / name).read_bytes())
                license_path = prefix + 'dependency-licenses/kcl-sema-0.13.4/LICENSE'
                self.assertEqual(archive.extractfile(license_path).read(), (sema / 'LICENSE').read_bytes())
                self.assertFalse(any('private-sentinel' in name for name in names))
                self.assertFalse(any('/target/' in name or '/.sysgraf/' in name or '/.tools/' in name
                                     for name in names))
                for name in ['LICENSE-MIT', 'LICENSE-APACHE', 'THIRD_PARTY_NOTICES.md']:
                    self.assertIn(prefix + name, names)


if __name__ == '__main__':
    unittest.main()
