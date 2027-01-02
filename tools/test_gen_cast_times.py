"""Tests of data/blizzard/cast_times and its generator: python3 -m unittest tools/test_gen_cast_times.py"""

import hashlib
import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from classic_db2 import BUILDS, MAINLINE_BUILDS, table_file
from gen_cast_times import CAST_TIME_RECORD, ROOT, write_cast_times

SPELL_CAST_TIMES = """ID,Base,PerLevel
1,0,0
2,10000,0
3,-1000,0
4,1500,0
5,2000,50
"""
SPELL_MISC = """SpellID,DifficultyID,CastingTimeIndex
8690,0,2
700000,0,4
133,0,4
133,2,2
100,0,1
75,0,3
2660,0,5
"""


def records(path):
    return list(CAST_TIME_RECORD.iter_unpack(path.read_bytes()))


class CastTimesTest(unittest.TestCase):
    def test_a_file_has_the_times_of_its_source_table(self):
        with tempfile.TemporaryDirectory() as name:
            folder = Path(name)
            table_file(folder, "era", "SpellCastTimes").write_text(SPELL_CAST_TIMES)
            table_file(folder, "era", "SpellMisc").write_text(SPELL_MISC)
            provenance = write_cast_times("era", folder, folder)
            self.assertEqual(records(folder / "era.bin"), [(133, 1500), (8690, 10000), (700000, 1500)])
            self.assertEqual(provenance["rows"], 3)

    def test_the_committed_files_agree_with_their_provenance(self):
        folder = ROOT / "data/blizzard/cast_times"
        provenance = json.loads((folder / "provenance.json").read_text())
        self.assertEqual(set(provenance), {*BUILDS, *MAINLINE_BUILDS})
        for client, expected in provenance.items():
            with self.subTest(client):
                rows = records(folder / f"{client}.bin")
                self.assertEqual(len(rows), expected["rows"])
                self.assertEqual(rows, sorted(dict(rows).items()), "ascending, one record per spell")
                digest = hashlib.sha256((folder / f"{client}.bin").read_bytes()).hexdigest()
                self.assertEqual(digest, expected["sha256"])


if __name__ == "__main__":
    unittest.main()
