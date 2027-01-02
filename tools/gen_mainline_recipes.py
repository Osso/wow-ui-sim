#!/usr/bin/env python3
"""Generate data/blizzard/professions/{retail,ptr}.tsv: the Blacksmithing recipes of the character.

Usage: python3 tools/gen_mainline_recipes.py CACHE_DIR

RECIPES selects the recipes. All values come from the DB2 tables of the client.

An `R` row is a recipe: spell ID, name, trade skill category, yellow rank, grey
rank, skill-ups, output item, output quantity, `item:count` reagents, skill line of
the skill-up (0: the line of the ability), spell focus, output items by quality (empty
without quality tiers). The reagents
are those of the spell, then the basic reagent slots in slot order. An item with
quality tiers is the lowest tier. A `C` row is a category of a recipe, a parent of it,
or a category of Mining: ID, parent, order, name, skill line, progress bar (1 or 0).
"""

import hashlib
import json
import sys
from pathlib import Path

from classic_db2 import MINING, Tables, category_rows, profession_categories

OUTPUT = Path(__file__).resolve().parents[1] / "data/blizzard/professions"
CLIENTS = ("retail", "ptr")
BLACKSMITHING = "164"
RECIPES = (
    2660, 2662, 29545, 29547, 52567, 52568, 76178, 76179, 122568, 122569, 171690, 171691,
    182928, 182929, 253110, 253112, 307611, 307663, 365729, 365730, 438914, 438915, 1229598,
    1229599, 450224, 450221, 450228, 450220, 450231, 450234, 450216, 450217, 450291, 450285,
)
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
        self.abilities = {
            int(row["Spell"]): row
            for row in tables.rows("SkillLineAbility")
            if row["SkillLine"] == BLACKSMITHING
        }
        self.names = tables.by_id("SpellName")
        self.effects = grouped(tables.rows("SpellEffect"), "SpellID")
        self.reagents = tables.by_id("SpellReagents", "SpellID")
        self.crafting = tables.by_id("CraftingData")
        focus = tables.by_id("SpellFocusObject")
        self.focus = {
            int(row["SpellID"]): focus[int(row["RequiresSpellFocus"])]["Name_lang"]
            for row in tables.rows("SpellCastingRequirements")
            if int(row["RequiresSpellFocus"]) in focus
        }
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
        return self.tier_items(crafting_data)[0]

    def tier_items(self, crafting_data):
        """The items of the output, from the lowest quality to the highest."""
        tiers = (int(row["ItemID"]) for row in self.output_tiers.get(crafting_data, ()))
        return sorted(tiers, key=lambda tier: int(self.item_tiers[tier]["CraftingQualityID"]))

    def quality_items(self, spell):
        for effect in self.effects[spell]:
            if effect["Effect"] == CRAFT_ITEM_EFFECT:
                return self.tier_items(int(effect["EffectMiscValue_0"]))
        return []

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

    def category(self, spell):
        return int(self.abilities[spell]["TradeSkillCategoryID"])

    def row(self, spell):
        item, quantity = self.output(spell)
        reagents = [*self.spell_reagents(spell), *self.slot_reagents(spell)]
        if not (item and quantity and reagents):
            raise ValueError(f"recipe {spell}: incomplete table data")
        pairs = ",".join(f"{item}:{count}" for item, count in reagents)
        name = self.names[spell]["Name_lang"]
        ability = self.abilities[spell]
        fields = (
            spell,
            name,
            self.category(spell),
            ability["TrivialSkillLineRankLow"],
            ability["TrivialSkillLineRankHigh"],
            ability["NumSkillUps"],
            item,
            quantity,
            pairs,
            ability["SkillupSkillLineID"],
            self.focus.get(spell, ""),
            ",".join(map(str, self.quality_items(spell))),
        )
        return "\t".join(["R", *map(str, fields)])


def generate(client, cache):
    tables = Tables(client, cache)
    recipes = Recipes(tables)
    category_ids = [recipes.category(spell) for spell in RECIPES]
    category_ids += profession_categories(tables, MINING)
    categories = list(category_rows(tables, category_ids))
    rows = categories + [recipes.row(spell) for spell in RECIPES]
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
    print(client, len(RECIPES), "recipes", len(categories), "categories")


if __name__ == "__main__":
    for name in CLIENTS:
        generate(name, sys.argv[1])
