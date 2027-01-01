"""Which of the spells with one name and rank the class trainer teaches."""

import csv
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

sys.path.insert(0, str(Path(__file__).resolve().parent))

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
]


def table_rows():
    rows = {table: [] for table in COLUMNS}
    rows["SkillLine"] = [(1, "Beast Training", generator.CLASS_CATEGORY)]
    for spell, name, rank, level, description, costly in SPELLS:
        rows["SkillLineAbility"].append((1, spell, 4, 0, 0, 0))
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
        with mock.patch.object(generator, "OUTPUT", root):
            generator.generate("era", root)
        lines = (root / "era.tsv").read_text().splitlines()
    fields = [line.split("\t") for line in lines if not line.startswith("#")]
    return [(int(row[1]), int(row[3])) for row in fields]


class CastSpellTests(unittest.TestCase):
    def test_trainer_teaches_one_teachable_spell_of_each_name_and_rank(self):
        # 101 beats the level 1 helper 100, 201 the textless 200, and the cost of
        # 301 beats the lower ID of 300. 401 and 501 have no cost, and only one spell of
        # each of these pairs has a rank. 102 has no cost either, but it is a real rank.
        self.assertEqual(generated_rows(), [(101, 0), (102, 101), (201, 0), (301, 0), (400, 0), (500, 0)])


if __name__ == "__main__":
    unittest.main()
