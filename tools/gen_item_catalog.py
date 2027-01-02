#!/usr/bin/env python3
"""Write the item table of one client: `crates/sim-data-profile/data/blizzard/items_<client>.bin`.

Usage: gen_item_catalog.py CLIENT --cache DIR [--out DIR]

The build of each client is in `classic_db2.py`. Layout, little endian, no compression:

    u32 number of records, u32 number of IDs that have only an `Item` row
    records sorted by ID (`RECORD`)
    entries with only an `Item` row, sorted by ID (`ITEM_ONLY`)
    names in UTF-8; a record has the offset and the length of its name

`crates/sim-data-profile/src/item_table.rs` reads it.
"""

import argparse
import hashlib
import json
import struct
from pathlib import Path

from classic_db2 import BUILDS, MAINLINE_BUILDS, Tables

# ID, name offset, icon, sell price, stack size; item level, required level, item set;
# quality, bonding, inventory type, expansion, class, subclass, name length.
RECORD = struct.Struct("<5I3H7B")
# ID, icon; inventory type, class, subclass.
ITEM_ONLY = struct.Struct("<2I3B")
DATA = Path(__file__).resolve().parent.parent / "crates/sim-data-profile/data/blizzard"


def appearance_icons(tables):
    """Icon of the first appearance of each item, by `OrderIndex`."""
    icons = {
        int(row["ID"]): int(row["DefaultIconFileDataID"]) for row in tables.rows("ItemAppearance")
    }
    first = {}
    for row in tables.rows("ItemModifiedAppearance"):
        icon = icons.get(int(row["ItemAppearanceID"]), 0)
        if icon:
            candidate = (int(row["OrderIndex"]), int(row["ID"]), icon)
            item = int(row["ItemID"])
            first[item] = min(first.get(item, candidate), candidate)
    return {item: candidate[2] for item, candidate in first.items()}


def record(item, sparse, icon, name_offset, name_length):
    def value(column):
        # Negative values (required level -1, expansion -3) mean that the item has none.
        return max(int(sparse[column]), 0)

    return RECORD.pack(
        int(sparse["ID"]),
        name_offset,
        icon,
        value("SellPrice"),
        value("Stackable"),
        value("ItemLevel"),
        value("RequiredLevel"),
        value("ItemSet"),
        value("OverallQualityID"),
        value("Bonding"),
        value("InventoryType"),
        value("ExpansionID"),
        int(item["ClassID"]),
        int(item["SubclassID"]),
        name_length,
    )


def item_only_entry(item, icon):
    columns = ("InventoryType", "ClassID", "SubclassID")
    return ITEM_ONLY.pack(int(item["ID"]), icon, *(int(item[column]) for column in columns))


def build_table(tables):
    items = tables.by_id("Item")
    sparse = tables.by_id("ItemSparse")
    appearances = appearance_icons(tables)

    def icon(item_id):
        return int(items[item_id]["IconFileDataID"]) or appearances.get(item_id, 0)

    names, offsets, records = bytearray(), {}, []
    for item_id in sorted(sparse):
        name = sparse[item_id]["Display_lang"].encode()
        if name not in offsets:
            offsets[name] = len(names)
            names += name
        records.append(
            record(items[item_id], sparse[item_id], icon(item_id), offsets[name], len(name))
        )
    item_only = [
        item_only_entry(items[item_id], icon(item_id))
        for item_id in sorted(items.keys() - sparse.keys())
    ]
    header = struct.pack("<2I", len(records), len(item_only))
    data = header + b"".join(records + item_only) + names
    return data, len(records), len(item_only)


def provenance(tables, data, records, item_only):
    return {
        "build": tables.build,
        "source": "https://wago.tools/db2",
        "generator": "tools/gen_item_catalog.py",
        "csv_sha256": dict(sorted(tables.used.items())),
        "records": records,
        "item_row_only": item_only,
        "sha256": hashlib.sha256(data).hexdigest(),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("client", choices=sorted(BUILDS | MAINLINE_BUILDS))
    parser.add_argument("--cache", required=True)
    parser.add_argument("--out", type=Path, default=DATA)
    options = parser.parse_args()
    tables = Tables(options.client, options.cache)
    data, records, item_only = build_table(tables)
    (options.out / f"items_{options.client}.bin").write_bytes(data)
    text = json.dumps(provenance(tables, data, records, item_only), indent=2) + "\n"
    (options.out / f"items_{options.client}.provenance.json").write_text(text)


if __name__ == "__main__":
    main()
