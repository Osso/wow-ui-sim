"""Tests of data/blizzard/spell_recovery and its generator: python3 -m unittest tools/test_gen_spell_recovery.py"""

import hashlib
import json
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from classic_db2 import Tables, table_file
from gen_cast_times import ROOT
from gen_spell_recovery import (
    CLIENTS,
    Values,
    check_spells,
    cost_name,
    default_power_rows,
    read_recovery,
    spells_with_recovery,
    write_recovery,
)

CSV_FILES = {
    # 3 has no recovery; the row of 642 for difficulty 2 has no effect.
    "SpellCooldowns": """SpellID,DifficultyID,RecoveryTime,CategoryRecoveryTime,StartRecoveryTime
642,0,300000,0,1500
642,2,1000,0,0
3,0,0,0,0
""",
    "SpellCategories": """SpellID,DifficultyID,Category,StartRecoveryCategory,ChargeCategory,DefenseType
642,0,0,133,0,1
35395,0,0,133,7,2
7001,0,12,0,8,1
""",
    "SpellCategory": """ID,MaxCharges,ChargeRecoveryTime
7,2,6000
8,0,0
""",
    "SpellMisc": """SpellID,DifficultyID,Attributes_0
642,0,0
35395,0,0
""",
    "SpellPower": """ID,SpellID
1,100
2,100
""",
    "PowerDisplay": "ID,GlobalStringBaseTag\n4,POWER_TYPE_STEAM\n",
    "UnitPowerBar": "ID,Cost_lang\n9,%d Chi\n8,\n",
    "SpellPowerDifficulty": """ID,DifficultyID
2,5
""",
}
EXPECTED = {
    642: Values(own_ms=300000, global_ms=1500, is_hasted=1),
    7001: Values(category=12),
    35395: Values(global_ms=0, charge_category=7, max_charges=2, charge_ms=6000),
}


class SpellRecoveryTest(unittest.TestCase):
    def setUp(self):
        directory = tempfile.TemporaryDirectory()
        self.addCleanup(directory.cleanup)
        self.folder = Path(directory.name)
        for table, text in CSV_FILES.items():
            table_file(self.folder, "mists", table).write_text(text)

    def test_a_file_has_the_values_of_its_source_tables(self):
        provenance = write_recovery("mists", self.folder, self.folder)
        self.assertEqual(read_recovery((self.folder / "mists.bin").read_bytes()), EXPECTED)
        self.assertEqual(provenance["spells"], 3)

    def test_an_absent_spell_stops_the_generator(self):
        needed = spells_with_recovery(Tables("mists", self.folder))
        self.assertEqual(needed, EXPECTED.keys())
        with self.assertRaisesRegex(SystemExit, "1 spells are different, the first is 7001"):
            check_spells("mists recovery", needed - {7001}, needed)

    def test_the_costs_of_other_difficulties_are_left_out(self):
        rows = default_power_rows("mists", Tables("mists", self.folder))
        self.assertEqual([row["ID"] for row in rows], ["1"])

    def test_a_cost_can_have_the_name_of_another_table(self):
        tables = Tables("mists", self.folder)
        names = {("4", "9"): '.with_display("POWER_TYPE_STEAM")', ("0", "9"): '.with_bar("%d Chi")'}
        names |= {("0", "8"): '.with_bar("")', ("0", "7"): ""}
        names |= {("0", "0"): "", ("5", "0"): ""}
        for (display, bar), expected in names.items():
            with self.subTest(display=display, bar=bar):
                row = {"PowerDisplayID": display, "AltPowerBarID": bar}
                self.assertEqual(cost_name(tables, row), expected)

    def test_the_committed_files_agree_with_their_provenance(self):
        folder = ROOT / "data/blizzard/spell_recovery"
        provenance = json.loads((folder / "provenance.json").read_text())
        self.assertEqual(set(provenance), set(CLIENTS))
        for client, expected in provenance.items():
            with self.subTest(client):
                data = (folder / f"{client}.bin").read_bytes()
                spells = read_recovery(data)
                self.assertEqual(len(spells), expected["spells"])
                self.assertEqual(list(spells), sorted(spells))
                self.assertEqual(hashlib.sha256(data).hexdigest(), expected["sha256"])


if __name__ == "__main__":
    unittest.main()
