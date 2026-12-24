"""The generator and the Rust reader agree on `items_fixture.bin`.

`crates/sim-data-profile/src/item_table.rs` reads the same file in its tests.
"""

import unittest
from pathlib import Path

from gen_item_catalog import build_table

FIXTURE = Path(__file__).resolve().parent.parent / "crates/sim-data-profile/testdata/items_fixture.bin"


def item(item_id, class_id, subclass_id, icon, inventory_type=0):
    return {
        "ID": item_id,
        "ClassID": class_id,
        "SubclassID": subclass_id,
        "IconFileDataID": icon,
        "InventoryType": inventory_type,
    }


def sparse(item_id, name, **values):
    row = dict.fromkeys(
        [
            "SellPrice",
            "ItemLevel",
            "RequiredLevel",
            "ItemSet",
            "OverallQualityID",
            "Bonding",
            "InventoryType",
            "ExpansionID",
        ],
        0,
    )
    return row | {"ID": item_id, "Display_lang": name, "Stackable": 1} | values


class FixtureTables:
    TABLES = {
        "Item": [
            item(300, 4, 1, 0),
            item(7, 0, 5, 11),
            item(20, 9, 0, 12),
            item(70000, 2, 7, 0),
            item(90000, 4, 3, 13, 5),
        ],
        "ItemSparse": [
            sparse(
                70000,
                "Épée",
                SellPrice=300000000,
                Stackable=2147483647,
                ItemLevel=2500,
                RequiredLevel=110,
                ItemSet=2070,
                OverallQualityID=4,
                Bonding=2,
                InventoryType=13,
                ExpansionID=254,
            ),
            sparse(7, "Bread", Stackable=20, RequiredLevel=-1, ExpansionID=-3),
            sparse(300, "Bread", InventoryType=5),
        ],
        "ItemAppearance": [
            {"ID": 1, "DefaultIconFileDataID": 501},
            {"ID": 2, "DefaultIconFileDataID": 502},
            {"ID": 3, "DefaultIconFileDataID": 0},
        ],
        "ItemModifiedAppearance": [
            {"ID": 1, "ItemID": 70000, "ItemAppearanceID": 1, "OrderIndex": 1},
            {"ID": 2, "ItemID": 70000, "ItemAppearanceID": 2, "OrderIndex": 0},
            {"ID": 3, "ItemID": 300, "ItemAppearanceID": 3, "OrderIndex": 0},
        ],
    }

    def rows(self, table):
        return self.TABLES[table]

    def by_id(self, table):
        return {row["ID"]: row for row in self.rows(table)}


class ItemCatalogTest(unittest.TestCase):
    def test_the_table_has_the_bytes_that_the_rust_reader_expects(self):
        data, records, item_only = build_table(FixtureTables())
        self.assertEqual((records, item_only), (3, 2))
        self.assertEqual(data, FIXTURE.read_bytes())


if __name__ == "__main__":
    unittest.main()
