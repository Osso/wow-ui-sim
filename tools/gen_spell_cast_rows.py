"""Generate data/spell_cast_rows/<client>.bin: the rules of the cast row of a spell tooltip.

One little endian u32 for each spell with a rule, sorted: the spell ID << 8 | the flags.
Tables: SpellMisc, SpellCastTimes and SpellEffect at difficulty 0, and SpellEmpower.
A spell of the simulator catalogue that the client does not have gets NO_CAST_DATA.
Anniversary uses the file of Era. Builds, record counts and hashes: data/spell_cast_rows/provenance.json.
See docs/specs/tooltip-spell-composition.md.
"""

import argparse
import hashlib
import json
import re
import struct

from classic_db2 import BUILDS, MAINLINE_BUILDS, Tables
from gen_cast_times import CHANNELED, ROOT

# The flags of src/spell_cast_rows.rs.
NO_ROW = 1
CHANNEL = 2
NEXT_SWING = 4
NEXT_RANGED = 8
NO_COOLDOWN_TEXT = 16
NO_CAST_TEXT = 32
NO_CAST_DATA = 64
NEGATIVE_TIME = 128

# Column and bits of SpellMisc for each flag (clean room answer 314, A and B).
ATTRIBUTE_FLAGS = (
    ("Attributes_0", 0x40, NO_ROW),
    ("Attributes_1", CHANNELED, CHANNEL),
    ("Attributes_0", 0x404, NEXT_SWING),
    ("Attributes_0", 0x2, NEXT_RANGED),
    ("Attributes_6", 0x1, NO_COOLDOWN_TEXT),
    ("Attributes_13", 1 << 25, NO_CAST_TEXT),
)
# The first effects of trade skill and attack spells.
EFFECTS_WITHOUT_ROW = {"47", "78"}
CLIENTS_WITH_EMPOWERED_SPELLS = ("retail", "ptr")


def source_ids(path, pattern):
    ids = {int(spell) for spell in re.findall(pattern, (ROOT / path).read_text(), re.MULTILINE)}
    if not ids:
        raise SystemExit(f"{path}: no spell IDs")
    return ids


def catalogue_ids(client):
    """The spells of `src/spells.rs::get_spell` on Retail, PTR or Forever."""
    ids = source_ids("crates/sim-data/data/spells.rs", r"^ {12}(\d+),$")
    if client in ("retail", "ptr"):
        ids |= source_ids("data/db2/retail-12.1.5.70783/SpellMisc-class-spellbook-subset.csv", r",(\d+)$")
    if client == "wowforever":
        ids |= source_ids("src/forever_starter_spells.rs", r"^ +(\d+)u32 =>")
        ids |= source_ids("src/c_api/forever_talents/spell_catalog.rs", r"^ +(\d+)u32 =>")
        ids |= source_ids("data/forever-spell-ids.txt", r"^(\d+)$")
        ids |= source_ids("data/spellbook/wowforever.tsv", r"^S\t(\d+)\t")
    return ids


def catalogue(client):
    ids = source_ids("crates/sim-data/data/spells.rs", r"^ {12}(\d+),$")
    ids |= source_ids("src/spell_lookup.rs", r"^ +\(?(\d+),")
    return ids | catalogue_ids(client) if client in MAINLINE_BUILDS else ids


def attribute_flags(misc):
    return sum(flag for column, bits, flag in ATTRIBUTE_FLAGS if int(misc[column]) & bits)


def effect_rows(tables):
    """Spells whose first effect hides the cast row."""
    return {
        int(row["SpellID"])
        for row in tables.rows("SpellEffect")
        if row["DifficultyID"] == "0" and row["EffectIndex"] == "0" and row["Effect"] in EFFECTS_WITHOUT_ROW
    }


def time_flag(time):
    """The flag of a cast time row that data/cast_times leaves out.

    A time that changes with the level has an unknown formula. So has a negative time with
    a minimum of 0 or more.
    """
    if int(time.get("PerLevel", 0)):
        return NO_CAST_DATA
    if int(time["Base"]) >= 0:
        return 0
    return NEGATIVE_TIME if int(time["Minimum"]) < 0 else NO_CAST_DATA


def spell_flags(client, tables):
    """The flags of all spells of the client, and of the catalogue spells that it does not have."""
    without_row = effect_rows(tables)
    time_flags = {key: time_flag(row) for key, row in tables.by_id("SpellCastTimes").items()}
    flags = {}
    for misc in tables.rows("SpellMisc"):
        if misc["DifficultyID"] != "0":
            continue
        spell = int(misc["SpellID"])
        flags[spell] = attribute_flags(misc) | time_flags.get(int(misc["CastingTimeIndex"]), 0)
        if spell in without_row:
            flags[spell] |= NO_ROW
    if client in CLIENTS_WITH_EMPOWERED_SPELLS:
        # The time in the text of an empowered spell is unknown.
        for row in tables.rows("SpellEmpower"):
            spell = int(row["SpellID"])
            flags[spell] = flags.get(spell, 0) | NO_CAST_DATA
    for spell in catalogue(client) - flags.keys():
        flags[spell] = NO_CAST_DATA
    return flags


def write_client(client, cache):
    """Write the records and return their provenance."""
    tables = Tables(client, cache)
    records = [
        spell << 8 | flags
        for spell, flags in sorted(spell_flags(client, tables).items())
        if flags
    ]
    data = struct.pack(f"<{len(records)}I", *records)
    (ROOT / f"data/spell_cast_rows/{client}.bin").write_bytes(data)
    print(client, len(records), "spells,", len(data), "bytes")
    sources = {f"{name} sha256": digest for name, digest in sorted(tables.used.items())}
    return {"build": tables.build, "rows": len(records), "sha256": hashlib.sha256(data).hexdigest(), **sources}


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("cache", help="directory of the DB2 CSV files; missing files are downloaded")
    cache = parser.parse_args().cache
    folder = ROOT / "data/spell_cast_rows"
    folder.mkdir(exist_ok=True)
    provenance = {client: write_client(client, cache) for client in (*BUILDS, *MAINLINE_BUILDS)}
    (folder / "provenance.json").write_text(json.dumps(provenance, indent=2) + "\n")


if __name__ == "__main__":
    main()
