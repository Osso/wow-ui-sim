"""Tests of data/item_effect_texts and its generator: python3 -m unittest tools/test_gen_item_effect_texts.py"""

import re
import sys
import tempfile
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from classic_db2 import Tables
from gen_item_effect_texts import MARKED, OUTPUT, EffectText
from spell_amounts import can_have_power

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
12,Burns for $s1 and $o1 damage over $d.
13,Heals for $s1.
14,Strikes for $s1.
15,Strikes for $s1.
16,Strikes for $s1.
17,Heals for $s1.
18,Heals for $m1 to $M1.
19,Skill $m1 to $M1.
""",
    "SpellDuration": "ID,Duration\n9,60000\n",
    "SpellRadius": "ID,Radius\n",
    "SpellAuraOptions": "SpellID\n",
    "SpellScaling": "SpellID\n",
    "SpellLevels": "SpellID,MaxLevel\n17,25\n",
    "ContentTuning": "ID\n",
    "ExpectedStatMod": "ID\n",
    "SpellCategories": "SpellID,DefenseType\n14,2\n15,2\n16,2\n",
    "SpellMisc": f"""SpellID,DifficultyID,DurationIndex,SchoolMask,{",".join(f"Attributes_{word}" for word in range(17))}
2,0,9,1{",0" * 17}
8,0,0,4{",0" * 17}
12,0,9,36{",0" * 17}
13,0,0,2{",0" * 17}
14,0,0,1{",0" * 17}
15,0,0,1,0,0,0,{1 << 24}{",0" * 13}
16,0,0,1,0,0,0,{1 << 24 | 1 << 10}{",0" * 13}
17,0,0,2{",0" * 16},16
18,0,0,4{",0" * 17}
19,0,0,1{",0" * 17}
""",
    "SpellEffect": """SpellID,DifficultyID,EffectIndex,Effect,EffectAura,EffectBasePointsF,Variance,Coefficient,EffectRealPointsPerLevel,EffectMiscValue_0,EffectBonusCoefficient,BonusCoefficientFromAP,EffectAuraPeriod
1,0,0,3,0,2,0,0,0,0,0,0,0
1,0,1,3,0,5,0,0,0,0,0,0,0
2,0,0,3,0,90,0,0,0,0,0,0,0
2,0,3,3,0,20,0,0,0,0,0,0,0
5,0,0,3,0,4,0,0,0,0,0,0,0
5,0,1,3,0,6,0,0,0,0,0,0,0
6,0,0,3,0,8,0,0,0,0,0,0,0
6,0,2,3,0,0,0,0,0,0,0,0,0
8,0,0,2,0,0,0,0,0,0,0.5,0,0
11,0,0,3,0,1,0,0,0,0,0,0,0
11,0,9,3,0,30,0,0,0,0,0,0,0
12,0,0,6,70,7,0,0,0,0,0.25,0,0
13,0,0,67,0,40,0,0,0,0,0.5,0,0
14,0,0,121,0,3,0,0,0,0,0,1.5,0
15,0,0,121,0,3,0,0,0,0,0,1.5,0
16,0,0,121,0,3,0,0,0,0,0,1.5,0
17,0,0,67,0,40,0,0,0,0,0.5,0,0
18,0,0,67,0,100,0.2,0,0,0,0,0,0
19,0,0,3,0,100,0.2,0,0,0,0,0,0
""",
}


def effect_text(cache, client="retail"):
    for table, rows in CSV_FILES.items():
        (Path(cache) / f"{client}-{table}.csv").write_text(rows)
    return EffectText(Tables(client, cache, "1"))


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
            self.assertEqual(text.certain_text(9), ("", "$s"))

    def test_the_power_of_the_player_has_a_row(self):
        """Clean room answer 355: a link shows the part only without a base."""
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            self.assertEqual(text.certain_text(8)[0], "Burns for $#1s damage.")
            self.assertEqual(
                text.certain_text(12)[0], "Burns for $#2s and $#3o damage over 1 min."
            )
            self.assertEqual(text.certain_text(13)[0], "Heals for $#4s.")
            self.assertEqual(text.certain_text(14)[0], "Strikes for $#5s.")
            rows = [row.split("\t")[1] for row in text.level_amounts.rows]
        damage = "low=7 high=7 sp=0.25 schools=36"
        self.assertEqual(
            rows,
            [
                "sp=0.5 schools=4 always=1",
                damage,
                f"{damage} ticks=11.5384617",
                "low=40 high=40 sp=0.5 heal=1",
                "low=3 high=3 ap=1.5 defense=2",
            ],
        )

    def test_only_a_spell_for_the_off_hand_alone_has_the_mark(self):
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            text.keep_raw_amounts([(spell, "$s1") for spell in (14, 15, 16)])
            rows = text.level_amounts.effect_rows
        self.assertEqual(
            [spell for (spell, _), row in rows.items() if row.endswith(" offhand=1")], [15]
        )

    def test_only_forever_has_the_last_level_of_a_low_rank(self):
        """Clean room answer 360, e."""
        row = "level\tlow=40 high=40 sp=0.5 heal=1"
        for client, end in (("wowforever", " rank=25"), ("ptr", "")):
            with tempfile.TemporaryDirectory() as cache:
                text = effect_text(cache, client)
                text.keep_raw_amounts([(17, "$s1")])
                self.assertEqual(text.level_amounts.effect_rows, {(17, 1): row + end})

    def test_the_second_variance_is_for_the_two_limits_of_a_damage_or_heal(self):
        """Clean room answer 355, 2c."""
        for client, heals in (("retail", "Heals for $#1m to $#1M."), ("wowforever", "Heals for 90 to 110.")):
            with tempfile.TemporaryDirectory() as cache:
                text = effect_text(cache, client)
                self.assertEqual(text.certain_text(18)[0], heals)
                self.assertEqual(text.certain_text(19)[0], "Skill 90 to 110.")

    def test_an_absorb_has_no_part_of_the_power_on_mists(self):
        """Clean room answer 362, b."""
        absorb = {"Effect": "6", "EffectAura": "69"}
        self.assertTrue(can_have_power("retail", absorb))
        self.assertFalse(can_have_power("mists", absorb))
        self.assertTrue(can_have_power("mists", {"Effect": "6", "EffectAura": "3"}))

    def test_a_raw_text_gets_the_rows_of_its_effects(self):
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            text.keep_raw_amounts([(12, "$s1 and $o1"), (3, "$5s2, ${$8m1*2} and $7o1")])
            rows = text.level_amounts.effect_rows
        self.assertEqual(
            rows,
            {
                (12, 1): "level\tlow=7 high=7 sp=0.25 schools=36 ticks=11.5384617",
                (5, 2): "level\tlow=6 high=6",
                (8, 1): "level\tsp=0.5 schools=4 always=1",
                (7, 1): "level\tticks=1",
            },
        )

    def test_a_client_without_a_table_leaves_out_an_amount_of_power_only(self):
        with tempfile.TemporaryDirectory() as cache:
            self.assertEqual(
                effect_text(cache, "era").certain_text(8),
                ("", "amount from the power of the player only"),
            )


class CommittedTextTest(unittest.TestCase):
    def test_the_spells_with_the_index_0_have_a_text(self):
        """The seven spells of clean room answer 327, A8."""
        spells = {"1253133", "282553", "383675", "449340", "405066", "422652", "1241529"}
        for client in ("retail", "ptr"):
            rows = (OUTPUT / f"{client}-spells.tsv").read_text().splitlines()
            found = {row.split("\t")[0] for row in rows if row.split("\t")[2]}
            self.assertEqual(spells - found, set(), client)

    def test_a_retail_text_with_other_effects_is_replaced(self):
        for client, start in (("mists", "Consecrates the land beneath you, causing ${$#"),
                              ("wowforever", "Consecrates the land beneath the Paladin, doing 16 Holy")):
            rows = (OUTPUT / f"{client}-spells.tsv").read_text().splitlines()
            text = next(row for row in rows if row.startswith("26573\t"))
            self.assertIn(start, text)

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
