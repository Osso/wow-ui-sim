"""Tests of the passive lines in data/blizzard/spell_cast_rows: python3 -m unittest tools/test_gen_spell_cast_rows.py"""

import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from classic_db2 import Tables, table_file
from gen_spell_cast_rows import CURIO_LINE, HIDES_REPLACES, PASSIVE_LINE, UPGRADE_LINE, mainline_flags

SPELL_MISC = """SpellID,DifficultyID,Attributes_0,Attributes_10,Attributes_13,Attributes_14,Attributes_15
1,0,64,0,0,0,0
2,0,64,0,4,0,128
3,0,64,0,0,0,128
4,0,64,0,4,8,0
5,0,0,32768,4,0,128
6,0,64,0,0,0,0
7,0,64,0,0,0,0
8,0,64,0,0,0,0
9,0,64,0,0,0,0
10,0,64,0,0,0,0
"""
SPELL_EFFECT = """SpellID,DifficultyID,EffectIndex,Effect,EffectItemType
6,0,0,47,0
7,0,1,47,0
8,0,1,53,0
9,0,1,24,6948
10,0,0,24,0
"""


class PassiveLinesTest(unittest.TestCase):
    def test_a_passive_spell_has_one_line_or_none(self):
        with tempfile.TemporaryDirectory() as folder:
            table_file(folder, "retail", "SpellMisc").write_text(SPELL_MISC)
            table_file(folder, "retail", "SpellEffect").write_text(SPELL_EFFECT)
            flags = mainline_flags(Tables("retail", folder))
        self.assertEqual(
            flags,
            {
                1: PASSIVE_LINE,
                2: UPGRADE_LINE,
                3: CURIO_LINE,
                4: 0,
                5: HIDES_REPLACES,
                6: 0,
                7: PASSIVE_LINE,
                8: 0,
                9: 0,
                10: PASSIVE_LINE,
            },
        )


if __name__ == "__main__":
    unittest.main()
