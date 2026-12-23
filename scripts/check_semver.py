#!/usr/bin/env python3
"""Check the root library against a published release of the same major."""
from pathlib import Path
import re
import subprocess
import sys
import tomllib

ROOT = Path(__file__).resolve().parents[1]
BASELINE = "3.1.1"


def check(root, baseline):
    with (root / "Cargo.toml").open("rb") as manifest:
        version = tomllib.load(manifest)["package"]["version"]
    if not re.fullmatch(r"(?:0|[1-9][0-9]*)(?:\.(?:0|[1-9][0-9]*)){2}", baseline):
        sys.exit(f"Pin BASELINE in scripts/check_semver.py to an exact X.Y.Z release, got {baseline!r}")
    major = version.split(".", 1)[0]
    if major != baseline.split(".", 1)[0]:
        sys.exit(
            f"dutchy-egui {version} and SemVer baseline {baseline} have different majors. "
            f"Set BASELINE in scripts/check_semver.py to a published {major}.x release "
            "to prevent cargo-semver-checks from skipping the API checks."
        )
    return subprocess.run(
        ["cargo", "semver-checks", "check-release", "--baseline-version", baseline, "--all-features"],
        cwd=root,
    ).returncode


if __name__ == "__main__":
    sys.exit(check(ROOT, BASELINE))
