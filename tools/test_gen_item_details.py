"""The generator and the Rust reader agree on `item_details_fixture.bin`.

`crates/sim-data-profile/src/item_detail_table.rs` reads the same file in its tests.
"""

import unittest
from pathlib import Path

from gen_item_details import build_table

FIXTURE = (
    Path(__file__).resolve().parent.parent
    / "crates/sim-data-profile/testdata/item_details_fixture.bin"
)


def sparse(item_id, text="", **values):
    row = {"ID": item_id, "Description_lang": text, "MaxCount": 0, "AllowableClass": -1}
    unset = ("Flags_0", "Flags_1", "Flags_3", "StartQuestID", "LockID", "PageID")
    places = ("InstanceBound", "ZoneBound_0", "ZoneBound_1")
    return row | dict.fromkeys(unset + places, 0) | values


class FixtureTables:
    ROWS = [
        sparse(70000, "Épée d'or", MaxCount=2_147_483_647, AllowableClass=32767, MaxDurability=300),
        sparse(7, "Old bread"),
        sparse(8),
        sparse(300, "Old bread", MaxCount=1, AllowableClass=-48, Flags_0=0x40, Flags_1=0x20000),
        sparse(400, Flags_0=0x2, StartQuestID=136),
        sparse(500, Flags_0=0x8000000 - (1 << 32)),
        sparse(600, Flags_0=0x4),
        sparse(700, "Locked", Flags_0=0x4, LockID=5),
        sparse(800, PageID=15),
        sparse(900, Flags_0=0x40100, Flags_3=0x80004),
        sparse(1000, Flags_0=0x20000000, Flags_1=0x40000000, ZoneBound_1=14),
    ]

    def by_id(self, _table):
        return {row["ID"]: row for row in self.ROWS}


class ItemDetailsTest(unittest.TestCase):
    def test_the_fixture_of_the_reader_is_current(self):
        data, records = build_table(FixtureTables())
        self.assertEqual(records, 10)
        self.assertEqual(data, FIXTURE.read_bytes())


if __name__ == "__main__":
    unittest.main()
