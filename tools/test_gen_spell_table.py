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
from classic_db2 import MAINLINE_BUILDS, Tables
from gen_spell_table import (
    CLIENTS,
    DATA,
    Spell,
    build_table,
    check_table,
    read_table,
    target_flags,
    write_table,
)

FIXTURE = DATA.parent / "testdata/spells_fixture.bin"
SPELL_NAME = """ID,Name_lang
70000,Épée
7,Fireball
300,Fireball
20,
44511,No Icon
4,No Misc Row
"""
SPELL_MISC = """SpellID,DifficultyID,SpellIconFileDataID,SchoolMask,Attributes_0,Attributes_2,Attributes_9
7,2,999,127,96,1,0
7,0,135812,4,0,2,0
300,0,11,16,65,0,0
70000,0,135812,1,33,1,0
20,0,136243,2,16,0,16777217
44511,0,0,0,96,0,-1
4,5,12,4,64,0,0
"""
SPELL = """ID,NameSubtext_lang
70000,Rang 1
7,Rank 1
300,Rank 1
"""
SPELL_EFFECT = """SpellID,DifficultyID,EffectIndex,ImplicitTarget_0,ImplicitTarget_1
7,0,1,1,0
7,0,0,6,0
300,4,0,6,21
70000,0,0,25,0
70000,0,2,0,57
44511,0,0,121,0
"""
TARGETS = """SpellID,DifficultyID,Targets
4,0,32768
20,0,1536
300,0,258
300,0,512
7,3,32768
"""
ROWS = [
    (4, Spell("No Misc Row", flags=8)),
    (7, Spell("Fireball", 135812, "Rank 1", school=4, target=6, effects=2)),
    (20, Spell("", 136243, school=2, flags=4 + 16 + 32)),
    (300, Spell("Fireball", 11, "Rank 1", school=16, flags=1 + 128)),
    (44511, Spell("No Icon", target=121, flags=7, effects=1)),
    (70000, Spell("Épée", 135812, "Rang 1", school=1, target=25, flags=2 + 64 + 128, effects=3)),
]
SOURCES = {
    "SpellName": SPELL_NAME,
    "SpellMisc": SPELL_MISC,
    "Spell": SPELL,
    "SpellEffect": SPELL_EFFECT,
    "SpellTargetRestrictions": TARGETS,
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

    def test_the_corpse_target_of_an_effect_counts_on_retail_ptr_and_forever_only(self):
        with tempfile.TemporaryDirectory() as name:
            folder = Path(name)
            for client in CLIENTS:
                (folder / f"{client}-SpellTargetRestrictions.csv").write_text(TARGETS)
                (folder / f"{client}-SpellEffect.csv").write_text(SPELL_EFFECT)
                with self.subTest(client):
                    expected = 8 if client in MAINLINE_BUILDS else 0
                    self.assertEqual(target_flags(Tables(client, folder)).get(44511, 0), expected)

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
