"""The generator and the Rust reader agree on `item_sets_fixture.bin`.

`crates/sim-data-profile/src/item_set_table.rs` reads the same file in its tests.
"""

import unittest
from pathlib import Path

from gen_item_sets import PLACES, build_table

FIXTURE = (
    Path(__file__).resolve().parent.parent / "crates/sim-data-profile/testdata/item_sets_fixture.bin"
)


def item_set(set_id, name, pieces, flags=0):
    places = {f"ItemID_{place}": 0 for place in range(PLACES)}
    places |= {f"ItemID_{place}": piece for place, piece in enumerate(pieces)}
    return {"ID": set_id, "Name_lang": name, "SetFlags": flags} | places


def bonus(row_id, set_id, threshold, spell, spec=0, **values):
    row = {"ID": row_id, "ItemSetID": set_id, "Threshold": threshold, "SpellID": spell}
    return row | {"ChrSpecID": spec} | values


class FixtureTables:
    ROWS = {
        "ItemSet": [
            item_set(300, "Épée d'or", [70001, 0, 7], flags=1),
            item_set(5, "Two Rings", [20, 10]),
        ],
        "ItemSetSpell": [
            bonus(1, 300, 4, 900, spec=71),
            bonus(2, 300, 2, 70000),
            bonus(3, 300, 2, 901, TraitSubTreeID=9),
        ],
    }

    def rows(self, table):
        return self.ROWS[table]


class ItemSetsTest(unittest.TestCase):
    def test_the_fixture_of_the_reader_is_current(self):
        data, records = build_table(FixtureTables())
        self.assertEqual(records, 2)
        self.assertEqual(data, FIXTURE.read_bytes())


if __name__ == "__main__":
    unittest.main()
