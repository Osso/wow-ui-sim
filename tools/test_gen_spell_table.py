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
from gen_spell_table import CLIENTS, DATA, build_table, check_table, read_table, write_table

FIXTURE = DATA.parent / "testdata/spells_fixture.bin"
SPELL_NAME = """ID,Name_lang
70000,Épée
7,Fireball
300,Fireball
20,
44511,No Icon
4,No Misc Row
"""
SPELL_MISC = """SpellID,DifficultyID,SpellIconFileDataID
7,2,999
7,0,135812
300,0,11
70000,0,135812
20,0,136243
44511,0,0
4,5,12
"""
ROWS = [
    (4, "No Misc Row", 0),
    (7, "Fireball", 135812),
    (20, "", 136243),
    (300, "Fireball", 11),
    (44511, "No Icon", 0),
    (70000, "Épée", 135812),
]


class SpellTableTest(unittest.TestCase):
    def test_a_table_has_the_names_and_icons_of_its_source_tables(self):
        with tempfile.TemporaryDirectory() as name:
            folder = Path(name)
            (folder / "era-SpellName.csv").write_text(SPELL_NAME)
            (folder / "era-SpellMisc.csv").write_text(SPELL_MISC)
            write_table("era", folder, folder)
            data = (folder / "spells_era.bin").read_bytes()
            self.assertEqual(read_table(data), ROWS)
            self.assertEqual(data, FIXTURE.read_bytes())
            provenance = json.loads((folder / "spells_era.provenance.json").read_text())
            counts = [provenance[key] for key in ("spells", "without_icon", "without_name")]
            self.assertEqual(counts, [6, 2, 1])

    def test_a_different_table_is_refused(self):
        spells = {spell: (name, icon) for spell, name, icon in ROWS}
        data = build_table(spells)
        check_table(data, spells)
        changes = ({7: ("Frostbolt", 135812)}, {7: ("Fireball", 1)}, {8: ("New", 1)})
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
