"""Generate data/shapeshift_forms/<client>.tsv: the spells of the stance bar.

docs/specs/shapeshift-forms.md has the rules. Anniversary reads the Era table.
Columns: spell ID, order on the bar, SpellShapeshiftForm ID (0 for an aura or seal without
a form), action bar offset of the form, 1 if a second cast leaves the form (INFERRED: 0
without a form, a second cast of an aura or seal keeps it), the spell that
this spell replaces (0 for none), and 1 if the spell shows a buff.
"""

import argparse
from pathlib import Path

from classic_db2 import Tables

FOLDER = Path(__file__).resolve().parent.parent / "data/shapeshift_forms"
CLIENTS = ("era", "wrath", "mists", "wowforever")
SHAPESHIFT_AURA = 36
# SpellMisc.Attributes_2: on the stance bar without a form.
ON_STANCE_BAR = 0x10
# SpellMisc.Attributes_1: the aura does not show in the buff list.
HIDDEN_AURA = 0x10000000
# SpellShapeshiftForm.Flags: a second cast keeps the form.
NOT_TOGGLEABLE = 0x2


def forms_of_spells(tables):
    return {
        int(row["SpellID"]): int(row["EffectMiscValue_0"])
        for row in tables.rows("SpellEffect")
        if int(row["EffectAura"]) == SHAPESHIFT_AURA and row["DifficultyID"] == "0"
    }


def stance_bar_spells(tables):
    return {
        int(row["SpellID"])
        for row in tables.rows("SpellMisc")
        if int(row["Attributes_2"]) & ON_STANCE_BAR and row["DifficultyID"] == "0"
    }


def hidden_auras(tables):
    return {
        int(row["SpellID"])
        for row in tables.rows("SpellMisc")
        if int(row["Attributes_1"]) & HIDDEN_AURA and row["DifficultyID"] == "0"
    }


def replaced_spells(tables):
    """The spells that a player can learn, each with the spell that it replaces or 0."""
    replaced = {}
    for row in tables.rows("SkillLineAbility"):
        spell = int(row["Spell"])
        replaced[spell] = int(row["SupercedesSpell"]) or replaced.get(spell, 0)
    if tables.client == "mists":
        for row in tables.rows("SpecializationSpells"):
            spell = int(row["SpellID"])
            replaced[spell] = int(row["OverridesSpellID"]) or replaced.get(spell, 0)
    return replaced


def bar_offset(record):
    """A form with preset spells shows them instead of a bonus bar."""
    presets = [record[name] for name in record if name.startswith("PresetSpellID")]
    return 0 if any(int(spell) for spell in presets) else int(record["BonusActionBar"])


def form_rows(tables):
    forms = forms_of_spells(tables)
    records = tables.by_id("SpellShapeshiftForm")
    order = {int(row["SpellID"]): int(row["StanceBarOrder"]) for row in tables.rows("SpellShapeshift")}
    replaced = replaced_spells(tables)
    hidden = hidden_auras(tables)
    for spell in sorted((forms.keys() | stance_bar_spells(tables)) & replaced.keys()):
        form = forms.get(spell, 0)
        record = records.get(form)
        offset = bar_offset(record) if record else 0
        toggles = int(record is not None and not int(record["Flags"]) & NOT_TOGGLEABLE)
        yield spell, order.get(spell, 0), form, offset, toggles, replaced[spell], int(spell not in hidden)


def write_client(client, cache):
    tables = Tables(client, cache)
    rows = ["\t".join(map(str, row)) for row in form_rows(tables)]
    title = "Stance bar spells: spell, order, form, bar offset, second cast leaves, replaced spell, shows a buff"
    (FOLDER / f"{client}.tsv").write_text("\n".join(tables.header(title) + rows) + "\n")
    print(client, len(rows), "spells")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("cache", help="directory of the downloaded tables")
    cache = parser.parse_args().cache
    FOLDER.mkdir(parents=True, exist_ok=True)
    for client in CLIENTS:
        write_client(client, cache)
