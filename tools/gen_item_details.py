#!/usr/bin/env python3
"""Write the tooltip details of the items of one client: `item_details_<client>.bin`.

Usage: gen_item_details.py CLIENT --cache DIR [--out DIR]

The build of each client is in `classic_db2.py`. Only items with at least one of the values have a
record. Layout, little endian, no compression:

    u32 number of records
    records sorted by ID (`RECORD`)
    descriptions in UTF-8; a record has the offset and the length of its description

`crates/sim-data-profile/src/item_detail_table.rs` reads it.
"""

import argparse
import hashlib
import json
import struct
from pathlib import Path

from classic_db2 import BUILDS, MAINLINE_BUILDS, Tables

# ID, description offset, largest number that a player can have; class mask, durability,
# description length, `FLAGS`.
RECORD = struct.Struct("<3I4H")
ALL_CLASSES = -1
# Column and mask of each flag; the first one is bit 0 of the record. The bits behind them are
# `opens` and `is_readable`.
FLAGS = (
    ("Flags_0", 0x2),  # conjured
    ("StartQuestID", 0xFFFFFFFF),  # begins a quest
    ("Flags_0", 0x8000000),  # binds to the account
    ("Flags_1", 0x20000),  # with the flag before it: to the Battle.net account
)
# `Flags_0`: the item has loot, and a right click opens it.
HAS_LOOT = 0x4
DATA = Path(__file__).resolve().parent.parent / "crates/sim-data-profile/data"


def class_mask(row):
    """Bit 0 is class 1. 0: the item has no limit. A mask with all classes stays as it is.

    Some masks are negative numbers; the bits above the classes have no meaning."""
    mask = int(row["AllowableClass"])
    return 0 if mask == ALL_CLASSES else mask & 0xFFFF


def flags(row):
    found = sum(1 << bit for bit, (name, mask) in enumerate(FLAGS) if int(row[name]) & mask)
    opens = int(row["Flags_0"]) & HAS_LOOT and not int(row["LockID"])
    is_readable = int(row["PageID"]) != 0
    return found | bool(opens) << len(FLAGS) | is_readable << len(FLAGS) + 1


def details(row):
    # The tables of Retail, PTR and Forever have no durability of an item.
    return int(row["MaxCount"]), class_mask(row), int(row.get("MaxDurability", 0)), flags(row)


def build_table(tables):
    texts, offsets, records = bytearray(), {}, []
    for item_id, row in sorted(tables.by_id("ItemSparse").items()):
        text = row["Description_lang"].encode()
        max_count, classes, durability, item_flags = details(row)
        if not (text or max_count or classes or durability or item_flags):
            continue
        if text not in offsets:
            offsets[text] = len(texts)
            texts += text
        records.append(
            RECORD.pack(
                item_id, offsets[text], max_count, classes, durability, len(text), item_flags
            )
        )
    return struct.pack("<I", len(records)) + b"".join(records) + texts, len(records)


def provenance(tables, data, records):
    return {
        "build": tables.build,
        "source": "https://wago.tools/db2",
        "generator": "tools/gen_item_details.py",
        "csv_sha256": dict(sorted(tables.used.items())),
        "records": records,
        "sha256": hashlib.sha256(data).hexdigest(),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("client", choices=sorted(BUILDS | MAINLINE_BUILDS))
    parser.add_argument("--cache", required=True)
    parser.add_argument("--out", type=Path, default=DATA)
    options = parser.parse_args()
    tables = Tables(options.client, options.cache)
    data, records = build_table(tables)
    (options.out / f"item_details_{options.client}.bin").write_bytes(data)
    text = json.dumps(provenance(tables, data, records), indent=2) + "\n"
    (options.out / f"item_details_{options.client}.provenance.json").write_text(text)


if __name__ == "__main__":
    main()
