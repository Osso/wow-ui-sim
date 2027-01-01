"""The rows of `gen_use_requirements.py` from small tables."""

import unittest

from gen_use_requirements import read_client


def item(item_id, races=(-1, -1), **values):
    row = {"ID": item_id, "AllowableRace_0": races[0], "AllowableRace_1": races[1], "Flags_1": 0}
    columns = ("RequiredSkill", "RequiredSkillRank", "RequiredAbility", "MinFactionID", "MinReputation")
    return row | dict.fromkeys(columns, 0) | values


def race(bit, side, name, flags=0xC):
    return {"ID": bit + 1, "PlayableRaceBit": bit, "Alliance": side, "Name_lang": name, "Flags": flags}


class FixtureTables:
    TABLES = {
        "ChrRaces": [
            race(0, 0, "Human"),
            race(1, 1, "Orc"),
            race(2, 0, "Dwarf"),
            race(40, 1, "Late Orc"),
            race(8, 1, "Goblin", 0x1),
            race(-1, 0, "Naga"),
        ],
        "SkillLine": [
            {"ID": 164, "DisplayName_lang": "Blacksmithing"},
            {"ID": 762, "DisplayName_lang": "Riding"},
            {"ID": 165, "DisplayName_lang": "Not used"},
        ],
        "SpellName": [
            {"ID": 825, "Name_lang": "Wolf Riding"},
            {"ID": 9788, "Name_lang": "Armorsmith"},
            {"ID": 33391, "Name_lang": "Journeyman Riding"},
        ],
        "Faction": [{"ID": 59, "Name_lang": "Thorium Brotherhood"}],
        "ItemSet": [{"ID": 421, "RequiredSkill": 164, "RequiredSkillRank": 300}],
        "SpellItemEnchantment": [
            {"ID": 1, "RequiredSkillID": 0, "RequiredSkillRank": 0, "MinLevel": 50},
            {"ID": 2, "RequiredSkillID": 0, "RequiredSkillRank": 0, "MinLevel": 0},
        ],
    }

    def __init__(self, items=()):
        self.items = list(items)

    def rows(self, table):
        return self.items if table == "ItemSparse" else self.TABLES[table]

    def by_id(self, table):
        return {row["ID"]: row for row in self.rows(table)}


def item_rows(*items, **client):
    return read_client(FixtureTables(items), **{"reads_flags": True} | client)["items"]


def race_column(*args, **values):
    return [races for _, races, _ in item_rows(item(7, *args, **values))]


class UseRequirementsTest(unittest.TestCase):
    def test_a_mask_of_all_races_is_no_requirement(self):
        self.assertEqual(race_column((-1, -1)), [])
        self.assertEqual(race_column((0, 0)), [])
        self.assertEqual(race_column((0b111, 1 << 8)), [])

    def test_the_races_of_one_side_are_the_side(self):
        self.assertEqual(race_column((0b101, 0)), ["A"])
        self.assertEqual(race_column((0b010, 1 << 8)), ["H"])

    def test_a_race_that_no_player_can_have_does_not_count(self):
        self.assertEqual(race_column((0b1_0000_0010, 1 << 8)), ["H"])

    def test_a_client_without_a_string_for_a_side_has_the_mask(self):
        self.assertEqual(item_rows(item(7, (0b101, 0)), names_sides=False), [(7, "5", [0, 0, 0, 0, 0])])

    def test_other_masks_stay(self):
        self.assertEqual(race_column((0b010, 0)), ["2"])
        self.assertEqual(race_column((0b001, 1 << 8)), ["10000000001"])

    def test_the_flag_of_a_side_counts_without_a_mask(self):
        self.assertEqual(race_column(Flags_1=0x1), ["!H"])
        self.assertEqual(race_column(Flags_1=0x2), ["!A"])
        self.assertEqual(item_rows(item(7, Flags_1=0x1), reads_flags=False), [])
        self.assertEqual(race_column((0b010, 0), Flags_1=0x1), ["2"])

    def test_the_wrath_table_has_one_mask_column(self):
        row = item(7)
        del row["AllowableRace_0"], row["AllowableRace_1"]
        self.assertEqual(item_rows(row | {"AllowableRace": 0b101}), [(7, "A", [0, 0, 0, 0, 0])])

    def test_a_skill_without_a_name_is_no_requirement(self):
        self.assertEqual(item_rows(item(7, RequiredSkill=999, RequiredSkillRank=5)), [])

    def test_only_the_used_names_are_written(self):
        files = read_client(
            FixtureTables(
                [
                    item(9, RequiredSkill=762, RequiredSkillRank=75, RequiredAbility=33391),
                    item(8, RequiredAbility=825, MinFactionID=59, MinReputation=4),
                ]
            ),
            reads_flags=True,
        )
        self.assertEqual(files["items"], [(8, "", [0, 0, 825, 59, 4]), (9, "", [762, 75, 33391, 0, 0])])
        self.assertEqual(files["skills"], [(164, "", "Blacksmithing"), (762, "r", "Riding")])
        self.assertEqual(files["abilities"], [(825, 75, "Wolf Riding"), (33391, 150, "Journeyman Riding")])
        self.assertEqual(files["factions"], [(59, "", "Thorium Brotherhood")])

    def test_sets_and_enchantments_have_their_values(self):
        files = read_client(FixtureTables(), reads_flags=True)
        self.assertEqual(files["sets"], [(421, "", [164, 300])])
        self.assertEqual(files["enchantments"], [(1, "", [0, 0, 50])])


if __name__ == "__main__":
    unittest.main()
