"""Tests of gen_spell_requirements.py."""

import unittest
from types import SimpleNamespace

from gen_spell_requirements import item_target_rows, reagent_rows, tool_rows, tools_of_categories, worn_rows

NAMES = {10: "Hammer", 11: "Dust", 12: "Thread"}


def tables(**found):
    def rows(name):
        return [{key: str(value) for key, value in row.items()} for row in found[name]]

    return SimpleNamespace(rows=rows, by_id=lambda name: {int(row["ID"]): row for row in rows(name)})


def category(key, kind, mask, name):
    return {"ID": key, "TotemCategoryType": kind, "TotemCategoryMask": mask, "Name_lang": name}


class SpellRequirements(unittest.TestCase):
    def test_a_better_tool_fits_a_lower_category(self):
        found = tables(
            TotemCategory=[category(1, 3, 1, "Rod"), category(2, 3, 3, "Big Rod"), category(3, 4, 1, "Knife")],
            ItemSparse=[{"ID": 20, "TotemCategoryID": 1}, {"ID": 21, "TotemCategoryID": 2}, {"ID": 22, "TotemCategoryID": 0}],
        )
        self.assertEqual(tools_of_categories(found), [(1, "", "20 21"), (2, "", "21"), (3, "", "")])

    def test_a_tool_is_an_item_or_a_category(self):
        row = {"SpellID": 5, "Totem_0": 10, "Totem_1": 0, "RequiredTotemCategoryID_0": 1, "RequiredTotemCategoryID_1": 0}
        found = tables(TotemCategory=[category(1, 3, 1, "Rod")], SpellTotems=[row])
        self.assertEqual(list(tool_rows(found, NAMES)), [(5, "10:1 c1", "Hammer|Rod")])

    def test_the_reagents_keep_their_counts(self):
        row = {"SpellID": 6} | {f"Reagent_{place}": 0 for place in range(8)}
        row |= {f"ReagentCount_{place}": 0 for place in range(8)}
        row |= {"Reagent_0": 11, "ReagentCount_0": 2, "Reagent_1": 12, "ReagentCount_1": 1}
        self.assertEqual(list(reagent_rows(tables(SpellReagents=[row]), NAMES)), [(6, "11:2 12:1", "Dust|Thread")])

    def test_a_group_has_one_name_and_a_spell_for_an_item_has_no_row(self):
        kinds = [(0, "Axes"), (1, "Bows"), (2, "Swords")]
        worn = [(1, 5), (2, 3), (3, 5)]
        found = tables(
            ItemSubClassMask=[{"ClassID": 2, "Mask": 5, "Name_lang": "Melee Weapon"}],
            ItemSubClass=[
                {"ClassID": 2, "SubClassID": key, "VerboseName_lang": name, "DisplayName_lang": ""} for key, name in kinds
            ],
            SpellTargetRestrictions=[{"SpellID": 3, "Targets": 0x10}],
            SpellEquippedItems=[
                {"SpellID": spell, "EquippedItemClass": 2, "EquippedItemSubclass": mask} for spell, mask in worn
            ],
        )
        self.assertEqual(list(worn_rows(found)), [(1, "2:5", "Melee Weapon"), (2, "2:3", "Axes, Bows")])

    def test_a_spell_for_an_item_has_the_masks_of_that_item(self):
        items = [(3, 4, 0, 32), (4, 2, -1, 0), (6, 4, 64, 0)]
        found = tables(
            SpellTargetRestrictions=[{"SpellID": spell, "Targets": 0x10} for spell in (3, 4, 5)],
            SpellEffect=[{"SpellID": spell, "Effect": effect} for spell, effect in ((3, 53), (4, 99), (5, 54), (6, 53))],
            SpellEquippedItems=[
                {"SpellID": spell, "EquippedItemClass": kind, "EquippedItemSubclass": mask, "EquippedItemInvTypes": slots}
                for spell, kind, mask, slots in items
            ],
        )
        rows = [(3, "4:0:32", "enchant"), (4, "2:4294967295:0", ""), (5, "-1:0:0", "enchant")]
        self.assertEqual(sorted(item_target_rows(found)), rows)


if __name__ == "__main__":
    unittest.main()
