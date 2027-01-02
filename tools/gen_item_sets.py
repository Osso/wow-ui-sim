#!/usr/bin/env python3
"""Write the item sets of one client: `item_sets_<client>.bin`.

Usage: gen_item_sets.py CLIENT --cache DIR [--out DIR]

All numbers are little endian. The file has the number of sets as u32, a RECORD for each set sorted by ID, and the
data of the sets. The data of a set is its bonuses (BONUS) by number of pieces, its pieces (u32 item IDs) in the order
of `ItemSet`, and its name in UTF-8. The offset of a set counts from the end of the records.

A bonus with a `TraitSubTreeID` is left out: the simulator does not connect hero talents to sets.

`crates/sim-data-profile/src/item_set_table.rs` reads it.
"""

import argparse
import collections
import hashlib
import json
import struct
from pathlib import Path

from classic_db2 import BUILDS, MAINLINE_BUILDS, Tables

# ID, offset; number of bonuses, number of pieces, length of the name, SetFlags.
RECORD = struct.Struct("<2I4B")
# Spell, specialization (0: all), number of pieces.
BONUS = struct.Struct("<I2H")
PLACES = 17
DATA = Path(__file__).resolve().parent.parent / "crates/sim-data-profile/data/blizzard"


def bonuses_by_set(tables):
    """The bonuses in the order of their number of pieces, and then of their ID."""
    bonuses = collections.defaultdict(list)
    rows = sorted(tables.rows("ItemSetSpell"), key=lambda row: (int(row["Threshold"]), int(row["ID"])))
    for row in rows:
        if int(row.get("TraitSubTreeID", 0)):
            continue
        bonus = BONUS.pack(int(row["SpellID"]), int(row["ChrSpecID"]), int(row["Threshold"]))
        bonuses[int(row["ItemSetID"])].append(bonus)
    return bonuses


def pieces_of(row):
    pieces = (int(row[f"ItemID_{place}"]) for place in range(PLACES))
    return [struct.pack("<I", piece) for piece in pieces if piece]


def build_table(tables):
    bonuses = bonuses_by_set(tables)
    records, data = [], bytearray()
    for row in sorted(tables.rows("ItemSet"), key=lambda row: int(row["ID"])):
        set_id = int(row["ID"])
        name, pieces = row["Name_lang"].encode(), pieces_of(row)
        counts = len(bonuses[set_id]), len(pieces), len(name), int(row["SetFlags"])
        records.append(RECORD.pack(set_id, len(data), *counts))
        data += b"".join(bonuses[set_id] + pieces) + name
    return struct.pack("<I", len(records)) + b"".join(records) + data, len(records)


def provenance(tables, data, records):
    return {
        "build": tables.build,
        "source": "https://wago.tools/db2",
        "generator": "tools/gen_item_sets.py",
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
    (options.out / f"item_sets_{options.client}.bin").write_bytes(data)
    text = json.dumps(provenance(tables, data, records), indent=2) + "\n"
    (options.out / f"item_sets_{options.client}.provenance.json").write_text(text)


if __name__ == "__main__":
    main()
