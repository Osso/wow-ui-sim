"""Compile-only regression for client-profile selection in src/client_profile.rs.

Each valid profile bundle is resolved through real Cargo metadata
(--locked --offline); the resolved root features become rustc --cfg flags
for a metadata-only probe that includes the actual client_profile.rs behind
compile-only stubs for its crate-external items. A const assertion pins the
selected ACTIVE variant. Zero-marker and paired-marker flag sets must be
rejected with the exact single-profile diagnostic. The same metadata must
show the common sim-data crate resolving featurelessly (no forwarded
feature) in every build, while sim-data-profile receives exactly the
forwarded atlas/strings/aura features for the selected profile.
"""

import itertools
import json
import os
import subprocess
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]

DIAGNOSTIC = (
    "Exactly one profile marker must be enabled: profile-retail "
    "(normally via client-retail), client-ptr, client-wrath, client-mists, "
    "client-era, client-anniversary, or client-wowforever"
)
EPOCH_ERRORS = (
    "client-ptr must enable the retail-12-1-5 API epoch",
    "retail API epoch features require profile-retail or client-ptr",
)
EPOCHS = {
    "retail-12-0-0",
    "retail-12-0-5",
    "retail-12-0-7",
    "retail-12-1-0",
    "retail-12-1-5",
}

# profile -> (root bundle, ACTIVE variant, profile marker, sim-data-profile features)
PROFILES = {
    "retail": (
        "client-retail",
        "Retail",
        "profile-retail",
        {"aura-containers", "profile-retail", "retail-12-1-5"},
    ),
    "ptr": (
        "client-ptr",
        "Ptr",
        "client-ptr",
        {"aura-containers", "client-ptr", "retail-12-1-5"},
    ),
    "wrath": ("client-wrath", "Wrath", "client-wrath", {"client-wrath"}),
    "mists": ("client-mists", "Mists", "client-mists", {"client-mists"}),
    "wowforever": (
        "client-wowforever",
        "WowForever",
        "client-wowforever",
        {"aura-containers", "client-wowforever"},
    ),
}

STUB = (
    "pub type Result<T> = std::result::Result<T,()>;\n"
    "pub mod blizzard_ui_sync {\n"
    " pub struct Identity {pub version:String,pub build:String}\n"
    " pub fn ptr_client_identity()->crate::Result<Identity>{unreachable!()}\n"
    " pub fn default_cache_addons_path()->crate::Result<std::path::PathBuf>{unreachable!()}\n"
    " pub fn cached_blizzard_ui_addons_path()->Option<std::path::PathBuf>{unreachable!()}\n"
    "}\n"
    '#[path="src/client_profile.rs"] pub mod profile;\n'
    "pub fn check_constants() { use profile::*;let _=(CLIENT_BUILD_DATE,"
    "CLIENT_DISPLAY_EXPANSION_LEVEL,CLIENT_INTERFACE,client_identity,"
    "ACTIVE.publishes_item_use_line(),"
    "ACTIVE.uses_native_map_canvas_pin_refresh());}\n"
)

_metadata_cache = {}


def resolve(bundle):
    """Return ({package: features}, root features) from real Cargo metadata."""
    if bundle not in _metadata_cache:
        result = subprocess.run(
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
                f"sound,gui,casc,{bundle}",
            ],
            cwd=ROOT,
            capture_output=True,
            text=True,
            check=True,
        )
        meta = json.loads(result.stdout)
        packages = {p["id"]: p for p in meta["packages"]}
        by_name = {}
        root_features = set()
        for node in meta["resolve"]["nodes"]:
            name = packages[node["id"]]["name"]
            by_name[name] = set(node.get("features") or [])
            if name == "wow-ui-sim":
                root_features = by_name[name]
        _metadata_cache[bundle] = (by_name, root_features)
    return _metadata_cache[bundle]


def probe(features, assertion=None):
    """Compile the real client_profile.rs (metadata only) under --cfg features."""
    source = STUB + (assertion or "")
    with tempfile.TemporaryDirectory() as tmp:
        argv = [
            "rustc",
            "--crate-name",
            "profile_selection_probe",
            "--edition",
            "2024",
            "--crate-type",
            "lib",
            f"--emit=metadata={Path(tmp) / 'probe.rmeta'}",
            "-",
        ]
        for feature in sorted(features):
            argv += ["--cfg", f'feature="{feature}"']
        env = dict(os.environ, CARGO_MANIFEST_DIR=str(ROOT))
        result = subprocess.run(
            argv, cwd=ROOT, input=source, env=env, capture_output=True, text=True
        )
        return result.returncode, result.stderr


class ClientSelectionTests(unittest.TestCase):
    def test_valid_profiles_select_active_and_forward_catalog_features(self):
        for profile, (bundle, variant, _marker, profile_features) in PROFILES.items():
            with self.subTest(profile=profile):
                by_name, root_features = resolve(bundle)
                self.assertEqual(by_name["sim-data"], set())
                self.assertEqual(by_name["sim-data-profile"], profile_features)
                code, stderr = probe(
                    root_features,
                    "const _: () = assert!(matches!(profile::ACTIVE,"
                    f"profile::ClientProfile::{variant}));\n",
                )
                self.assertEqual(code, 0, stderr)
                self.assertEqual(stderr, "")

    def test_zero_marker_rejected_with_exact_diagnostic(self):
        _by_name, mists_features = resolve(PROFILES["mists"][0])
        features = mists_features - {PROFILES["mists"][2]} - EPOCHS
        code, stderr = probe(features)
        self.assertNotEqual(code, 0)
        self.assertIn(DIAGNOSTIC, stderr)
        for error in EPOCH_ERRORS:
            self.assertNotIn(error, stderr)

    def test_paired_markers_rejected_with_exact_diagnostic(self):
        _by_name, mists_features = resolve(PROFILES["mists"][0])
        markers = {name: data[2] for name, data in PROFILES.items()}
        base = mists_features - set(markers.values()) - EPOCHS
        for first, second in itertools.combinations(PROFILES, 2):
            with self.subTest(pair=(first, second)):
                features = base | {markers[first], markers[second]}
                if "ptr" in (first, second):
                    # Keep the epoch gate satisfied so only the marker
                    # diagnostic can reject the probe.
                    features |= EPOCHS
                code, stderr = probe(features)
                self.assertNotEqual(code, 0)
                self.assertIn(DIAGNOSTIC, stderr)
                for error in EPOCH_ERRORS:
                    self.assertNotIn(error, stderr)


if __name__ == "__main__":
    unittest.main()
