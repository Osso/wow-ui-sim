"""Compile the real root profile selector with Cargo-resolved client features."""

import itertools
import json
import os
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
PROFILES = {
    "Retail": {"aura-containers", "profile-retail", "retail-12-1-5"},
    "Ptr": {"aura-containers", "client-ptr", "retail-12-1-5"},
    "WowForever": {"aura-containers", "client-wowforever"},
    "Mists": {"client-mists"},
    "Wrath": {"client-wrath"},
}

# No cache access is needed to evaluate ACTIVE. Reference crate-private exports
# that would otherwise have no callers when compiling this module in isolation.
PROBE = """
pub type Result<T> = std::result::Result<T, ()>;
pub mod blizzard_ui_sync {
    pub struct Identity { pub version: String, pub build: String }
    pub fn ptr_client_identity() -> crate::Result<Identity> { unreachable!() }
    pub fn default_cache_addons_path() -> crate::Result<std::path::PathBuf> { unreachable!() }
    pub fn cached_blizzard_ui_addons_path() -> Option<std::path::PathBuf> { unreachable!() }
}
#[path="src/client_profile.rs"] pub mod profile;
use profile::*;
pub fn check_exports() {
    let _ = (CLIENT_BUILD_DATE, CLIENT_DISPLAY_EXPANSION_LEVEL, CLIENT_INTERFACE,
        client_identity, ACTIVE.publishes_item_use_line(), ACTIVE.uses_native_map_canvas_pin_refresh());
}
"""


def resolve(profile):
    metadata = json.loads(
        subprocess.check_output(
            [
                "cargo",
                "metadata",
                "--format-version",
                "1",
                "--locked",
                "--offline",
                "--filter-platform",
                "x86_64-unknown-linux-gnu",
                "--no-default-features",
                "--features",
                f"sound,gui,casc,client-{profile.lower()}",
            ],
            cwd=ROOT,
        )
    )
    names = {pkg["id"]: pkg["name"] for pkg in metadata["packages"]}
    return {
        names[node["id"]]: set(node["features"])
        for node in metadata["resolve"]["nodes"]
    }


def probe(features, expected=None):
    source = PROBE
    if expected:
        source += f"const _: () = assert!(matches!(ACTIVE, ClientProfile::{expected}));"
    with tempfile.TemporaryDirectory() as tmp:
        args = [
            "rustc",
            "--edition=2024",
            "--crate-type=lib",
            "--emit=metadata",
            "--out-dir",
            tmp,
        ]
        for feature in sorted(features):
            args.extend(["--cfg", f'feature="{feature}"'])
        return subprocess.run(
            [*args, "-"],
            cwd=ROOT,
            input=source,
            check=False,  # Invalid combinations must fail with the profile diagnostic.
            text=True,
            capture_output=True,
            env=dict(os.environ, CARGO_MANIFEST_DIR=str(ROOT)),
        )


class ClientSelectionTests(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.builds = {profile: resolve(profile) for profile in PROFILES}

    def test_catalog_features(self):
        for profile, build in self.builds.items():
            with self.subTest(profile=profile):
                self.assertEqual(build["sim-data"], set())
                self.assertEqual(build["sim-data-profile"], PROFILES[profile])

    def test_active_profile(self):
        for profile, build in self.builds.items():
            with self.subTest(profile=profile):
                result = probe(build["wow-ui-sim"], profile)
                self.assertEqual(result.returncode, 0, result.stderr)
                self.assertEqual(result.stderr, "")

    def test_missing_or_conflicting_profiles(self):
        for profiles in [(), *itertools.combinations(PROFILES, 2)]:
            with self.subTest(profiles=profiles):
                features = set().union(
                    *(self.builds[p]["wow-ui-sim"] for p in profiles)
                )
                result = probe(features)
                self.assertNotEqual(result.returncode, 0)
                self.assertIn(
                    "error: Exactly one profile marker must be enabled:", result.stderr
                )


if __name__ == "__main__":
    unittest.main()
