"""Generate data/blizzard/auto_place/<client>.bin, <client>.tsv and provenance.json for the clients with the stock intro animation.

The client puts a newly learned spell on the action bar. The rules are in
docs/specs/spell-auto-place.md.
<client>.bin: one bit for each spell ID, set for a spell that may be placed; bit 0 of
byte 0 is ID 0.
<client>.tsv: spell ID and page mask of the SpellActionBarPref rows; bit 0 is page 1. A third column
`flyout` marks a spell that is placed as its flyout.
"""

import argparse
import json
import re
from pathlib import Path

from classic_db2 import Tables

ROOT = Path(__file__).resolve().parent.parent
FOLDER = ROOT / "data/blizzard/auto_place"
# Anniversary reads the Era files. Wrath has no intro animation.
CLIENTS = ("era", "mists", "ptr", "retail", "wowforever")
# Tables that a client build does not have. Era then has page 1 for each spell.
ABSENT_TABLES = {
    "era": {"BattlePetSpecies", "GuildPerkSpells", "Mount", "SpellActionBarPref", "SpellFlyoutItem"},
    "wowforever": {"GuildPerkSpells"},
}
# Attributes that stop the placement: the column index and the bits.
EXCLUDED_ATTRIBUTES = {0: 0x40 | 0x80 | 0x20, 2: 0x10, 4: 0x8000, 7: 0x10000, 14: 0x40}
SHAPESHIFT_ALLOWED = 0x2
PLACES_ITS_FLYOUT = 0x40
SHAPESHIFT_AURA = 36
SKILL_STEP_EFFECT = 44
SKILL_EFFECT = 118
PROFESSION_CATEGORY = 11
GLYPH_LINE = 810
# The client reads the low 16 bits; no page is above 11.
PAGE_MASK = 0xFFFF


def optional_rows(tables, name):
    return [] if name in ABSENT_TABLES.get(tables.client, ()) else tables.rows(name)


def attribute(misc, index):
    return int(misc[f"Attributes_{index}"])


def excluded_by_attributes(tables):
    for misc in tables.rows("SpellMisc"):
        if misc["DifficultyID"] == "0":
            if any(attribute(misc, index) & bits for index, bits in EXCLUDED_ATTRIBUTES.items()):
                yield int(misc["SpellID"])


def later_ranks(tables):
    """Spells with a number above 1 in the subtext."""
    for row in tables.rows("Spell"):
        number = re.search(r"\d+", row["NameSubtext_lang"])
        if number and int(number[0]) > 1:
            yield int(row["ID"])


def spells_of_skill_lines(tables):
    lines = tables.by_id("SkillLine")
    for row in tables.rows("SkillLineAbility"):
        line = int(row["SkillLine"])
        if line == GLYPH_LINE or (line in lines and int(lines[line]["CategoryID"]) == PROFESSION_CATEGORY):
            yield int(row["Spell"])


def excluded_by_effects(tables):
    allowed_shapeshifts = {
        int(misc["SpellID"])
        for misc in tables.rows("SpellMisc")
        if misc["DifficultyID"] == "0" and attribute(misc, 2) & SHAPESHIFT_ALLOWED
    }
    lines = tables.by_id("SkillLine")
    for row in tables.rows("SpellEffect"):
        if row["DifficultyID"] != "0":
            continue
        spell, effect = int(row["SpellID"]), int(row["Effect"])
        line = lines.get(int(row["EffectMiscValue_0"])) if effect == SKILL_EFFECT else None
        if (
            effect == SKILL_STEP_EFFECT
            or (line and int(line["ParentTierIndex"]) > 0)
            or (int(row["EffectAura"]) == SHAPESHIFT_AURA and spell not in allowed_shapeshifts)
        ):
            yield spell


def flyout_spells(tables):
    """Spells of a flyout that are not placed themselves. Mists places none of them."""
    items = {int(row["SpellID"]) for row in optional_rows(tables, "SpellFlyoutItem")}
    return items if tables.client == "mists" else set()


def spells_placed_as_flyout(tables):
    """The later clients place the flyout of a spell with one attribute."""
    if tables.client == "mists":
        return set()
    items = {int(row["SpellID"]) for row in optional_rows(tables, "SpellFlyoutItem")}
    return {
        int(misc["SpellID"])
        for misc in tables.rows("SpellMisc")
        if int(misc["SpellID"]) in items and attribute(misc, 15) & PLACES_ITS_FLYOUT
    }


def placeable_spells(tables):
    spells = {int(row["ID"]) for row in tables.rows("SpellName")}
    spells.difference_update(
        excluded_by_attributes(tables),
        later_ranks(tables),
        spells_of_skill_lines(tables),
        excluded_by_effects(tables),
        flyout_spells(tables),
        (int(row["SpellID"]) for row in optional_rows(tables, "GuildPerkSpells")),
        (int(row["SourceSpellID"]) for row in optional_rows(tables, "Mount")),
        (int(row["SummonSpellID"]) for row in optional_rows(tables, "BattlePetSpecies")),
    )
    return spells


def write_client(client, cache):
    """Write the two files and return their provenance."""
    tables = Tables(client, cache)
    spells = placeable_spells(tables)
    bits = bytearray(max(spells) // 8 + 1)
    for spell in spells:
        bits[spell // 8] |= 1 << spell % 8
    (FOLDER / f"{client}.bin").write_bytes(bits)
    masks = {
        int(row["SpellID"]): int(row["PreferredActionBarMask"]) & PAGE_MASK
        for row in optional_rows(tables, "SpellActionBarPref")
    }
    flyouts = spells_placed_as_flyout(tables)
    rows = [
        f"{spell}\t{masks.get(spell, 0)}" + ("\tflyout" if spell in flyouts else "")
        for spell in sorted(masks.keys() | flyouts)
    ]
    header = tables.header(f"Preferred action bar pages of the {client} client: spell ID, page mask, flyout")
    (FOLDER / f"{client}.tsv").write_text("\n".join(header + rows) + "\n")
    print(client, len(spells), "spells,", len(masks), "masks")
    sources = {f"{name} sha256": digest for name, digest in sorted(tables.used.items())}
    return {"build": tables.build, "spells": len(spells), "masks": len(masks), **sources}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("cache", help="directory of the downloaded tables")
    cache = parser.parse_args().cache
    FOLDER.mkdir(parents=True, exist_ok=True)
    provenance = {client: write_client(client, cache) for client in CLIENTS}
    (FOLDER / "provenance.json").write_text(json.dumps(provenance, indent=2) + "\n")
