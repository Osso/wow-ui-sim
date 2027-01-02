"""Tests of data/blizzard/item_use and its generator: python3 -m unittest tools/test_gen_item_use.py"""

import hashlib
import json
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gen_item_use
from classic_db2 import table_file
from gen_item_use import CLIENTS, OUTPUT, RECORD, effect_build, write_client

ITEM_EFFECT = """ID,TriggerType,Charges,CoolDownMSec,CategoryCoolDownMSec,SpellCategoryID,SpellID
98985,0,-1,0,1000,11,433
12,0,0,300000,-1,0,20
13,0,0,-1,-1,0,21
14,1,-1,0,1000,11,22
15,0,0,-1,-1,30,23
16,0,0,0,0,0,24
"""


class ItemUseTest(unittest.TestCase):
    def test_a_file_has_the_use_effects_that_change_something(self):
        with tempfile.TemporaryDirectory() as name:
            folder = Path(name)
            table_file(folder, "era", "ItemEffect").write_text(ITEM_EFFECT)
            with mock.patch.object(gen_item_use, "OUTPUT", folder):
                provenance = write_client("era", folder)
            records = list(RECORD.iter_unpack((folder / "era.bin").read_bytes()))
        self.assertEqual(records, [(12, 300000, -1, 0, 0), (15, -1, -1, 30, 0), (16, 0, 0, 0, 0), (98985, 0, 1000, 11, -1)])
        self.assertEqual(provenance["rows"], 4)
        self.assertEqual(
            provenance["ItemEffect sha256"], hashlib.sha256(ITEM_EFFECT.encode()).hexdigest()
        )

    def test_the_committed_files_agree_with_their_provenance_and_the_item_effects(self):
        provenance = json.loads((OUTPUT / "provenance.json").read_text())
        self.assertEqual(set(provenance), set(CLIENTS))
        for client, expected in provenance.items():
            size = (OUTPUT / f"{client}.bin").stat().st_size
            self.assertEqual(size, expected["rows"] * RECORD.size, client)
            self.assertEqual(expected["build"], effect_build(client), client)


if __name__ == "__main__":
    unittest.main()
