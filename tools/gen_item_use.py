#!/usr/bin/env python3
"""Generate data/blizzard/item_use/<client>.bin: the charges and cooldowns of the use effects of items.

Usage: python3 tools/gen_item_use.py CACHE_DIR

CACHE_DIR keeps the downloaded ItemEffect tables as <client>-ItemEffect.csv. The build is the
one of crates/sim-data-profile/data/blizzard/item_effects_<client>.rs, so that the effect IDs agree.
Era and Anniversary share the Era file.

The file has one record of 16 bytes for each use effect (trigger type 0) with a charge count, a
cooldown or a category, sorted by effect ID, little endian: effect ID (u32), cooldown in milliseconds (i32),
category cooldown in milliseconds (i32), spell category (u16), charges (i16). A cooldown of -1 is
absent. Builds, record counts and hashes: data/blizzard/item_use/provenance.json.
"""

import argparse
import json
import re
import struct
from pathlib import Path

from classic_db2 import Tables

ROOT = Path(__file__).resolve().parent.parent
OUTPUT = ROOT / "data/blizzard/item_use"
CLIENTS = ("retail", "ptr", "wowforever", "wrath", "mists", "era")
ON_USE = 0
RECORD = struct.Struct("<IiiHh")
# Charges, cooldown, category cooldown and category of an effect that changes nothing.
NO_CHANGE = (0, -1, -1, 0)


def effect_build(client):
    """The client build of the committed item effects."""
    path = ROOT / f"crates/sim-data-profile/data/blizzard/item_effects_{client}.rs"
    with path.open() as source:
        return re.search(r"build ([\d.]+)", source.readline())[1]


def records(rows):
    """Yield (effect ID, cooldown, category cooldown, category, charges), sorted."""
    for row in sorted(rows, key=lambda row: int(row["ID"])):
        charges = int(row["Charges"])
        cooldown, category_cooldown = int(row["CoolDownMSec"]), int(row["CategoryCoolDownMSec"])
        category = int(row["SpellCategoryID"])
        changes = (charges, cooldown, category_cooldown, category) != NO_CHANGE
        if int(row["TriggerType"]) == ON_USE and changes:
            yield int(row["ID"]), cooldown, category_cooldown, category, charges


def write_client(client, cache):
    tables = Tables(client, cache, effect_build(client))
    data = [RECORD.pack(*record) for record in records(tables.rows("ItemEffect"))]
    (OUTPUT / f"{client}.bin").write_bytes(b"".join(data))
    print(client, tables.build, len(data), "records,", len(data) * RECORD.size, "bytes")
    return {
        "build": tables.build,
        "source": "https://wago.tools/db2",
        "rows": len(data),
        "ItemEffect sha256": tables.used["ItemEffect"],
    }


def main():
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("cache", metavar="CACHE_DIR")
    cache = parser.parse_args().cache
    OUTPUT.mkdir(exist_ok=True)
    provenance = {client: write_client(client, cache) for client in CLIENTS}
    (OUTPUT / "provenance.json").write_text(json.dumps(provenance, indent=2) + "\n")


if __name__ == "__main__":
    main()
