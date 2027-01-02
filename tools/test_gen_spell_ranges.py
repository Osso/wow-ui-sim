"""Tests of data/blizzard/spell_ranges and its generator: python3 -m unittest tools/test_gen_spell_ranges.py"""

import hashlib
import json
import struct
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from classic_db2 import Tables, table_file
from gen_cast_times import ROOT
from gen_spell_ranges import check_use_all_spells, packed, spell_sets

CSV_FILES = {
    "SpellRange": """ID,Flags,RangeMin_0,RangeMin_1,RangeMax_0,RangeMax_1
1,0,0,0,0,0
2,1,0,0,5,5
3,2,3,3,25,25
4,0,0,0,29.5,60000
""",
    # 11 has another difficulty, 12 is for the next swing and 15 hides its range, 13 hides its cost, 14 uses all power.
    "SpellMisc": """SpellID,DifficultyID,RangeIndex,Attributes_0,Attributes_1,Attributes_3,Attributes_9
10,0,1,0,0,0,0
11,0,2,0,0,0,0
11,2,4,0,0,0,0
12,0,3,4,0,0,0
13,0,3,0,0,0,32768
14,0,4,0,2,0,0
15,0,3,0,0,1073741824,0
""",
    "SpellPower": "ID,SpellID\n1,11\n",
}
EXPECTED = {
    11: (1, 0, 5, 0, 5),
    12: (8, 8, 25, 8, 25),
    13: (2, 8, 25, 8, 25),
    14: (4, 0, 30, 0, 50000),
    15: (8, 8, 25, 8, 25),
}


def unpacked(data):
    count, set_count = struct.unpack_from("<2I", data)
    records = struct.unpack_from(f"<{count}I", data, 8)
    start = 8 + 4 * count
    assert len(data) == start + 10 * set_count
    return {record >> 11: struct.unpack_from("<5H", data, start + 10 * (record & 2047)) for record in records}


class SpellRangesTest(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        folder = Path(directory.name)
        for table, text in CSV_FILES.items():
            table_file(folder, "mists", table).write_text(text)
        self.tables = Tables("mists", folder)

    def test_a_file_has_the_values_of_its_source_tables(self):
        sets = spell_sets(self.tables)
        self.assertEqual(sets, EXPECTED)
        self.assertEqual(unpacked(packed(sets)), EXPECTED)

    def test_a_use_all_spell_with_a_cost_stops_the_generator(self):
        check_use_all_spells("mists", self.tables, EXPECTED)
        with self.assertRaisesRegex(SystemExit, r"have cost rows: \[11\]"):
            check_use_all_spells("mists", self.tables, {11: (4, 0, 0, 0, 0)})

    def test_the_committed_files_agree_with_their_provenance(self):
        folder = ROOT / "data/blizzard/spell_ranges"
        for client, expected in json.loads((folder / "provenance.json").read_text()).items():
            with self.subTest(client):
                data = (folder / f"{client}.bin").read_bytes()
                self.assertEqual(hashlib.sha256(data).hexdigest(), expected["sha256"])
                self.assertEqual(len(unpacked(data)), expected["spells"])


if __name__ == "__main__":
    unittest.main()
