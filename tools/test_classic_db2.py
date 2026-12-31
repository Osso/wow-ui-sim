"""Test of the tokens of SpellText: python3 -m unittest tools/test_classic_db2.py"""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from classic_db2 import SpellText, Tables, table_file

CSV_FILES = {
    "Spell": """ID,Description_lang
1,Roll $s1d6 for $s4% or $2s6s.
3,Deals $1s0 or $1s9 or $1s3.
2,Heals for $sp.
""",
    "SpellDuration": "ID,Duration,MaxDuration\n",
    "SpellRadius": "ID,Radius\n",
    "SpellAuraOptions": "SpellID\n",
    "SpellMisc": "SpellID,DifficultyID\n",
    "SpellEffect": """SpellID,DifficultyID,EffectIndex,EffectBasePointsF,Variance
1,0,0,2,0
1,0,3,50,0
2,0,0,7,0
2,0,5,9,0
""",
}


class TokenTest(unittest.TestCase):
    def test_a_token_ends_after_its_index(self):
        with tempfile.TemporaryDirectory() as cache:
            for table, rows in CSV_FILES.items():
                table_file(cache, "mists", table).write_text(rows)
            text = SpellText(Tables("mists", cache))
        self.assertEqual(text.description(1), "Roll 2d6 for 50% or 9s.")
        self.assertEqual(text.description(2), "Heals for $sp.")
        self.assertEqual(text.description(3), "Deals 2 or 2 or 0.")


if __name__ == "__main__":
    unittest.main()
