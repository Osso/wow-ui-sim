"""Tests of data/item_effect_texts and its generator: python3 -m unittest tools/test_gen_item_effect_texts.py"""

import re
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from classic_db2 import Tables
from gen_item_effect_texts import MARKED, OUTPUT, EffectText

CLIENTS = {"era", "wrath", "mists", "retail", "ptr", "wowforever"}
CSV_FILES = {
    "Spell": """ID,Description_lang
1,Roll $s1d6.
2,Lasts for $M4s-$d.
3,Takes $1s2x damage.
4,Heals for $sp.
5,Deals $1s0 damage.
""",
    "SpellDuration": "ID,Duration\n9,60000\n",
    "SpellRadius": "ID,Radius\n",
    "SpellAuraOptions": "SpellID\n",
    "SpellScaling": "SpellID\n",
    "SpellLevels": "SpellID\n",
    "ContentTuning": "ID\n",
    "ExpectedStatMod": "ID\n",
    "SpellMisc": "SpellID,DifficultyID,DurationIndex\n2,0,9\n",
    "SpellEffect": """SpellID,DifficultyID,EffectIndex,Effect,EffectAura,EffectBasePointsF,Variance,Coefficient,EffectRealPointsPerLevel,EffectMiscValue_0
1,0,0,3,0,2,0,0,0,0
1,0,1,3,0,5,0,0,0,0
2,0,0,3,0,90,0,0,0,0
2,0,3,3,0,20,0,0,0,0
""",
}


def effect_text(cache):
    for table, rows in CSV_FILES.items():
        (Path(cache) / f"retail-{table}.csv").write_text(rows)
    return EffectText(Tables("retail", cache, "1"))


class TokenTest(unittest.TestCase):
    def test_text_after_an_index_is_not_part_of_the_token(self):
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            found = {spell: text.certain_text(spell)[0] for spell in (1, 2, 3)}
        self.assertEqual(
            found, {1: "Roll 2d6.", 2: "Lasts for 20s-1 min.", 3: "Takes 5x damage."}
        )

    def test_a_longer_name_without_an_index_stays_raw(self):
        with tempfile.TemporaryDirectory() as cache:
            self.assertEqual(effect_text(cache).certain_text(4), ("", "$s"))

    def test_a_text_with_the_effect_index_0_is_left_out(self):
        with tempfile.TemporaryDirectory() as cache:
            self.assertEqual(effect_text(cache).certain_text(5), ("", "effect index 0"))


class CommittedTextTest(unittest.TestCase):
    def test_no_text_has_a_raw_token(self):
        """A mark with a digit behind it is an amount whose index was lost."""
        lost_index = re.compile(r"(?:\}|\$#\d+[smoSMO])\d")
        paths = sorted(OUTPUT.glob("*-spells.tsv")) + sorted(OUTPUT.glob("*-learn.tsv"))
        self.assertEqual({path.stem.split("-")[0] for path in paths}, CLIENTS)
        for path in paths:
            for row in path.read_text().splitlines():
                text = row.split("\t")[2]
                self.assertNotIn("$", MARKED.sub("", text), f"{path.name} {row}")
                self.assertIsNone(lost_index.search(text), f"{path.name} {row}")


if __name__ == "__main__":
    unittest.main()
