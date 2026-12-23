"""Regression tests for the shared SemVer gate. No registry access required."""
from pathlib import Path
from tempfile import TemporaryDirectory
import unittest
from unittest.mock import patch

from check_semver import check


class SemverGate(unittest.TestCase):
    def setUp(self):
        directory = TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.root = Path(directory.name)
        runner = patch("check_semver.subprocess.run")
        self.addCleanup(runner.stop)
        self.run_cargo = runner.start()

    def manifest(self, version):
        (self.root / "Cargo.toml").write_text(
            f'[package]\nname = "dutchy-egui"\nversion = "{version}"\n'
            '[dependencies]\negui = { version = "0.38.1" }\n'
        )

    def test_rejects_cross_major_before_running_cargo(self):
        for version in ("4.0.0", "2.9.9", "30.0.0-rc.1"):
            with self.subTest(version=version):
                self.manifest(version)
                with self.assertRaises(SystemExit) as error:
                    check(self.root, "3.1.1")
                self.assertIn(version, str(error.exception))
                self.assertIn("3.1.1", str(error.exception))
        self.run_cargo.assert_not_called()

    def test_requires_an_exact_pin(self):
        self.manifest("3.2.0")
        for baseline in ("", "3", "3.x", "3.1.*", "^3.1.1"):
            with self.subTest(baseline=baseline), self.assertRaises(SystemExit):
                check(self.root, baseline)
        self.run_cargo.assert_not_called()

    def test_same_major_runs_all_features_and_returns_checker_status(self):
        for version, status in (("3.1.1", 0), ("3.2.0", 100)):
            with self.subTest(version=version):
                self.manifest(version)
                self.run_cargo.return_value.returncode = status
                self.assertEqual(check(self.root, "3.1.1"), status)
                self.run_cargo.assert_called_once_with(
                    ["cargo", "semver-checks", "check-release",
                     "--baseline-version", "3.1.1", "--all-features"],
                    cwd=self.root,
                )
                self.run_cargo.reset_mock()


if __name__ == "__main__":
    unittest.main()
