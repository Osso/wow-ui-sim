"""The license step of a release: `python3 scripts/tests/test_third_party_licenses.py`."""

import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

ROOT = Path(__file__).resolve().parents[2]
SCRIPT = ROOT / "scripts/third-party-licenses.sh"


def write_licenses(license_line):
    """Run the release step on a crate `wgpu` with this license line. Return the result and the file."""
    with tempfile.TemporaryDirectory(prefix="wow-licenses-") as directory:
        crate = Path(directory)
        for name in ("about.toml", "about.hbs"):
            shutil.copy(ROOT / name, crate)
        (crate / "src").mkdir()
        (crate / "src/lib.rs").touch()
        (crate / "Cargo.toml").write_text(
            f'[package]\nname = "wgpu"\nversion = "1.0.0"\nedition = "2024"\n{license_line}\n')
        environment = os.environ | {"CARGO_NET_OFFLINE": "true"}
        subprocess.run(["cargo", "generate-lockfile"], cwd=crate, env=environment, check=True)
        output = crate / "out.txt"
        done = subprocess.run(["sh", str(SCRIPT), str(output)], cwd=crate, env=environment,
                              capture_output=True, text=True)
        return done, output.read_text() if output.exists() else ""


class ThirdPartyLicenses(unittest.TestCase):
    def test_an_accepted_license_gives_its_text(self):
        done, text = write_licenses('license = "MIT"')
        self.assertEqual(done.returncode, 0, done.stderr)
        self.assertIn("- wgpu 1.0.0", text)
        self.assertIn("Permission is hereby granted, free of charge", text)

    def test_a_missing_license_stops_the_release(self):
        done, _ = write_licenses("")
        self.assertNotEqual(done.returncode, 0)
        self.assertIn("wgpu 1.0.0", done.stderr)

    def test_a_license_that_is_not_accepted_stops_the_release(self):
        done, _ = write_licenses('license = "SSPL-1.0"')
        self.assertNotEqual(done.returncode, 0)
        self.assertIn("SSPL-1.0", done.stderr)


if __name__ == "__main__":
    unittest.main()
