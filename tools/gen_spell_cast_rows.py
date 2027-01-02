"""Generate data/blizzard/spell_cast_rows/<client>.bin: the rules of the cast row of a spell tooltip.

One little endian u32 for each spell with a rule, sorted: the spell ID << 11 | the flags.
Tables: SpellMisc, SpellCastTimes and SpellEffect at difficulty 0, SpellEmpower and SpellName.
A spell without a SpellMisc row gets NO_CAST_DATA.
Anniversary uses the file of Era. Builds, record counts and hashes: data/blizzard/spell_cast_rows/provenance.json.
See docs/specs/tooltip-spell-composition.md.
"""

import argparse
import hashlib
import json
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
# Two bits: the line of a passive spell. None of them: no line.
PASSIVE_LINE = 1 << 8
UPGRADE_LINE = 2 << 8
CURIO_LINE = 3 << 8
HIDES_REPLACES = 1 << 10
FLAG_BITS = 11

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
# The other rules of a passive spell (clean room answer 402). No spell of the builds below has one of these effects.
TRADE_SKILL = 47
ENCHANT_ITEM = 53
CREATE_ITEM = {24, 59, 157, 189, 222, 288, 294, 295, 296}
CLIENTS_WITH_EMPOWERED_SPELLS = ("retail", "ptr")


def attribute_flags(misc):
    return sum(flag for column, bits, flag in ATTRIBUTE_FLAGS if int(misc[column]) & bits)


def loses_passive_line(effect):
    kind = int(effect["Effect"])
    return (
        kind == ENCHANT_ITEM
        or (kind == TRADE_SKILL and effect["EffectIndex"] == "0")
        or (kind in CREATE_ITEM and int(effect["EffectItemType"]) != 0)
    )


def mainline_flags(tables):
    """The line of each passive spell, and the spells that hide `Replaces` (clean room answer 402)."""
    without_line = {
        int(row["SpellID"])
        for row in tables.rows("SpellEffect")
        if row["DifficultyID"] == "0" and loses_passive_line(row)
    }
    flags = {}
    for misc in tables.rows("SpellMisc"):
        if misc["DifficultyID"] != "0":
            continue
        spell = int(misc["SpellID"])
        flags[spell] = HIDES_REPLACES if int(misc["Attributes_10"]) & 1 << 15 else 0
        if spell not in without_line:
            flags[spell] |= passive_line(misc)
    return flags


def passive_line(misc):
    if not int(misc["Attributes_0"]) & 0x40 or int(misc["Attributes_14"]) & 1 << 3:
        return 0
    if int(misc["Attributes_13"]) & 1 << 2:
        return UPGRADE_LINE
    return CURIO_LINE if int(misc["Attributes_15"]) & 1 << 7 else PASSIVE_LINE


def effect_rows(tables):
    """Spells whose first effect hides the cast row."""
    return {
        int(row["SpellID"])
        for row in tables.rows("SpellEffect")
        if row["DifficultyID"] == "0" and row["EffectIndex"] == "0" and row["Effect"] in EFFECTS_WITHOUT_ROW
    }


def time_flag(time):
    """The flag of a cast time row that data/blizzard/cast_times leaves out.

    A time that changes with the level has an unknown formula. So has a negative time with
    a minimum of 0 or more.
    """
    if int(time.get("PerLevel", 0)):
        return NO_CAST_DATA
    if int(time["Base"]) >= 0:
        return 0
    return NEGATIVE_TIME if int(time["Minimum"]) < 0 else NO_CAST_DATA


def spell_flags(client, tables):
    """The flags of all spells of the client."""
    without_row = effect_rows(tables)
    time_flags = {key: time_flag(row) for key, row in tables.by_id("SpellCastTimes").items()}
    flags = {spell: NO_CAST_DATA for spell in tables.by_id("SpellName")}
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
    if client in MAINLINE_BUILDS:
        for spell, line in mainline_flags(tables).items():
            flags[spell] |= line
    return flags


def write_client(client, cache):
    """Write the records and return their provenance."""
    tables = Tables(client, cache)
    records = [
        spell << FLAG_BITS | flags
        for spell, flags in sorted(spell_flags(client, tables).items())
        if flags
    ]
    data = struct.pack(f"<{len(records)}I", *records)
    (ROOT / f"data/blizzard/spell_cast_rows/{client}.bin").write_bytes(data)
    print(client, len(records), "spells,", len(data), "bytes")
    sources = {f"{name} sha256": digest for name, digest in sorted(tables.used.items())}
    return {"build": tables.build, "rows": len(records), "sha256": hashlib.sha256(data).hexdigest(), **sources}


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("cache", help="directory of the DB2 CSV files; missing files are downloaded")
    cache = parser.parse_args().cache
    folder = ROOT / "data/blizzard/spell_cast_rows"
    folder.mkdir(exist_ok=True)
    provenance = {client: write_client(client, cache) for client in (*BUILDS, *MAINLINE_BUILDS)}
    (folder / "provenance.json").write_text(json.dumps(provenance, indent=2) + "\n")


if __name__ == "__main__":
    main()
