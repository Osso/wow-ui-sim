#!/usr/bin/env python3
"""Write what the recipe items make: `data/blizzard/recipe_products/CLIENT.tsv`.

Usage: gen_recipe_products.py CACHE_DIR

A row has the recipe item, the item that its spell creates, and the reagents, sorted by recipe item. A reagent is
`item:count`, or `name:count` for a currency and for a required slot; "|" separates them.
PTR has the rows of Retail; the program checks this. INFERRED: an item with qualities shows the lowest one, and the
flag 4 marks a required slot. Forever has no readable crafting tables: only the items of `SpellReagents`.
"""

import argparse
import json

from gen_item_effect_texts import CREATES_ITEM, LEARN, ROOT, ROW, write_rows
from gen_item_use import effect_build
from gen_mainline_recipes import BASIC_REAGENT, Recipes, grouped
from classic_db2 import Tables

OUTPUT = ROOT / "data/blizzard/recipe_products"
MODIFYING_REAGENT = "0"
REQUIRED_SLOT = 4


def taught_spells(client):
    """The first spell that each item teaches."""
    source = (ROOT / f"crates/sim-data-profile/data/blizzard/item_effects_{client}.rs").read_text()
    effects = [tuple(map(int, row)) for row in ROW.findall(source)]
    taught = {}
    for item, effect, spell, trigger, slot in sorted(effects, key=lambda row: (row[0], row[4], row[1])):
        if trigger == LEARN:
            taught.setdefault(item, spell)
    return taught


def created_items(tables):
    """The item that each spell creates, without the table `CraftingData`."""
    effects = [row for row in tables.rows("SpellEffect") if row["Effect"] in CREATES_ITEM]
    effects.sort(key=lambda row: int(row["EffectIndex"]), reverse=True)
    return {int(row["SpellID"]): int(row["EffectItemType"]) for row in effects}


class SimpleRecipes:
    """The recipes of a client without the crafting tables."""

    def __init__(self, tables):
        self.created = created_items(tables)
        self.reagents = tables.by_id("SpellReagents", "SpellID")

    def product(self, spell):
        return self.created.get(spell)

    def entries(self, spell):
        return Recipes.spell_reagents(self, spell)


class CraftedRecipes(Recipes):
    """Adds the currencies and the required slots."""

    def __init__(self, tables):
        super().__init__(tables)
        self.currency_rows = grouped(tables.rows("SpellReagentsCurrency"), "SpellID")
        self.currencies = tables.by_id("CurrencyTypes")

    def product(self, spell):
        created = any(row["Effect"] in CREATES_ITEM for row in self.effects.get(spell, ()))
        try:
            return self.output(spell)[0] if created else None
        except (KeyError, IndexError):  # the crafting row has no item
            return None

    def entries(self, spell):
        yield from self.spell_reagents(spell)
        for row in self.currency_rows.get(spell, ()):
            if currency := self.currencies.get(int(row["CurrencyTypesID"])):
                yield currency["Name_lang"], int(row["CurrencyCount"])
        for row in sorted(self.spell_slots.get(spell, ()), key=lambda row: int(row["Slot"])):
            slot = self.slots.get(int(row["ModifiedCraftingReagentSlotID"]), {"ReagentType": None})
            if slot["ReagentType"] == BASIC_REAGENT:
                yield self.slot_item(int(slot["ID"])), int(row["ReagentCount"])
            elif slot["ReagentType"] == MODIFYING_REAGENT and int(slot["Flags"]) & REQUIRED_SLOT:
                yield slot["Name_lang"], int(row["ReagentCount"])


def product_rows(tables, recipes, taught):
    items = tables.by_id("ItemSparse")
    for item, spell in sorted(taught.items()):
        if (product := recipes.product(spell)) in items:
            entries = (f"{name}:{count}" for name, count in recipes.entries(spell) if count)
            yield item, product, "|".join(entries)


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("cache", metavar="CACHE_DIR")
    cache = parser.parse_args().cache
    OUTPUT.mkdir(exist_ok=True)
    rows, provenance = {}, {}
    for client in ("retail", "ptr", "wowforever"):
        tables = Tables(client, cache, effect_build(client))
        recipes = (SimpleRecipes if client == "wowforever" else CraftedRecipes)(tables)
        rows[client] = list(product_rows(tables, recipes, taught_spells(client)))
        provenance[client] = {"build": tables.build, "sha256": dict(sorted(tables.used.items()))}
        print(client, len(rows[client]))
    if rows["ptr"] != rows["retail"]:
        raise ValueError("PTR has other recipes than Retail")
    for client in ("retail", "wowforever"):
        write_rows(OUTPUT / f"{client}.tsv", rows[client])
    (OUTPUT / "provenance.json").write_text(json.dumps(provenance, indent=2, sort_keys=True) + "\n")


if __name__ == "__main__":
    main()
