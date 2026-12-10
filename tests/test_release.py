import importlib.util
import unittest
import tomllib
from pathlib import Path
spec=importlib.util.spec_from_file_location('release',Path(__file__).resolve().parents[1]/'scripts/release_version.py')
release=importlib.util.module_from_spec(spec)
spec.loader.exec_module(release)
class ReleaseVersionTests(unittest.TestCase):
    def test_current_release_heading_satisfies_publication_guard(self):
        root=Path(__file__).resolve().parents[1]
        version=tomllib.loads((root/'Cargo.toml').read_text())['package']['version']
        self.assertTrue(any(line.startswith(f'## v{version} ') for line in (root/'CHANGELOG.md').read_text().splitlines()), 'Current release heading must include the dated suffix required by the publication guard')
    def test_first(self): self.assertEqual(release.next_version([]),'v0.0.1')
    def test_increment(self): self.assertEqual(release.next_version(['v0.0.1','v0.0.9','other']),'v0.0.10')
    def test_carry(self):
        self.assertEqual(release.next_version(['v0.0.99']),'v0.1.0')
        self.assertEqual(release.next_version(['v0.99.99']),'v1.0.0')
    def test_bounds(self):
        with self.assertRaises(ValueError):release.next_version(['v99.99.99'])
        with self.assertRaises(ValueError):release.next_version(['v100.0.0'])
    def test_noncanonical(self):
        with self.assertRaises(ValueError):release.next_version(['v01.0.0'])
if __name__=='__main__':unittest.main()
