"""Generate data/blizzard/shapeshift_forms/<client>.tsv: the spells of the stance bar.

docs/specs/shapeshift-forms.md has the rules. Anniversary reads the Era table.
Columns: spell ID, order on the bar, SpellShapeshiftForm ID (0 for an aura or seal without
a form), action bar offset of the form, 1 if the spell has an active icon (then a click on
the active spell cancels it), 1 if the client refuses to cancel the form, the spell that
this spell replaces (0 for none), and 1 if the spell shows a buff.

needed_forms.tsv: client, spell ID, mask of the forms in which the client casts the spell, 1 if it also casts it without
a form, and the names of the needed forms (SpellShapeshift.ShapeshiftMask). Bit 0 is form 1. The file has the spells of
the spellbooks that need a form, and Prowl. A spell without a row needs none.

refused_in_forms.tsv: client, mask of forms, and the spells that the client does not cast in these forms: the forms of
SpellShapeshift.ShapeshiftExclude, and each real shape for a spell that is not for shapeshifted players.

Both files leave out passive spells and spells that pass the check of the form in every form.

freed_spells.tsv: client, aura and the spells of the two files that pass the check while the player has the aura.
"""

import argparse
from pathlib import Path

from classic_db2 import Tables
from raw_spell_texts import book_spells

FOLDER = Path(__file__).resolve().parent.parent / "data/blizzard/shapeshift_forms"
CLIENTS = ("era", "wrath", "mists", "wowforever")
# Their stance bar is a scenario list; only Prowl is read.
SCENARIO_CLIENTS = ("retail", "ptr")
# The ranks of Prowl. The spell sets no form.
PROWL = (5215, 6783, 9913)
SHAPESHIFT_AURA = 36
ALL_FORMS = 0xFFFFFFFF
# The spells of the class mask need no form: Shadow Dance, Fluid Form, Warbringer.
IGNORE_SHAPESHIFT_AURA = 275
# SpellMisc.Attributes_0: not cast by the player.
PASSIVE = 0x40
# SpellMisc.Attributes_0: not in a real shape without a needed form (answer 500, 2).
NOT_SHAPESHIFTED = 0x10000
# SpellMisc.Attributes_2: the player can also cast the spell without a form, or in a form that counts as none.
CAST_WITHOUT_FORM = 0x80000
# SpellMisc.Attributes_13: no check of the form.
CAST_IN_EVERY_FORM = 0x40000
# SpellShapeshiftForm.Flags: the form counts as no form, as a stance or Shadowform (answer 500, 2).
STANCE = 0x1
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


def attributes_of_checked_spells(tables):
    """SpellMisc rows of the active spells of the books that have a check of the form."""
    spells = book_spells(tables.client) | set(PROWL)
    return {
        int(row["SpellID"]): row
        for row in tables.rows("SpellMisc")
        if row["DifficultyID"] == "0"
        and int(row["SpellID"]) in spells
        and not int(row["Attributes_0"]) & PASSIVE
        and not int(row.get("Attributes_13", 0)) & CAST_IN_EVERY_FORM
    }


def form_masks(tables, column):
    # The second word (forms from 33) has a bit for one Retail spell only, and the simulator has no such form.
    return {int(row["SpellID"]): int(row[f"{column}_0"]) & ALL_FORMS for row in tables.rows("SpellShapeshift")}


def stance_mask(tables):
    records = tables.by_id("SpellShapeshiftForm")
    return sum(1 << form - 1 for form, row in records.items() if form <= 32 and int(row["Flags"]) & STANCE)


def needed_form_rows(tables):
    records = tables.by_id("SpellShapeshiftForm")
    needed = form_masks(tables, "ShapeshiftMask")
    stances = stance_mask(tables)
    for spell, misc in sorted(attributes_of_checked_spells(tables).items()):
        mask = needed.get(spell, 0)
        if mask:
            names = ", ".join(records[bit + 1]["Name_lang"] for bit in range(32) if mask >> bit & 1)
            is_free = int(misc["Attributes_2"]) & CAST_WITHOUT_FORM != 0
            yield tables.client, spell, mask | stances if is_free else mask, int(is_free), names


def refused_form_rows(tables):
    needed, excluded = form_masks(tables, "ShapeshiftMask"), form_masks(tables, "ShapeshiftExclude")
    shapes = ALL_FORMS & ~stance_mask(tables)
    spells = {}
    for spell, misc in sorted(attributes_of_checked_spells(tables).items()):
        # The client tests the excluded forms, then the needed forms, then the real shape (answer 500, 2).
        mask = excluded.get(spell, 0)
        if int(misc["Attributes_0"]) & NOT_SHAPESHIFTED:
            mask |= shapes & ~needed.get(spell, 0)
        if mask:
            spells.setdefault(mask, []).append(spell)
    for mask, group in spells.items():
        yield tables.client, mask, ",".join(map(str, group))


def class_mask(row, column):
    return sum((int(row[f"{column}_{word}"]) & 0xFFFFFFFF) << 32 * word for word in range(4))


def freed_spell_rows(tables, checked):
    classes = {int(row["SpellID"]): row for row in tables.rows("SpellClassOptions")}
    freed = {}
    for effect in tables.rows("SpellEffect"):
        aura = int(effect["SpellID"])
        if int(effect["EffectAura"]) != IGNORE_SHAPESHIFT_AURA or effect["DifficultyID"] != "0" or aura not in classes:
            continue
        family, mask = classes[aura]["SpellClassSet"], class_mask(effect, "EffectSpellClassMask")
        for spell in checked & classes.keys():
            options = classes[spell]
            if options["SpellClassSet"] == family and class_mask(options, "SpellClassMask") & mask:
                freed.setdefault(aura, set()).add(spell)
    for aura, spells in freed.items():
        yield tables.client, aura, ",".join(map(str, sorted(spells)))


def write_table(name, title, rows):
    lines = ["\t".join(map(str, row)) for row in sorted(rows)]
    (FOLDER / name).write_text("\n".join([f"# {title}"] + lines) + "\n")


def checked_spells(tables):
    refused = (spell for _, _, spells in refused_form_rows(tables) for spell in spells.split(","))
    return {row[1] for row in needed_form_rows(tables)} | set(map(int, refused))


def write_form_checks(clients):
    write_table(
        "needed_forms.tsv",
        "Spells of the books that need a form: client, spell, mask of forms (bit 0 is form 1), 1 if also without, names",
        (row for tables in clients for row in needed_form_rows(tables)),
    )
    write_table(
        "refused_in_forms.tsv",
        "Spells of the books that are not cast in some forms: client, mask of forms (bit 0 is form 1), spells",
        (row for tables in clients for row in refused_form_rows(tables)),
    )
    write_table(
        "freed_spells.tsv",
        "Auras that free spells from the check of the form: client, aura, spells",
        (row for tables in clients for row in freed_spell_rows(tables, checked_spells(tables))),
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("cache", help="directory of the downloaded tables")
    cache = parser.parse_args().cache
    FOLDER.mkdir(parents=True, exist_ok=True)
    for client in CLIENTS:
        write_client(client, cache)
    write_form_checks([Tables(client, cache) for client in CLIENTS + SCENARIO_CLIENTS])
