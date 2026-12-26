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
5,Deals $1s0 to $s02 damage and $s9 more.
6,Gap $s2 and $s3%.
7,Nothing $s1%.
8,Burns for $s1 damage.
9,Unknown $77s1 damage.
10,Radius $a0.
11,Tenth $s10.
""",
    "SpellDuration": "ID,Duration\n9,60000\n",
    "SpellRadius": "ID,Radius\n",
    "SpellAuraOptions": "SpellID\n",
    "SpellScaling": "SpellID\n",
    "SpellLevels": "SpellID\n",
    "ContentTuning": "ID\n",
    "ExpectedStatMod": "ID\n",
    "SpellMisc": "SpellID,DifficultyID,DurationIndex\n2,0,9\n",
    "SpellEffect": """SpellID,DifficultyID,EffectIndex,Effect,EffectAura,EffectBasePointsF,Variance,Coefficient,EffectRealPointsPerLevel,EffectMiscValue_0,EffectBonusCoefficient,BonusCoefficientFromAP
1,0,0,3,0,2,0,0,0,0,0,0
1,0,1,3,0,5,0,0,0,0,0,0
2,0,0,3,0,90,0,0,0,0,0,0
2,0,3,3,0,20,0,0,0,0,0,0
5,0,0,3,0,4,0,0,0,0,0,0
5,0,1,3,0,6,0,0,0,0,0,0
6,0,0,3,0,8,0,0,0,0,0,0
6,0,2,3,0,0,0,0,0,0,0,0
8,0,0,3,0,0,0,0,0,0,0.5,0
11,0,0,3,0,1,0,0,0,0,0,0
11,0,9,3,0,30,0,0,0,0,0,0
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

    def test_the_index_of_an_amount(self):
        """0 and an index above the list are the first effect; two digits are one index."""
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            self.assertEqual(text.certain_text(5)[0], "Deals 2 to 6 damage and 4 more.")
            self.assertEqual(text.certain_text(11)[0], "Tenth 30.")
            self.assertEqual(text.certain_text(10), ("", "$a"))

    def test_an_amount_of_0_is_shown_if_no_part_is_missing(self):
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            self.assertEqual(text.certain_text(6)[0], "Gap 0 and 0%.")
            self.assertEqual(text.certain_text(7)[0], "Nothing 0%.")
            self.assertEqual(
                text.certain_text(8), ("", "amount from the power of the player only")
            )
            self.assertEqual(text.certain_text(9), ("", "$s"))


class CommittedTextTest(unittest.TestCase):
    def test_the_spells_with_the_index_0_have_a_text(self):
        """The seven spells of clean room answer 327, A8."""
        spells = {"1253133", "282553", "383675", "449340", "405066", "422652", "1241529"}
        for client in ("retail", "ptr"):
            rows = (OUTPUT / f"{client}-spells.tsv").read_text().splitlines()
            found = {row.split("\t")[0] for row in rows if row.split("\t")[2]}
            self.assertEqual(spells - found, set(), client)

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
