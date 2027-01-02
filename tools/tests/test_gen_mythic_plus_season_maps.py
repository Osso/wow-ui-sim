"""Reproduce the common catalog in a clean, repository-shaped directory."""

import shutil
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
GENERATOR = Path("tools/gen_mythic_plus_season_maps.py")
SOURCE = Path("data/blizzard/db2/retail-12.1.5.70391/MythicPlusSeasonTrackedMap.csv")
OUTPUT = Path("crates/sim-data/data/blizzard/mythic_plus_season_maps.rs")


class SeasonMapGeneratorTests(unittest.TestCase):
    def test_default_command_reproduces_the_pinned_common_catalog(self):
        with tempfile.TemporaryDirectory() as directory:
            root = Path(directory)
            for path in (GENERATOR, SOURCE):
                (root / path).parent.mkdir(parents=True)
                shutil.copyfile(ROOT / path, root / path)
            (root / OUTPUT).parent.mkdir(parents=True)
            subprocess.run([sys.executable, GENERATOR], cwd=root, check=True)
            self.assertEqual((root / OUTPUT).read_bytes(), (ROOT / OUTPUT).read_bytes())
