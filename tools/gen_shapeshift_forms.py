"""Generate data/shapeshift_forms/<client>.tsv: the spells of the stance bar.

docs/specs/shapeshift-forms.md has the rules. Anniversary reads the Era table.
Columns: spell ID, order on the bar, SpellShapeshiftForm ID (0 for an aura or seal without
a form), action bar offset of the form, 1 if the spell has an active icon (then a click on
the active spell cancels it), 1 if the client refuses to cancel the form, the spell that
this spell replaces (0 for none), and 1 if the spell shows a buff.

needed_forms.tsv: client, spell ID, SpellShapeshift.ShapeshiftMask and the names of these forms
for the spells of the spellbooks that need a form, and for Prowl. Bit 0 is form 1. A spell without a row needs none.
Passive spells and spells that can be cast without a form are left out.

freed_spells.tsv: client, aura and the spells of needed_forms.tsv that need no form while the player has the aura.
"""

import argparse
from pathlib import Path

from classic_db2 import Tables
from raw_spell_texts import book_spells

FOLDER = Path(__file__).resolve().parent.parent / "data/shapeshift_forms"
CLIENTS = ("era", "wrath", "mists", "wowforever")
# Their stance bar is a scenario list; only Prowl is read.
SCENARIO_CLIENTS = ("retail", "ptr")
# The ranks of Prowl. The spell sets no form.
PROWL = (5215, 6783, 9913)
SHAPESHIFT_AURA = 36
# The spells of the class mask need no form: Shadow Dance, Fluid Form, Warbringer.
IGNORE_SHAPESHIFT_AURA = 275
# SpellMisc.Attributes_0: not cast by the player.
PASSIVE = 0x40
# SpellMisc.Attributes_2: the player can cast the spell without a form (INFERRED from public emulator sources).
CAST_WITHOUT_FORM = 0x80000
# SpellMisc.Attributes_2: on the stance bar without a form.
ON_STANCE_BAR = 0x10
# SpellMisc.Attributes_1: the aura does not show in the buff list.
HIDDEN_AURA = 0x10000000
# SpellShapeshiftForm.Flags: the client does not cancel the form.
NOT_CANCELABLE = 0x2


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


def spells_with_active_icon(tables):
    return {
        int(row["SpellID"])
        for row in tables.rows("SpellMisc")
        if int(row["ActiveIconFileDataID"]) and row["DifficultyID"] == "0"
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
    toggles = spells_with_active_icon(tables)
    for spell in sorted((forms.keys() | stance_bar_spells(tables)) & replaced.keys()):
        form = forms.get(spell, 0)
        record = records.get(form)
        offset = bar_offset(record) if record else 0
        is_refused = record is not None and int(record["Flags"]) & NOT_CANCELABLE != 0
        flags = int(spell in toggles), int(is_refused)
        yield spell, order.get(spell, 0), form, offset, *flags, replaced[spell], int(spell not in hidden)


def write_client(client, cache):
    tables = Tables(client, cache)
    forms = list(form_rows(tables))
    rows = ["\t".join(map(str, row)) for row in forms]
    title = "Stance bar spells: spell, order, form, bar offset, active icon, cancel refused, replaced spell, shows a buff"
    (FOLDER / f"{client}.tsv").write_text("\n".join(tables.header(title) + rows) + "\n")
    print(client, len(rows), "spells")
    return needed_form_rows(tables)


def spells_without_a_needed_form(tables):
    return {
        int(row["SpellID"])
        for row in tables.rows("SpellMisc")
        if row["DifficultyID"] == "0"
        and (int(row["Attributes_0"]) & PASSIVE or int(row["Attributes_2"]) & CAST_WITHOUT_FORM)
    }


def needed_form_rows(tables):
    records = tables.by_id("SpellShapeshiftForm")
    spells = (book_spells(tables.client) | set(PROWL)) - spells_without_a_needed_form(tables)
    for row in tables.rows("SpellShapeshift"):
        spell = int(row["SpellID"])
        # ShapeshiftMask_1 (forms from 33) is 0 for all these spells.
        mask = int(row["ShapeshiftMask_0"])
        if spell in spells and mask:
            names = (records[bit + 1]["Name_lang"] for bit in range(32) if mask >> bit & 1)
            yield tables.client, spell, mask, ", ".join(names)


def class_mask(row, column):
    return sum((int(row[f"{column}_{word}"]) & 0xFFFFFFFF) << 32 * word for word in range(4))


def freed_spell_rows(tables, needed):
    classes = {int(row["SpellID"]): row for row in tables.rows("SpellClassOptions")}
    freed = {}
    for effect in tables.rows("SpellEffect"):
        aura = int(effect["SpellID"])
        if int(effect["EffectAura"]) != IGNORE_SHAPESHIFT_AURA or effect["DifficultyID"] != "0" or aura not in classes:
            continue
        family, mask = classes[aura]["SpellClassSet"], class_mask(effect, "EffectSpellClassMask")
        for spell in needed & classes.keys():
            options = classes[spell]
            if options["SpellClassSet"] == family and class_mask(options, "SpellClassMask") & mask:
                freed.setdefault(aura, set()).add(spell)
    for aura, spells in freed.items():
        yield tables.client, aura, ",".join(map(str, sorted(spells)))


def write_freed_spells(needed, cache):
    rows = []
    for client in CLIENTS + SCENARIO_CLIENTS:
        spells = {row[1] for row in needed if row[0] == client}
        rows.extend(freed_spell_rows(Tables(client, cache), spells))
    title = "# Auras that free spells from their needed form: client, aura, spells"
    lines = ["\t".join(map(str, row)) for row in sorted(rows)]
    (FOLDER / "freed_spells.tsv").write_text("\n".join([title] + lines) + "\n")


def write_needed_forms(rows):
    title = "# Spells of the books that need a form: client, spell, mask of forms (bit 0 is form 1), names"
    lines = ["\t".join(map(str, row)) for row in sorted(rows)]
    (FOLDER / "needed_forms.tsv").write_text("\n".join([title] + lines) + "\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("cache", help="directory of the downloaded tables")
    cache = parser.parse_args().cache
    FOLDER.mkdir(parents=True, exist_ok=True)
    needed = [row for client in CLIENTS for row in write_client(client, cache)]
    for client in SCENARIO_CLIENTS:
        needed.extend(needed_form_rows(Tables(client, cache)))
    write_needed_forms(needed)
    write_freed_spells(needed, cache)
