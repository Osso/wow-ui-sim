"""Which of the spells with one name and rank the class trainer teaches."""

import csv
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))

import class_ability_rows
import gen_classic_class_trainers as generator
from classic_db2 import table_file

COLUMNS = {
    "SkillLine": "ID DisplayName_lang CategoryID",
    "SkillLineAbility": "SkillLine Spell ClassMask AcquireMethod SupercedesSpell RaceMask",
    "SpellName": "ID Name_lang",
    "Spell": "ID NameSubtext_lang Description_lang",
    "SpellLevels": "SpellID DifficultyID SpellLevel BaseLevel",
    "SpellMisc": "SpellID DifficultyID SpellIconFileDataID DurationIndex",
    "SpellPower": "SpellID",
    "SpellDuration": "ID Duration",
    "SpellRadius": "ID Radius",
    "SpellEffect": "SpellID DifficultyID EffectIndex",
    "SpellAuraOptions": "SpellID",
    "Talent": " ".join(f"SpellRank_{i}" for i in range(9)),
}

# (spell, name, rank, level, description, has a power cost); all are hunter spells.
SPELLS = [
    (100, "Natural Armor", 1, 1, "Pet helper.", False),
    (101, "Natural Armor", 1, 10, "Armor.", False),
    (102, "Natural Armor", 2, 12, "Armor.", False),
    (200, "Rampage", 3, 1, "", True),
    (201, "Rampage", 3, 60, "Attack.", True),
    (300, "Holy Light", 2, 14, "Helper.", False),
    (301, "Holy Light", 2, 14, "Heal.", True),
    (400, "Flash of Light", 1, 20, "Heal.", True),
    (401, "Flash of Light", 0, 20, "Helper.", False),
    (500, "Judgement", 0, 4, "Judge.", True),
    (501, "Judgement", 1, 30, "Helper.", False),
    (600, "Hurricane", 4, 18, "Storm.", True),
    (601, "Hurricane", 5, 20, "Helper.", False),
    (602, "Hurricane", 5, 20, "Storm.", True),
    (700, "Aimed Shot", 1, 20, "Talent.", True),
    (701, "Aimed Shot", 2, 28, "Shot.", True),
    (800, "Felfire", 0, 60, "Unused.", True),
    (801, "Dalaran Intellect", 7, 60, "Tome.", True),
    (900, "Hex", 0, 55, "Frog.", True),
    (901, "Water Shield", 1, 20, "Globes.", False),
    (902, "Water Shield", 2, 28, "Globes.", False),
    (903, "Master's Call", 1, 50, "Call.", True),
    (904, "Master's Call", 2, 51, "Helper.", False),
    (905, "Cure Toxins", 0, 16, "Cure.", True),
    (906, "Blink", 0, 20, "Of another class.", True),
    (50977, "Death Gate", 0, 55, "Of a quest.", True),
]
WITHOUT_CLASS = {602, 700, 701, 800, 801, *range(900, 907), 50977}
# 3 is the hunter; 906 is a spell of the mage there.
MISTS = "L\t0\tGeneral\t1\nS\t800\t1\nL\t3\tHunter\t1\nS\t900\t75\nS\t901\t20\nS\t903\t74\nS\t50977\t55\nL\t8\tMage\t1\nS\t906\t7\n"
TALENT = 700


def table_rows():
    rows = {table: [] for table in COLUMNS}
    rows["SkillLine"] = [(1, "Beast Training", generator.CLASS_CATEGORY)]
    rows["Talent"] = [(TALENT, *[0] * 8)]
    for spell, name, rank, level, description, costly in SPELLS:
        rows["SkillLineAbility"].append((1, spell, 0 if spell in WITHOUT_CLASS else 4, 0, 0, 0))
        rows["SpellName"].append((spell, name))
        rows["Spell"].append((spell, f"Rank {rank}" if rank else "", description))
        rows["SpellLevels"].append((spell, 0, level, 0))
        rows["SpellMisc"].append((spell, 0, 1, 0))
        if costly:
            rows["SpellPower"].append((spell,))
    return rows


def write_tables(cache):
    for table, rows in table_rows().items():
        with open(table_file(cache, "era", table), "w", newline="") as file:
            writer = csv.writer(file)
            writer.writerow(COLUMNS[table].split())
            writer.writerows(rows)


def generated_rows():
    """(spell, required spell) of the Era file made from the tables above."""
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        write_tables(root)
        (root / "mists.tsv").write_text(MISTS)
        with (
            mock.patch.object(generator, "OUTPUT", root),
            mock.patch.object(class_ability_rows, "MISTS_BOOK", root / "mists.tsv"),
            mock.patch.object(class_ability_rows, "TRAINED", {905}),
        ):
            generator.generate("era", root)
        lines = (root / "era.tsv").read_text().splitlines()
    fields = [line.split("\t") for line in lines if not line.startswith("#")]
    return [(int(row[1]), int(row[3])) for row in fields]


class CastSpellTests(unittest.TestCase):
    def test_trainer_teaches_one_teachable_spell_of_each_name_and_rank(self):
        # 101 beats the level 1 helper 100, 201 the textless 200, and the cost of
        # 301 beats the lower ID of 300. 401 and 501 have no cost, and only one spell of
        # each of these pairs has a rank. 102 has no cost either, but it is a real rank.
        # The tables give 602 and 701 no class; they are higher ranks of a class spell and of a
        # talent. 800 and 801 have no class either, but the class does not have their names.
        # Mists gives 900, 901 and 903 to the class. 902 is a higher rank without a cost, as 901; 904
        # is the helper of a spell with a cost. 905 is a named trainer spell. 906 is of another class.
        # 50977 is the reward of a quest.
        self.assertEqual(
            generated_rows(),
            [(101, 0), (102, 101), (201, 0), (301, 0), (400, 0), (500, 0), (600, 0), (602, 600), (701, 700),
             (900, 0), (901, 0), (902, 901), (903, 0), (905, 0)],
        )


if __name__ == "__main__":
    unittest.main()
