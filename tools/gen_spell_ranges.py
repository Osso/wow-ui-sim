"""Generate data/blizzard/spell_ranges/<client>.bin: the range of a spell in its tooltip, and the rules of its costs.

Little endian: u32 record count, u32 set count, the records, the sets.
A record is a u32, sorted: the spell ID << 11 | the index of its set.
A set is five u16: the flags, the hostile minimum and maximum, the friendly minimum and maximum, in whole
yards. A maximum of 0 has no text. A spell without a range and without a flag has no record.
Tables: SpellMisc at difficulty 0, SpellRange and SpellPower.
Anniversary uses the file of Era. Builds, record counts and hashes: data/blizzard/spell_ranges/provenance.json.
See docs/specs/spell-tooltip-cost.md.
"""

import argparse
import hashlib
import json
import struct

from classic_db2 import BUILDS, MAINLINE_BUILDS, Tables
from gen_cast_times import ROOT

SET_BITS = 11

# The flags of src/spell_ranges.rs.
MELEE = 1
HIDES_COST = 2
USES_ALL_POWER = 4
HIDES_RANGE = 8

# Column and bits of SpellMisc for each flag.
ATTRIBUTE_FLAGS = (
    ("Attributes_9", 0x8000, HIDES_COST),
    ("Attributes_1", 0x2, USES_ALL_POWER),
)
# A spell with one of these bits has no range text (clean room answer 321, F2).
HIDDEN_RANGE_BITS = (("Attributes_0", 0x404), ("Attributes_3", 1 << 30))

# Bits of SpellRange.Flags.
MELEE_RANGE = 1
ADDS_MELEE_DISTANCE = 2
MELEE_DISTANCE = 5

# From this maximum the text is "Unlimited range".
UNLIMITED = 50000
NO_RANGE = (0, 0, 0, 0)


def whole_yards(value):
    return min(int(float(value) + 0.5), UNLIMITED)


def range_numbers(row):
    added = MELEE_DISTANCE if int(row["Flags"]) & ADDS_MELEE_DISTANCE else 0
    return tuple(
        whole_yards(float(row[column]) + extra)
        for column, extra in (("RangeMin_0", added), ("RangeMax_0", 0), ("RangeMin_1", added), ("RangeMax_1", 0))
    )


def range_of(misc, ranges):
    """The flags of the range and its numbers. `$r` of a text also reads a range without a text of its own."""
    row = ranges.get(int(misc["RangeIndex"]))
    numbers = range_numbers(row) if row else NO_RANGE
    if not numbers[1] and not numbers[3]:
        return 0, NO_RANGE
    is_hidden = any(int(misc[column]) & bits for column, bits in HIDDEN_RANGE_BITS)
    melee = MELEE if int(row["Flags"]) & MELEE_RANGE else 0
    return melee | (HIDES_RANGE if is_hidden else 0), numbers


def spell_sets(tables):
    """The set of each spell that has one."""
    ranges = tables.by_id("SpellRange")
    sets = {}
    for misc in tables.rows("SpellMisc"):
        if misc["DifficultyID"] != "0":
            continue
        flags, numbers = range_of(misc, ranges)
        flags |= sum(flag for column, bits, flag in ATTRIBUTE_FLAGS if int(misc[column]) & bits)
        if flags or numbers != NO_RANGE:
            sets[int(misc["SpellID"])] = (flags, *numbers)
    return sets


def check_use_all_spells(client, tables, sets):
    """The simulator has only the text of a spell that uses all power and has no cost row."""
    with_costs = {int(row["SpellID"]) for row in tables.rows("SpellPower")}
    found = sorted(spell for spell, values in sets.items() if values[0] & USES_ALL_POWER and spell in with_costs)
    if found:
        raise SystemExit(f"{client}: spells that use all power have cost rows: {found}")


def packed(sets):
    values = sorted(set(sets.values()))
    if len(values) > 1 << SET_BITS:
        raise SystemExit(f"{len(values)} sets do not fit in {SET_BITS} bits")
    index = {value: position for position, value in enumerate(values)}
    records = [spell << SET_BITS | index[value] for spell, value in sorted(sets.items())]
    header = struct.pack("<2I", len(records), len(values))
    return header + struct.pack(f"<{len(records)}I", *records) + b"".join(struct.pack("<5H", *v) for v in values)


def write_client(client, cache, folder):
    """Write the file and return its provenance."""
    tables = Tables(client, cache)
    sets = spell_sets(tables)
    check_use_all_spells(client, tables, sets)
    data = packed(sets)
    (folder / f"{client}.bin").write_bytes(data)
    print(client, len(sets), "spells,", len(data), "bytes")
    sources = {f"{name} sha256": digest for name, digest in sorted(tables.used.items())}
    return {"build": tables.build, "spells": len(sets), "sha256": hashlib.sha256(data).hexdigest(), **sources}


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("cache", help="directory of the DB2 CSV files; missing files are downloaded")
    cache = parser.parse_args().cache
    folder = ROOT / "data/blizzard/spell_ranges"
    folder.mkdir(exist_ok=True)
    provenance = {client: write_client(client, cache, folder) for client in (*BUILDS, *MAINLINE_BUILDS)}
    (folder / "provenance.json").write_text(json.dumps(provenance, indent=2) + "\n")


if __name__ == "__main__":
    main()
