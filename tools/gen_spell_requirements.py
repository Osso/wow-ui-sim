#!/usr/bin/env python3
"""Write the tools, the worn items and the reagents that a spell needs: `data/blizzard/spell_requirements/`.

Usage: gen_spell_requirements.py CACHE_DIR [CLIENT...]

The files are sorted by spell and have the columns of `item_effect_texts.rs`. `docs/specs/tooltip-spell-requirements.md`
has the rules.

- `CLIENT-tools.tsv`: spell, needs, names. A need is `ITEM:COUNT`, or `cID` for a tool category. The needs are separated
  by a space, the names by `|`, in the same order;
- `CLIENT-categories.tsv`: tool category, an empty column, its items, separated by a space. One of them is enough;
- `CLIENT-reagents.tsv`: the same columns. Retail, PTR and Forever have no such row, so they have no file;
- `CLIENT-worn.tsv`: spell, `CLASS:MASK` with the mask of the item subclasses, names;
- `CLIENT-item-targets.tsv`: a spell with an item as its target, `CLASS:SUBCLASSES:SLOTS`, `enchant` or an empty
  column. The masks have a bit for each item subclass and for each inventory type; class -1 and mask 0 take each item.

A spell with an item as its target, such as an enchantment, has no row in `CLIENT-worn.tsv`: it needs no worn item.
Anniversary reads the Era files.
"""

import argparse
import json
from pathlib import Path

from classic_db2 import Tables
from gen_item_effect_texts import write_rows

OUTPUT = Path(__file__).resolve().parent.parent / "data/blizzard/spell_requirements"
BUILDS = {
    "retail": "12.1.5.70783",
    "ptr": "12.1.7.70493",
    "wowforever": "1.60.1.71619",
    "mists": "5.5.4.70268",
    "era": "1.15.9.70003",
    "wrath": "3.4.3.54261",
}
# SpellTargetRestrictions.Targets: the target is an item.
ITEM_TARGET = 0x10
# SpellEffect.Effect: enchant an item for ever, for a time, or with a prismatic socket.
ENCHANT_EFFECTS = {"53", "54", "156"}
WITH_REAGENTS = ("mists", "era", "wrath")


def tools_of_categories(tables):
    """`(category, "", items)` of each tool category. A tool with more bits of the same type also fits."""
    categories = tables.by_id("TotemCategory")
    kinds = {key: (row["TotemCategoryType"], int(row["TotemCategoryMask"])) for key, row in categories.items()}
    found = {key: [] for key in kinds}
    for row in tables.rows("ItemSparse"):
        own = kinds.get(int(row["TotemCategoryID"]))
        if own is None:
            continue
        for key, (kind, mask) in kinds.items():
            if own[0] == kind and own[1] & mask == mask:
                found[key].append(int(row["ID"]))
    return [(key, "", " ".join(map(str, items))) for key, items in found.items()]


def needs_row(spell, needs):
    """`needs`: `(need, name)` of each need."""
    return spell, " ".join(need for need, _ in needs), "|".join(name for _, name in needs)


def tool_rows(tables, names):
    categories = tables.by_id("TotemCategory")
    for row in tables.rows("SpellTotems"):
        items = [int(row[f"Totem_{place}"]) for place in range(2)]
        needs = [(f"{item}:1", names[item]) for item in items if item in names]
        wanted = [int(row[f"RequiredTotemCategoryID_{place}"]) for place in range(2)]
        needs += [(f"c{key}", categories[key]["Name_lang"]) for key in wanted if key in categories]
        if needs:
            yield needs_row(int(row["SpellID"]), needs)


def reagent_rows(tables, names):
    for row in tables.rows("SpellReagents"):
        found = [(int(row[f"Reagent_{place}"]), int(row[f"ReagentCount_{place}"])) for place in range(8)]
        needs = [(f"{item}:{count}", names[item]) for item, count in found if item in names and count > 0]
        if needs:
            yield needs_row(int(row["SpellID"]), needs)


def spells_for_items(tables):
    return {row["SpellID"] for row in tables.rows("SpellTargetRestrictions") if int(row["Targets"]) & ITEM_TARGET}


def item_target_rows(tables):
    for_items = spells_for_items(tables)
    enchants = {row["SpellID"] for row in tables.rows("SpellEffect") if row["Effect"] in ENCHANT_EFFECTS} & for_items
    masks = {}
    for row in tables.rows("SpellEquippedItems"):
        found = int(row["EquippedItemClass"]), int(row["EquippedItemSubclass"]), int(row["EquippedItemInvTypes"])
        if row["SpellID"] in for_items:
            masks.setdefault(row["SpellID"], found)
    for spell in masks.keys() | enchants:
        item_class, *bits = masks.get(spell, (-1, 0, 0))
        fits = ":".join(map(str, [item_class, *(mask & 0xFFFFFFFF for mask in bits)]))
        yield int(spell), fits, "enchant" if spell in enchants else ""


def worn_rows(tables):
    groups = {(row["ClassID"], int(row["Mask"])): row["Name_lang"] for row in tables.rows("ItemSubClassMask")}
    kinds = {}
    for row in tables.rows("ItemSubClass"):
        name = row["VerboseName_lang"] or row["DisplayName_lang"]
        kinds.setdefault(row["ClassID"], {})[int(row["SubClassID"])] = name
    for_items = spells_for_items(tables)
    for row in tables.rows("SpellEquippedItems"):
        item_class, mask = row["EquippedItemClass"], int(row["EquippedItemSubclass"])
        if int(item_class) < 0 or mask <= 0 or row["SpellID"] in for_items:
            continue
        own = kinds.get(item_class, {})
        listed = [name for bit, name in sorted(own.items()) if mask >> bit & 1 and name]
        if name := groups.get((item_class, mask)) or ", ".join(listed):
            yield int(row["SpellID"]), f"{item_class}:{mask}", name


def write_client(client, cache):
    tables = Tables(client, cache, BUILDS[client])
    names = {int(row["ID"]): row["Display_lang"] for row in tables.rows("ItemSparse")}
    files = {"tools": tool_rows(tables, names), "categories": tools_of_categories(tables), "worn": worn_rows(tables)}
    files["item-targets"] = item_target_rows(tables)
    if client in WITH_REAGENTS:
        files["reagents"] = reagent_rows(tables, names)
    counts = {}
    for name, rows in files.items():
        # A spell can have a row for each difficulty; the first one counts.
        by_spell = {}
        for row in rows:
            by_spell.setdefault(row[0], row)
        write_rows(OUTPUT / f"{client}-{name}.tsv", sorted(by_spell.values()))
        counts[name] = len(by_spell)
    print(client, counts)
    return {
        "build": tables.build,
        "source": "https://wago.tools/db2",
        "sha256": dict(sorted(tables.used.items())),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("cache", metavar="CACHE_DIR")
    parser.add_argument("clients", metavar="CLIENT", nargs="*", help=", ".join(BUILDS))
    args = parser.parse_args()
    if unknown := set(args.clients) - set(BUILDS):
        parser.error(f"unknown client: {', '.join(sorted(unknown))}")
    OUTPUT.mkdir(exist_ok=True)
    path = OUTPUT / "provenance.json"
    provenance = json.loads(path.read_text()) if path.exists() else {}
    for client in args.clients or BUILDS:
        provenance[client] = write_client(client, args.cache)
    path.write_text(json.dumps(provenance, indent=2, sort_keys=True) + "\n")


if __name__ == "__main__":
    main()
