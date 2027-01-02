#!/usr/bin/env python3
"""Generate data/blizzard/professions/<client>.tsv: the recipes the simulated character knows.

Usage: python3 tools/gen_classic_professions.py CACHE_DIR

The character has Blacksmithing and Enchanting at SKILL_RANK. It knows every
recipe of those skills that needs no higher rank, turns grey at
MAX_TRIVIAL_LOW or earlier at the latest and is not taught by an item. A
trainer teaches the other recipes with a grey rank up to TRAINER_TRIVIAL_LOW:
trainer lists are server data, so this selection is a simulator scenario.

A `P` row is a profession: skill line ID and name. An `I` row is an item: ID,
name, icon, quality, item level, inventory type, subclass name, required level,
sell price, stack size, binding, class ID, subclass ID. An `R` row is a recipe: spell ID, skill line, yellow rank, grey rank, name, icon, created item
(0 for an enchantment), minimum made, maximum made, spell focus, tool item IDs,
`item:count` reagents, description, trade skill category, skill-ups and, if it is not the skill line of
the recipe, the skill line of the skill-up. A `T` row is
a recipe that the trainer teaches, with the fields of an `R` row. A `C` row is a
category of the known Blacksmithing recipes, a parent of it, or a category of Mining:
ID, parent, order, name, skill line, progress bar (1 or 0).
"""

from pathlib import Path

from classic_db2 import (
    MINING, BUILDS, SpellText, Tables,
    cache_argument, category_rows, profession_categories,
)

OUTPUT = Path(__file__).resolve().parents[1] / "data/blizzard/professions"
BLACKSMITHING = 164
ENCHANTING = 333
# Skill lines and the rank of the character in them (`START_RANKS` in skill_lines.rs).
SKILL_RANKS = {BLACKSMITHING: 80, ENCHANTING: 80, MINING: 90}
MAX_TRIVIAL_LOW = 100
TRAINER_TRIVIAL_LOW = 130
CREATE_ITEM = "24"
ENCHANT_ITEM = ("53", "54")
TAUGHT_BY_ITEM = "6"
# Items at or above this ID are Season of Discovery additions.
FIRST_SEASONAL_ITEM = 200000
# Mists keeps the character in the first tier: no recipe with Pandaria reagents.
FIRST_PANDARIA_REAGENT = 70000
# Quest reward of the Wrath quest log scenario (quest_log/wrath_seed.rs).
SCENARIO_ITEMS = {858}


class Recipes:
    def __init__(self, tables):
        self.tables = tables
        self.text = SpellText(tables)
        self.reagents = {int(r["SpellID"]): r for r in tables.rows("SpellReagents")}
        self.names = {int(r["ID"]): r["Name_lang"] for r in tables.rows("SpellName")}
        self.taught = {
            int(r["SpellID"]) for r in tables.rows("ItemEffect") if r["TriggerType"] == TAUGHT_BY_ITEM
        }
        self.totems = {int(r["SpellID"]): r for r in tables.rows("SpellTotems")}
        focus = tables.by_id("SpellFocusObject")
        self.focus = {
            int(r["SpellID"]): focus[int(r["RequiresSpellFocus"])]["Name_lang"]
            for r in tables.rows("SpellCastingRequirements")
            if int(r["RequiresSpellFocus"]) in focus
        }

    def effect(self, spell):
        for index in range(3):
            row = self.text.effects.get((spell, index))
            if row and row["Effect"] in (CREATE_ITEM, *ENCHANT_ITEM):
                return index, row
        return None

    def craftable(self, ability):
        """A recipe of the original game that no item teaches."""
        spell = int(ability["Spell"])
        found = self.effect(spell)
        if found is None or spell not in self.reagents or spell in self.taught:
            return False
        if int(found[1]["EffectItemType"]) >= FIRST_SEASONAL_ITEM:
            return False
        return self.tables.client != "mists" or all(
            item < FIRST_PANDARIA_REAGENT for item, _ in self.reagent_list(spell)
        )

    def known(self, ability):
        return (
            self.craftable(ability)
            and int(ability["MinSkillLineRank"]) <= SKILL_RANKS[int(ability["SkillLine"])]
            and int(ability["TrivialSkillLineRankLow"]) <= MAX_TRIVIAL_LOW
        )

    def trainable(self, ability):
        return (
            self.craftable(ability)
            and not self.known(ability)
            and 0 < int(ability["TrivialSkillLineRankLow"]) <= TRAINER_TRIVIAL_LOW
        )

    def reagent_list(self, spell):
        row = self.reagents[spell]
        pairs = ((row[f"Reagent_{n}"], row[f"ReagentCount_{n}"]) for n in range(8))
        return [(int(item), int(count)) for item, count in pairs if int(item) > 0]

    def tools(self, spell):
        row = self.totems.get(spell)
        if row is None:
            return []
        return [int(row[f"Totem_{n}"]) for n in range(2) if int(row[f"Totem_{n}"]) > 0]

    def row(self, kind, ability):
        spell = int(ability["Spell"])
        index, effect = self.effect(spell)
        item = int(effect["EffectItemType"]) if effect["Effect"] == CREATE_ITEM else 0
        low, high = self.text.points(spell, index) if item else (0, 0)
        misc = self.text.misc.get(spell)
        fields = [
            spell,
            ability["SkillLine"],
            ability["TrivialSkillLineRankLow"],
            ability["TrivialSkillLineRankHigh"],
            self.names[spell],
            misc["SpellIconFileDataID"] if misc else 0,
            item,
            int(low),
            int(high),
            self.focus.get(spell, ""),
            ",".join(str(tool) for tool in self.tools(spell)),
            ",".join(f"{item}:{count}" for item, count in self.reagent_list(spell)),
            self.text.description(spell),
            ability["TradeSkillCategoryID"],
            ability["NumSkillUps"],
        ]
        # The build of some Classic clients names no such column.
        if int(ability.get("SkillupSkillLineID") or 0):
            fields.append(ability["SkillupSkillLineID"])
        return "\t".join([kind, *map(str, fields)])


def item_rows(tables, item_ids):
    sparse = tables.by_id("ItemSparse")
    items = tables.by_id("Item")
    subclasses = {
        (r["ClassID"], r["SubClassID"]): r["DisplayName_lang"] for r in tables.rows("ItemSubClass")
    }
    for item_id in sorted(item_ids):
        text, item = sparse[item_id], items[item_id]
        fields = [
            item_id,
            text["Display_lang"],
            item["IconFileDataID"],
            text["OverallQualityID"],
            text["ItemLevel"],
            item["InventoryType"],
            subclasses[(item["ClassID"], item["SubclassID"])],
            text["RequiredLevel"],
            text["SellPrice"],
            text["Stackable"],
            text["Bonding"],
            item["ClassID"],
            item["SubclassID"],
        ]
        yield "\t".join(["I", *map(str, fields)])


def profession_abilities(tables, wanted):
    return sorted(
        (
            row
            for row in tables.rows("SkillLineAbility")
            if int(row["SkillLine"]) in SKILL_RANKS and wanted(row)
        ),
        key=lambda row: (int(row["SkillLine"]), -int(row["TrivialSkillLineRankLow"]), int(row["Spell"])),
    )


def used_items(recipes, abilities):
    item_ids = set()
    for row in abilities:
        spell = int(row["Spell"])
        effect = recipes.effect(spell)[1]
        if effect["Effect"] == CREATE_ITEM:
            item_ids.add(int(effect["EffectItemType"]))
        item_ids.update(item for item, _ in recipes.reagent_list(spell))
        item_ids.update(recipes.tools(spell))
    return item_ids


def generate(client, cache):
    tables = Tables(client, cache)
    recipes = Recipes(tables)
    skills = tables.by_id("SkillLine")
    known = profession_abilities(tables, recipes.known)
    trainable = profession_abilities(tables, recipes.trainable)
    item_ids = used_items(recipes, known + trainable) | SCENARIO_ITEMS
    body = [
        f"P\t{line}\t{skills[line]['DisplayName_lang']}\t{skills[line]['Description_lang']}"
        for line in SKILL_RANKS
    ]
    body += item_rows(tables, item_ids)
    # The other clients with categories show Enchanting without a list of its recipes.
    listed = {BLACKSMITHING, ENCHANTING} if client == "mists" else {BLACKSMITHING}
    category_ids = [
        int(row["TradeSkillCategoryID"])
        for row in known + trainable
        if int(row["SkillLine"]) in listed
    ]
    if any(category_ids):
        category_ids += profession_categories(tables, MINING)
    body += category_rows(tables, category_ids)
    body += [recipes.row("R", row) for row in known]
    body += [recipes.row("T", row) for row in trainable]
    header = tables.header("Profession recipes of the simulated character and its trainer")
    OUTPUT.mkdir(parents=True, exist_ok=True)
    (OUTPUT / f"{client}.tsv").write_text("\n".join(header + body) + "\n")
    print(client, len(known), "known", len(trainable), "trainable", len(item_ids), "items")


if __name__ == "__main__":
    cache = cache_argument(__doc__)
    for name in (*BUILDS, "wowforever"):
        generate(name, cache)
