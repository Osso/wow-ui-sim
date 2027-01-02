#!/usr/bin/env python3
"""Write what the recipe items make: `data/recipe_products/CLIENT.tsv`.

Usage: gen_recipe_products.py CACHE_DIR

A row has the recipe item, the item that its spell creates, and the reagents as `item:count`, sorted by recipe item.
PTR has the rows of Retail; the program checks this. INFERRED: an item with qualities shows the lowest one. Forever has
no readable table `CraftingData`, and no spell of it creates an item by that table.
"""

import argparse
import json

from gen_item_effect_texts import CREATES_ITEM, LEARN, ROOT, ROW, write_rows
from gen_item_use import effect_build
from classic_db2 import Tables

OUTPUT = ROOT / "data/recipe_products"
CRAFT_ITEM = "288"
REAGENT_PLACES = range(8)


def taught_spells(client):
    """The first spell that each item teaches."""
    source = (ROOT / f"crates/sim-data-profile/data/item_effects_{client}.rs").read_text()
    effects = [tuple(map(int, row)) for row in ROW.findall(source)]
    taught = {}
    for item, effect, spell, trigger, slot in sorted(effects, key=lambda row: (row[0], row[4], row[1])):
        if trigger == LEARN:
            taught.setdefault(item, spell)
    return taught


def crafted_items(tables):
    """The item of each `CraftingData` row."""
    lowest = {}
    for row in sorted(tables.rows("CraftingDataItemQuality"), key=lambda row: int(row["ID"])):
        lowest.setdefault(row["CraftingDataID"], int(row["ItemID"]))
    return {row["ID"]: int(row["CraftedItemID"]) or lowest.get(row["ID"], 0) for row in tables.rows("CraftingData")}


def created_items(tables):
    """The item that each spell creates."""
    effects = [row for row in tables.rows("SpellEffect") if row["Effect"] in CREATES_ITEM]
    crafted = crafted_items(tables) if any(row["Effect"] == CRAFT_ITEM for row in effects) else {}
    created = {}
    for row in sorted(effects, key=lambda row: int(row["EffectIndex"])):
        by_table = row["Effect"] == CRAFT_ITEM
        item = crafted.get(row["EffectMiscValue_0"], 0) if by_table else int(row["EffectItemType"])
        created.setdefault(int(row["SpellID"]), item)
    return created


def reagent_list(row):
    pairs = [(row[f"Reagent_{place}"], row[f"ReagentCount_{place}"]) for place in REAGENT_PLACES]
    return " ".join(f"{item}:{count}" for item, count in pairs if int(item) > 0 and int(count) > 0)


def product_rows(tables, taught):
    created = created_items(tables)
    reagents = {int(row["SpellID"]): reagent_list(row) for row in tables.rows("SpellReagents")}
    items = tables.by_id("ItemSparse")
    for item, spell in sorted(taught.items()):
        if (product := created.get(spell)) in items:
            yield item, product, reagents.get(spell, "")


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("cache", metavar="CACHE_DIR")
    cache = parser.parse_args().cache
    OUTPUT.mkdir(exist_ok=True)
    rows, provenance = {}, {}
    for client in ("retail", "ptr", "wowforever"):
        tables = Tables(client, cache, effect_build(client))
        rows[client] = list(product_rows(tables, taught_spells(client)))
        provenance[client] = {"build": tables.build, "sha256": dict(sorted(tables.used.items()))}
        print(client, len(rows[client]))
    if rows["ptr"] != rows["retail"]:
        raise ValueError("PTR has other recipes than Retail")
    for client in ("retail", "wowforever"):
        write_rows(OUTPUT / f"{client}.tsv", rows[client])
    (OUTPUT / "provenance.json").write_text(json.dumps(provenance, indent=2, sort_keys=True) + "\n")


if __name__ == "__main__":
    main()
