#!/usr/bin/env python3
"""Generate data/professions/{retail,ptr}.tsv: the Blacksmithing recipes of the character.

Usage: python3 tools/gen_mainline_recipes.py CACHE_DIR

RECIPES selects the recipes and their simulator category (`RECIPE_CATEGORIES` in
`profession_data.rs`). All other values come from the DB2 tables of the client.

A row is: category, spell ID, name, output item, output quantity, `item:count`
reagents. The reagents are those of the spell, then the basic reagent slots in
slot order. An item with quality tiers is the lowest tier.
"""

import hashlib
import json
import sys
from pathlib import Path

from classic_db2 import Tables

OUTPUT = Path(__file__).resolve().parents[1] / "data/professions"
CLIENTS = ("retail", "ptr")
RECIPES = {
    101: (2660, 2662),
    102: (29545, 29547),
    103: (52567, 52568),
    104: (76178, 76179),
    105: (122568, 122569),
    106: (171690, 171691),
    107: (182928, 182929),
    108: (253110, 253112),
    109: (307611, 307663),
    110: (365729, 365730),
    111: (438914, 438915),
    112: (1229598, 1229599),
    1: (450224, 450221, 450228, 450220),
    2: (450231, 450234),
    3: (450216, 450217),
    4: (450291, 450285),
}
CREATE_ITEM_EFFECTS = ("24", "157")
CRAFT_ITEM_EFFECT = "288"
BASIC_REAGENT = "1"


def grouped(rows, key):
    groups = {}
    for row in rows:
        groups.setdefault(int(row[key]), []).append(row)
    return groups


class Recipes:
    def __init__(self, tables):
        self.names = tables.by_id("SpellName")
        self.effects = grouped(tables.rows("SpellEffect"), "SpellID")
        self.reagents = tables.by_id("SpellReagents", "SpellID")
        self.crafting = tables.by_id("CraftingData")
        self.output_tiers = grouped(tables.rows("CraftingDataItemQuality"), "CraftingDataID")
        self.item_tiers = tables.by_id("ModifiedCraftingItem", "ItemID")
        self.spell_slots = grouped(tables.rows("ModifiedCraftingSpellSlot"), "SpellID")
        self.slots = tables.by_id("ModifiedCraftingReagentSlot")
        self.slot_categories = grouped(
            tables.rows("MCRSlotXMCRCategory"), "ModifiedCraftingReagentSlotID"
        )
        self.reagent_tiers = grouped(
            tables.rows("CraftingReagentQuality"), "ModifiedCraftingCategoryID"
        )

    def output(self, spell):
        """The created item and its quantity."""
        for effect in self.effects[spell]:
            quantity = int(float(effect["EffectBasePointsF"]))
            if effect["Effect"] in CREATE_ITEM_EFFECTS:
                return int(effect["EffectItemType"]), quantity
            if effect["Effect"] == CRAFT_ITEM_EFFECT:
                return self.crafted_item(int(effect["EffectMiscValue_0"])), quantity
        raise ValueError(f"recipe {spell} creates no item")

    def crafted_item(self, crafting_data):
        item = int(self.crafting[crafting_data]["CraftedItemID"])
        if item:
            return item
        tiers = (int(row["ItemID"]) for row in self.output_tiers[crafting_data])
        return min(tiers, key=lambda tier: int(self.item_tiers[tier]["CraftingQualityID"]))

    def spell_reagents(self, spell):
        row = self.reagents.get(spell)
        pairs = ((row[f"Reagent_{n}"], row[f"ReagentCount_{n}"]) for n in range(8)) if row else ()
        # A count of 0 is a reagent for recrafting only.
        return [(int(item), int(count)) for item, count in pairs if int(item) and int(count)]

    def slot_reagents(self, spell):
        rows = sorted(self.spell_slots.get(spell, ()), key=lambda row: int(row["Slot"]))
        for row in rows:
            # Slots without a row in the slot table have no reagent type.
            slot = self.slots.get(int(row["ModifiedCraftingReagentSlotID"]))
            if slot and slot["ReagentType"] == BASIC_REAGENT:
                yield self.slot_item(int(slot["ID"])), int(row["ReagentCount"])

    def slot_item(self, slot):
        category = min(self.slot_categories[slot], key=lambda row: int(row["_Order"]))
        tiers = self.reagent_tiers[int(category["ModifiedCraftingCategoryID"])]
        return int(min(tiers, key=lambda row: int(row["OrderIndex"]))["ItemID"])

    def row(self, category, spell):
        item, quantity = self.output(spell)
        reagents = [*self.spell_reagents(spell), *self.slot_reagents(spell)]
        if not (item and quantity and reagents):
            raise ValueError(f"recipe {spell}: incomplete table data")
        pairs = ",".join(f"{item}:{count}" for item, count in reagents)
        name = self.names[spell]["Name_lang"]
        return "\t".join(map(str, (category, spell, name, item, quantity, pairs)))


def generate(client, cache):
    tables = Tables(client, cache)
    recipes = Recipes(tables)
    rows = [recipes.row(category, spell) for category, spells in RECIPES.items() for spell in spells]
    text = "\n".join(rows) + "\n"
    (OUTPUT / f"{client}.tsv").write_text(text)
    provenance = {
        "build": tables.build,
        "source": "https://wago.tools/db2",
        "generator": "tools/gen_mainline_recipes.py",
        "csv_sha256": dict(sorted(tables.used.items())),
        "records": len(rows),
        "sha256": hashlib.sha256(text.encode()).hexdigest(),
    }
    (OUTPUT / f"{client}.provenance.json").write_text(json.dumps(provenance, indent=2) + "\n")
    print(client, len(rows), "recipes")


if __name__ == "__main__":
    for name in CLIENTS:
        generate(name, sys.argv[1])
