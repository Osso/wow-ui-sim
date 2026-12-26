"""Tests of the spell tables and their generator: python3 -m unittest tools/test_gen_spell_table.py

`crates/sim-data-profile/src/spell_table.rs` reads the same fixture file in its tests.
"""

import hashlib
import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from gen_spell_table import CLIENTS, DATA, Spell, build_table, check_table, read_table, write_table

FIXTURE = DATA.parent / "testdata/spells_fixture.bin"
SPELL_NAME = """ID,Name_lang
70000,Épée
7,Fireball
300,Fireball
20,
44511,No Icon
4,No Misc Row
"""
SPELL_MISC = """SpellID,DifficultyID,SpellIconFileDataID,SchoolMask,Attributes_0,Attributes_9
7,2,999,127,96,0
7,0,135812,4,0,0
300,0,11,16,65,0
70000,0,135812,1,33,0
20,0,136243,2,16,16777217
44511,0,0,0,96,-1
4,5,12,4,64,0
"""
SPELL = """ID,NameSubtext_lang
70000,Rang 1
7,Rank 1
300,Rank 1
"""
SPELL_EFFECT = """SpellID,DifficultyID,EffectIndex,ImplicitTarget_0
7,0,1,1
7,0,0,6
300,4,0,6
70000,0,0,25
"""
ROWS = [
    (4, Spell("No Misc Row")),
    (7, Spell("Fireball", 135812, "Rank 1", school=4, target=6, effects=2)),
    (20, Spell("", 136243, school=2, flags=4)),
    (300, Spell("Fireball", 11, "Rank 1", school=16, flags=1)),
    (44511, Spell("No Icon", flags=7)),
    (70000, Spell("Épée", 135812, "Rang 1", school=1, target=25, flags=2, effects=1)),
]
SOURCES = {
    "SpellName": SPELL_NAME,
    "SpellMisc": SPELL_MISC,
    "Spell": SPELL,
    "SpellEffect": SPELL_EFFECT,
}


class SpellTableTest(unittest.TestCase):
    def test_a_table_has_the_values_of_its_source_tables(self):
        with tempfile.TemporaryDirectory() as name:
            folder = Path(name)
            for table, text in SOURCES.items():
                (folder / f"era-{table}.csv").write_text(text)
            write_table("era", folder, folder)
            data = (folder / "spells_era.bin").read_bytes()
            self.assertEqual(read_table(data), ROWS)
            self.assertEqual(data, FIXTURE.read_bytes())
            provenance = json.loads((folder / "spells_era.provenance.json").read_text())
            counts = [provenance[key] for key in ("spells", "without_icon", "without_name")]
            self.assertEqual(counts, [6, 2, 1])

    def test_a_different_table_is_refused(self):
        spells = dict(ROWS)
        data = build_table(spells)
        check_table(data, spells)
        fireball = spells[7]
        changes = (
            {7: fireball._replace(name="Frostbolt")},
            {7: fireball._replace(icon=1)},
            {7: fireball._replace(subtext="Rank 2")},
            {8: Spell("New", 1)},
        )
        for change in changes:
            with self.subTest(change), self.assertRaises(ValueError):
                check_table(data, spells | change)

    def test_the_committed_files_agree_with_their_provenance(self):
        for client in CLIENTS:
            with self.subTest(client):
                data = (DATA / f"spells_{client}.bin").read_bytes()
                provenance = json.loads((DATA / f"spells_{client}.provenance.json").read_text())
                self.assertEqual(hashlib.sha256(data).hexdigest(), provenance["sha256"])
                rows = read_table(data)
                self.assertEqual(len(rows), provenance["spells"])
                self.assertTrue(all(a[0] < b[0] for a, b in zip(rows, rows[1:])), "ascending IDs")


if __name__ == "__main__":
    unittest.main()
