"""Tests of data/blizzard/item_effect_texts and its generator: python3 -m unittest tools/test_gen_item_effect_texts.py"""

import json
import re
import sys
import tempfile
import unittest
from pathlib import Path
from types import SimpleNamespace

sys.path.insert(0, str(Path(__file__).resolve().parent))
from classic_db2 import Tables, table_file
from gen_item_effect_texts import MARKED, OUTPUT, RAW_AMOUNT, TALENT_TOKEN, EffectText, read_rows, write_rows
from raw_spell_texts import book_spells, shared_spells, trainer_spells
from spell_amounts import can_have_power
from spell_conditions import mark_conditions
from spell_enchants import amounts, item_levels

CLIENTS = {"era", "wrath", "mists", "retail", "ptr", "wowforever"}
CSV_FILES = {
    "Spell": """ID,Description_lang,AuraDescription_lang
1,Roll $s1d6.
2,Lasts for $M4s-$d.
3,Takes $1s2x damage.
4,Heals for $sp.
5,Deals $1s0 to $s02 damage and $s9 more.
6,Gap $s2 and $s3%.
7,Nothing $s1%.
8,Burns for $s1 damage.
9,No spell $77s1 damage.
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
20,"Hits $i within $A1 yards, up to $r yards away: $?s1&!a2[one]?s3[two][three] and $?c1[five][six]."
21,"Burns for ${$m1*$<mult>} and $<burn>$?a2[ and $<none>][]."
22,"Freezes for ${$m1+$SPN*0.5}, ${$clamp($m1,1,2)}."
23,"Freezes for ${$m1+$SPN*0.5}."
24,"Burns for ${$m1*$<half>}."
25,"Burns for ${$m1*$?s1[$nohp][2]}."
26,"Burns for ${$m1*($AP}."
27,"Burns for ${$foo($m1,1)}."
28,"Burns for ${$CLAMP($m1*-1,-5,30)} and ${$cond($gt($m1,7),$min(2,$m1),$floor(2.5))}."
29,"Burns for ${$max($AP-2*$AGI,$STA*2)} at ${$floor($pl/2)}."
90,"Gives ${$MHP*$rap+$sta-$INT-$STR}."
91,"Gives ${10+$SPI}."
92,"Gives ${$gte(2,2)+$lte(3,2)+$EQ(1,1.00005)}."
93,"Gives ${$sw1+$61sw1}, $sw1, ${$ap+$oap+$OAP+$RAP+$mhp*$pctH} and ${($m1+2))*3} more."
30,"Burns for ${$max($m1,1)*$<mastery>}$?a1[ and ${$max($m1,1)}][]."
31,"Burns for $?a1[${$max($m1,1)*$<mastery>}][$m1]."
32,"Calls $32s1 $32lImp:Imps;. $s1 $Ltarget:targets; $Lis:are; hit."
33,"Pulses every $t2 sec within $a2 or $A2 yards."
34,"Lasts $d."
74,"Lasts $34ds, not $34description."
75,"Up to $R yards."
35,"Within $a1, $A1, $rad1 and $RAD1 yards, or $a2, $a3 and $a4, every $t1 or $t2 sec."
36,"Adds $s1%, or ${$m1/100}."
37,"$s1 $lhit:hits; in $1s2 sec, $d $lhit:hits; ${$s1*2} $lhit:hits; $36s1 $lhit : hits;"
40,"Deals ${$mwb/$MWS*$m1} or $mw to $MW, not $mwx."
42,"Jumps with $f1, $F2%, ${$f1*100}% and $f; $34o1 over $34d or ${$34d+1}."
43,"${$abs(3-$m1)} ${17%$m1} ${2*3^2} ${$lt($m1,9)} ${100-2*$max(0,$PL-40)}"
44,"[$@spelldesc6|$@spelldesc44|$@spelldesc999|$@spellaura45]"
45,"A $@spelldesc44","Suffers $w1 of $@spellname8."
46,"$@switch<$m1>[a][b] $@lootspec $@class ${$m1*(1+$@versadmg)} $@spelltooltip8."
47,"In $@garrabdesc12."
70,"In $@garrabdesc1 [$@garrabdesc2|$@garrabdesc3]"
71,"$procrppm, ${$procrppm}.2 or ${$12procrppm}.1, not above level $maxcast or $17maxcast."
72,"${$procrppm}.2 procs"
73,"Not above level $17maxcast."
50,"$@speldesc1 and $s1, ${$m1*$<none>} or $<none>."
51,"$<none> and $@Spelldesc1."
52,"Both $@spelldesc51 and $@spelldesc1x"
53,"$@spellaura54"
54,"A","$@auradesc1"
48,"All $@spelldesc1x $@spelldesc49"
49,"b$@spelldesc48"
41,"Deals ${$mwb/$MWS*$m1} or $mw to $MW, ${$m1/0+1}."
62,"$5u1 of $5h%, $12h.1%, $12N, $20I, $u and $h."
63,"Every $proccooldown, $12proccooldown, $5proccooldown sec or ${$12proccooldown}.1 and ${$12proccooldown*4}."
61,"Deals ${$m1~*2}, ${$m1$*2+$m1<0} or ${$34d1*$/10;34d}."
60,"Rips for $o1, or ${$o1*6/6} over $d."
39,"Deals $999s1 for $999d, $/2;999s1 and ${$999m1*3}."
38,"$lnone:many; $?s1[$37s1][$1s1] $lhit:hits;, ${3.5-2.6} $lhit:hits;, $18s1 $lhit:hits; $37a1 $lyd:yds;"
""",
    "SpellDuration": """ID,Duration,DurationPerLevel,MaxDuration,DurationPerResource
9,60000,0,60000,0
21,-1,0,-1,0
22,4000,0,30000,4000
""",
    "SpellPower": "SpellID,PowerType,ManaCost,OptionalCost\n60,3,25,0\n60,4,1,4\n",
    "SpellRadius": "ID,Radius\n5,12\n6,8.5\n",
    "AreaTriggerCreateProperties": "ID,ShapeType,StartShapeID\n70,4,71\n80,0,81\n",
    "AreaTriggerCylinder": "ID,Radius\n71,3\n",
    "AreaTriggerSphere": "ID,MaxRadius\n81,4\n",
    "SpellRange": "ID,RangeMax_0\n4,30\n5,1.5\n",
    "SpellTargetRestrictions": "SpellID,DifficultyID,MaxTargets,MaxTargetLevel\n20,0,3,40\n",
    "SpellXDescriptionVariables": "SpellID,SpellDescriptionVariablesID\n21,1\n24,1\n30,2\n31,2\n",
    "SpellDescriptionVariables": """ID,Variables
1,"$one=$?s5[${1.1}][${1.0}]
$mult=$?s6[${1.2}][${$<one>}]
$burn=${$AP*2}
$half=$?s7[${1/2}.1][${1}]"
2,$mastery=${1+$m9/100}
""",
    "SpellAuraOptions": """SpellID,DifficultyID,ProcChance,CumulativeAura,ProcCharges,ProcCategoryRecovery,SpellProcsPerMinuteID
5,0,101,3,0,0,0
5,2,50,9,9,9000,0
12,0,0,0,2,1500,0
71,0,0,0,0,0,1
72,0,0,0,0,0,2
""",
    "SpellScaling": "SpellID\n",
    "SpellClassOptions": "SpellID\n",
    "SpellLabel": "SpellID,LabelID\n",
    "SpellLevels": "SpellID,DifficultyID,MaxLevel\n17,0,25\n",
    "SpellProcsPerMinute": "ID,BaseProcRate\n1,1.21\n2,3\n",
    "SpellProcsPerMinuteMod": "ID,SpellProcsPerMinuteID\n1,2\n",
    "GarrAbility": """ID,Description_lang
1,"Grants ${$a5} for $h5 hours, ${100-$a6*100}%."
2,"Grants $a7."
""",
    "GarrAbilityEffect": "ID,ActionValueFlat,ActionHours\n5,50,8\n6,0.94999998808,0\n",
    "ContentTuning": "ID\n",
    "ExpectedStatMod": "ID\n",
    "SpellCategories": "SpellID,DefenseType\n14,2\n15,2\n16,2\n",
    "SpellMisc": f"""SpellID,DifficultyID,RangeIndex,DurationIndex,SchoolMask,{",".join(f"Attributes_{word}" for word in range(17))}
2,0,0,9,1{",0" * 17}
8,0,0,0,4{",0" * 17}
12,0,0,9,36{",0" * 17}
13,0,0,0,2{",0" * 17}
14,0,0,0,1{",0" * 17}
15,0,0,0,1,0,0,0,{1 << 24}{",0" * 13}
16,0,0,0,1,0,0,0,{1 << 24 | 1 << 10}{",0" * 13}
17,0,0,0,2{",0" * 16},16
18,0,0,0,4{",0" * 17}
19,0,0,0,1{",0" * 17}
20,0,4,0,1{",0" * 17}
75,0,5,0,1{",0" * 17}
34,0,0,21,1{",0" * 17}
37,0,0,9,1{",0" * 17}
39,0,0,9,1{",0" * 17}
60,0,0,22,1{",0" * 17}
36,0,0,0,1{",0" * 8},{1 << 29}{",0" * 8}
""",
    "SpellEffect": """SpellID,DifficultyID,EffectIndex,Effect,EffectAura,EffectBasePointsF,Variance,Coefficient,EffectRealPointsPerLevel,EffectMiscValue_0,EffectBonusCoefficient,BonusCoefficientFromAP,EffectAuraPeriod,EffectRadiusIndex_0,EffectRadiusIndex_1,EffectChainAmplitude
93,0,0,3,0,7,0,0,0,0,0,0,0,0,0,0
61,0,0,3,0,4,0,0,0,0,0,0,0,0,0
60,0,0,6,70,5,0,0,0,0,0,0,2000,0,0
1,0,0,3,0,2,0,0,0,0,0,0,0,0,0
1,0,1,3,0,5,0,0,0,0,0,0,0,0,0
2,0,0,3,0,90,0,0,0,0,0,0,0,0,0
2,0,3,3,0,20,0,0,0,0,0,0,0,0,0
5,0,0,3,0,4,0,0,0,0,0,0,0,0,0
5,0,1,3,0,6,0,0,0,0,0,0,0,0,0
6,0,0,3,0,8,0,0,0,0,0,0,0,0,0
6,0,2,3,0,0,0,0,0,0,0,0,0,0,0
8,0,0,2,0,0,0,0,0,0,0.5,0,0,0,0
11,0,0,3,0,1,0,0,0,0,0,0,0,0,0
11,0,9,3,0,30,0,0,0,0,0,0,0,0,0
12,0,0,6,70,7,0,0,0,0,0.25,0,0,0,0
13,0,0,67,0,40,0,0,0,0,0.5,0,0,0,0
14,0,0,121,0,3,0,0,0,0,0,1.5,0,0,0
15,0,0,121,0,3,0,0,0,0,0,1.5,0,0,0
16,0,0,121,0,3,0,0,0,0,0,1.5,0,0,0
17,0,0,67,0,40,0,0,0,0,0.5,0,0,0,0
18,0,0,67,0,100,0.2,0,0,0,0,0,0,0,0
19,0,0,3,0,100,0.2,0,0,0,0,0,0,0,0
20,0,0,3,0,1,0,0,0,0,0,0,0,0,5
21,0,0,3,0,8,0,0,0,0,0,0,0,0,0
22,0,0,3,0,8,0,0,0,0,0,0,0,0,0
23,0,0,3,0,8,0,0,0,0,0,0,0,0,0
24,0,0,3,0,8,0,0,0,0,0,0,0,0,0
25,0,0,3,0,8,0,0,0,0,0,0,0,0,0
26,0,0,3,0,8,0,0,0,0,0,0,0,0,0
27,0,0,3,0,8,0,0,0,0,0,0,0,0,0
28,0,0,3,0,8,0,0,0,0,0,0,0,0,0
30,0,0,3,0,8,0,0,0,0,0,0,0,0,0
31,0,0,3,0,8,0,0,0,0,0,0,0,0,0
32,0,0,3,0,4,0,0,0,0,0,0,0,0,0
33,0,0,3,0,4,0,0,0,0,0,0,2000,5,0
35,0,0,3,0,4,0,0,0,0,0,0,2000,5,6
35,0,1,3,0,4,0,0,0,0,0,0,0,0,0
35,0,2,6,395,4,0,0,0,70,0,0,0,0,0
35,0,3,179,0,4,0,0,0,80,0,0,0,0,0
36,0,0,6,4,0,0,0,0,0,1.5,0,0,0,0
37,0,0,3,0,1,0,0,0,0,0,0,0,0,0
39,0,0,3,0,8,0,0,0,0,0,0,0,0,0
41,0,0,3,0,8,0,0,0,0,0,0,0,0,0
43,0,0,3,0,8,0,0,0,0,0,0,0,0,0
45,0,0,6,4,3,0,0,0,0,0,0,0,0,0
46,0,0,3,0,2,0,0,0,0,0,0,0,0,0
42,0,0,3,0,8,0,0,0,0,0,0,0,0,0,0.5
42,0,1,3,0,8,0,0,0,0,0,0,0,0,0,20
34,0,0,3,0,3,0,0,0,0,0,0,1000,0,0,1
""",
}


def effect_text(cache, client="retail"):
    for table, rows in CSV_FILES.items():
        table_file(cache, client, table, "1").write_text(rows)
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
            self.assertEqual(text.certain_text(9)[0], "No spell 0 damage.")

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

    def test_a_condition_stays_if_the_simulator_can_test_it(self):
        with tempfile.TemporaryDirectory() as cache:
            self.assertEqual(
                effect_text(cache).certain_text(20)[0],
                "Hits 3 within 12 yards, up to 30 yards away: $#?s1&!a2[one][$#?s3[two][three]] and $#?c1[five][six].",
            )

    def test_the_text_of_another_spell_is_in_the_text(self):
        """Nothing for the spell itself or for one that the client does not have (clean room answer 376)."""
        with tempfile.TemporaryDirectory() as cache:
            self.assertEqual(
                effect_text(cache).certain_text(44)[0], "[Gap 0 and 0%.|||Suffers 3 of $@spellname8.]"
            )

    def test_two_texts_that_contain_each_other_end_at_the_limit(self):
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            self.assertEqual(text.description(49).count("b"), 26)
            self.assertEqual(text.depth, 0)

    def test_a_token_that_fails_in_the_client_stays(self):
        """Answers 383 and 389: a failed expression keeps its source text."""
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            self.assertEqual(text.certain_text(50)[0], "$@speldesc1 and 0, $#{$m1*$<none>} or $#<none>.")
            self.assertEqual(text.certain_text(51)[0], "$#<none> and $@Spelldesc1.")
            self.assertEqual(text.certain_text(52)[0][:22], "Both $@spelldesc51 and")
            self.assertEqual(text.certain_text(53), ("", "reference to another text"))
            self.assertEqual(sorted(text.failing_spells()), [21, 50, 51])

    def test_the_first_14_characters_of_a_variable_name_count(self):
        """The examples of answer 389, a. A blank in front of the `=` is a part of the name."""
        with tempfile.TemporaryDirectory() as cache:
            variables = effect_text(cache).variables
        variables.texts[1] = "$sop = ${5}\n$agonizingratio = ${2}$next=${3}"
        for text, expanded in (
            ("$<sop>", "$#<sop>"),
            ("$<agonizingratio>", "${(2)}"),
            ("$<agonizingratioXY>", "${(2)}"),
            ("$<Next> $<next>", "$#<Next> ${(3)}"),
            ("${$<x>*2}.2 ${$<next>*2}", "$#{$<x>*2}.2 ${(3)*2}"),
        ):
            self.assertEqual(variables.expand(1, text, str), expanded)

    def test_a_name_of_the_player_stays_for_the_resolver(self):
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            self.assertEqual(
                text.certain_text(46)[0],
                "$@switch<2>[a][b] $@lootspec $@class ${2.0*(1+$@versadmg)} $@spelltooltip8.",
            )
            self.assertEqual(text.certain_text(47), ("In .", ""))

    def test_the_text_of_a_garrison_ability_has_its_amounts(self):
        """Clean room answer 376: nothing without a row or with a token that fails."""
        with tempfile.TemporaryDirectory() as cache:
            self.assertEqual(effect_text(cache).certain_text(70), ("In Grants 50 for 8 hours, 5%. [|]", ""))

    def test_a_proc_rate_that_the_player_does_not_change_is_in_the_text(self):
        """Clean room answer 460."""
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            self.assertEqual(text.certain_text(71), ("1, 1.21 or 0.0, not above level 0 or 25.", ""))
            self.assertEqual(text.resolve(71, "$procrppm, ${$procrppm}.2 or ${$12procrppm}.1"), "1, 1.21 or 0.0")
            self.assertEqual(text.certain_text(72), ("", "${expression}"))
            self.assertEqual(text.certain_text(73), ("Not above level 25.", ""))

    def test_a_level_or_a_range_without_a_row_is_zero(self):
        """Clean room answer 501."""
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            self.assertEqual(text.resolve(71, "$maxcast or $17maxcast"), "0 or 25")
            self.assertEqual(text.resolve(20, "$r and $R, not $71r; ${$R*2}"), "30 and 30, not 0; 60")
            self.assertEqual(text.resolve(20, "$75R and ${$75r*2}"), "1 and 2")

    def test_an_s_behind_a_duration_is_text(self):
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            shown = text.certain_text(34)[0].removeprefix("Lasts ").removesuffix(".")
            self.assertEqual(text.resolve(74, "Lasts $34ds, not $34description."), f"Lasts {shown}s, not $34description.")

    def test_a_variable_is_replaced_by_its_definition(self):
        """An undefined name in a branch stays in that branch."""
        with tempfile.TemporaryDirectory() as cache:
            self.assertEqual(
                effect_text(cache).certain_text(21)[0],
                "Burns for ${8.0*$#?s6[(1.2)][($#?s5[(1.1)][(1.0)])]} and ${($AP*2)}$#?a2[ and $#<none>][].",
            )

    def test_the_power_in_an_expression_stays(self):
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            self.assertEqual(text.certain_text(23)[0], "Freezes for ${8.0+$SPN*0.5}.")
            self.assertEqual(text.certain_text(22)[0], "Freezes for ${8.0+$SPN*0.5}, 2.")
            self.assertEqual(text.certain_text(26), ("", "${expression}"))

    def test_an_expression_has_functions(self):
        """`floor` is in clean room answer 319, D3; the other functions are INFERRED."""
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            self.assertEqual(text.certain_text(27), ("", "${expression}"))
            self.assertEqual(text.certain_text(28)[0], "Burns for -5 and 2.")
            self.assertEqual(
                text.certain_text(29)[0], "Burns for ${max($AP-2*$AGI,$STA*2)} at ${floor($pl/2)}."
            )

    def test_the_values_and_the_functions_of_answer_366_are_known(self):
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            self.assertEqual(text.certain_text(90)[0], "Gives ${$MHP*$rap+$sta-$INT-$STR}.")
            self.assertEqual(text.certain_text(92)[0], "Gives 2.")

    def test_the_tokens_and_the_extra_bracket_of_answer_442_are_known(self):
        """`$sw1` is `$s1`, and the text behind the `)` that closes nothing has no effect."""
        with tempfile.TemporaryDirectory() as cache:
            self.assertEqual(
                effect_text(cache).certain_text(93)[0],
                "Gives 11, 7, ${$ap+$oap+$OAP+$RAP+$mhp*$pctH} and 9 more.",
            )

    def test_a_definition_ends_at_its_first_bracket(self):
        """Answer 442, e: `%` and `--2H, DW` have no effect. The decimals are in the text of `$<name>`, not in the
        number in another `${...}`."""
        with tempfile.TemporaryDirectory() as cache:
            variables = effect_text(cache).variables
        variables.texts[1] = (
            "$CAP=$?s1[${$AP*0.98}][${$OAP*2}]--2H, DW\n$chance=${$m1/3}.1%\n$imp=$?s2[${100}][{${0}]\n"
            "$one=$?s3[${1.5}.1][${2}]"
        )
        for text, expanded in (
            ("$<CAP>", "${$#?s1[($AP*0.98)][($OAP*2)]}"),
            ("$<chance>%", "${($m1/3)}.1%"),
            ("${$<chance>*2}", "${($m1/3)*2}"),
            ("$<imp>", "${$#?s2[(100)][(0)]}"),
            ("$<one>", "$#?s3[${(1.5)}.1][${(2)}]"),
        ):
            self.assertEqual(variables.expand(1, text, mark_conditions), expanded)

    def test_the_spirit_is_known_on_forever_and_wrath(self):
        for client, result in (("retail", ("", "spirit of the player")),
                               ("wowforever", ("Gives ${10+$SPI}.", "")),
                               ("wrath", ("Gives ${10+$SPI}.", ""))):
            with tempfile.TemporaryDirectory() as cache:
                self.assertEqual(effect_text(cache, client).certain_text(91), result)

    def test_a_mastery_spell_has_a_row_with_its_coefficient(self):
        """Clean room answer 366, e."""
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            self.assertEqual(text.certain_text(36)[0], "Adds $#1s%, or ${$#1m/100}.")
            text.keep_raw_amounts([(1, "$36s1")])
            self.assertEqual(text.level_amounts.effect_rows[(36, 1)], "level\tmastery=1.5")

    def test_a_raw_amount_with_a_factor_has_its_row(self):
        found = [m.groups()[:2] for m in RAW_AMOUNT.finditer("$/1000;s1 $/10;36s1 $*2;m1")]
        self.assertEqual(found, [("", "s"), ("36", "s"), ("", "m")])

    def test_the_factor_changes_the_chain_amplitude(self):
        """Clean room answers 323, D and 366, a: as Execute (5308)."""
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            text.chain_amplitude = lambda spell, index: 0.3
            self.assertEqual(text.TOKEN.sub(lambda m: text.token(1, m, False), "$*10;F1"), "3")

    def test_the_factor_of_mas_is_the_first_coefficient_of_the_mastery_spell(self):
        """Clean room answer 461, 2: 36 has 1.5, 1 has none, and 0 is no spell."""
        with tempfile.TemporaryDirectory() as cache:
            table_file(cache, "retail", "ChrSpecialization", "1").write_text("ID,MasterySpellID_0\n5,36\n6,1\n7,0\n")
            text = effect_text(cache)
            text.keep_raw_amounts([(1, "$1u")])
            text.keep_mastery_factors()
            rows = text.level_amounts.effect_rows
            self.assertEqual((rows[(36, 0)], rows[(1, 0)]), ("counts\tmas=1.5", "counts\tu=0 mas=1"))
            self.assertNotIn((0, 0), rows)

    def test_a_variable_with_a_function_has_its_value_in_each_branch(self):
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            self.assertEqual(text.certain_text(30)[0], "Burns for 9$#?a1[ and 8][].")
            self.assertEqual(text.certain_text(31)[0], "Burns for $#?a1[9][8].")

    def test_a_plural_uses_the_last_number_of_an_amount_or_an_expression(self):
        """Clean room answer 366, f: not the number of a time or a radius."""
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache, "wowforever")
            self.assertEqual(
                text.certain_text(37)[0],
                "1 hit in 5 sec, 1 min hits 2 hits $#1s $lhit : hits;",
            )
            self.assertEqual(
                text.certain_text(38)[0],
                "many $#?s1[1][2] $#?s1[hit][hits], 1 hit, ${90:110} hits 0 yds",
            )

    def test_a_spell_that_the_client_does_not_have_is_the_current_spell(self):
        """Clean room answer 366, b."""
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            self.assertEqual(text.certain_text(39)[0], "Deals 8 for 1 min, 4 and 24.")
            text.keep_raw_amounts([(39, "$999s1 for $998d and $1s1")])
            self.assertEqual(
                text.level_amounts.effect_rows,
                {
                    (999, 0): "missing\t",
                    (998, 0): "missing\t",
                    (39, 0): "lasts\td=60",
                    (39, 1): "level\tlow=8 high=8",
                    (1, 1): "level\tlow=2 high=2",
                },
            )

    def test_a_value_of_a_weapon_stays_for_the_resolver(self):
        """Clean room answer 366, a and d: a division by 0 is 0."""
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            self.assertEqual(text.certain_text(41)[0], "Deals ${$mwb/$MWS*8.0} or $mw to $MW, 1.")
            self.assertEqual(text.certain_text(40)[0], "")

    def test_a_chain_amplitude_and_a_duration_without_an_end(self):
        """Clean room answer 366, a and b."""
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            self.assertEqual(
                text.certain_text(42)[0], "Jumps with 0.5, 20%, 50% and 0.5; 0 over until canceled or 1."
            )
            text.keep_raw_amounts([(42, "$f1 $F2 $34o1 $34bc1 $34d")])
            self.assertEqual(
                text.level_amounts.effect_rows,
                {
                    (34, 0): "endless\td=-0.001",
                    (34, 1): "level\tlow=3 high=3 bc=0.0 ticks=0.0",
                    (42, 1): "level\tlow=8 high=8 f=0.5",
                    (42, 2): "level\tlow=8 high=8 F=20",
                },
            )

    def test_a_passive_spell_and_a_negative_period_have_no_tick(self):
        """Clean room answer 371, b."""
        with tempfile.TemporaryDirectory() as cache:
            passive, negative = effect_text(cache), effect_text(cache)
        passive.misc[12]["Attributes_0"] = str(0x40)
        negative.effects[(12, 0)]["EffectAuraPeriod"] = "-1000"
        self.assertEqual([text.ticks(12, 0) for text in (passive, negative)], [0, 0])

    def test_a_total_has_the_duration_of_the_combo_points(self):
        """Clean room answer 397, 1: as Rupture (1943), 24 seconds and 12 ticks, without another factor."""
        with tempfile.TemporaryDirectory() as cache:
            self.assertEqual(effect_text(cache).certain_text(60)[0], "Rips for 60, or 60 over 24 sec.")

    def test_a_total_that_the_player_changes_keeps_its_token_and_its_period(self):
        """Clean room answer 718, C: haste and one tick more, with the default period."""
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
        text.misc[12] |= {"Attributes_5": str(0x2200)}
        self.assertEqual(text.tick_fields(12, 0), {"every": "5200", "longer": "1", "haste": "1"})
        text.misc[12]["Attributes_5"] = "0"
        self.assertEqual(list(text.tick_fields(12, 0)), ["ticks"])

    def test_the_characters_behind_a_name_in_an_expression_have_no_effect(self):
        """Clean room answer 397, 2."""
        with tempfile.TemporaryDirectory() as cache:
            self.assertEqual(effect_text(cache).certain_text(61)[0], "Deals 8, 12 or 0.")

    def test_the_functions_and_operators_of_an_expression(self):
        """Clean room answer 366, d. The resolver has the level."""
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            self.assertEqual(text.certain_text(43)[0], "5 1 18 1 ${100-2*max(0,$PL-40)}")

    def test_two_plurals_use_the_number_in_front(self):
        with tempfile.TemporaryDirectory() as cache:
            self.assertEqual(effect_text(cache).certain_text(32)[0], "Calls 4 Imps. 4 targets are hit.")

    def test_only_a_radius_above_the_effects_is_the_first_one(self):
        """Clean room answer 366, c: a period that is not there is the default."""
        for client, period in (("retail", "5.2"), ("wowforever", "5.2"), ("mists", "5")):
            with tempfile.TemporaryDirectory() as cache:
                text = effect_text(cache, client)
                self.assertEqual(
                    text.certain_text(33)[0], f"Pulses every {period} sec within 12 or 12 yards."
                )

    def test_a_radius_is_of_its_effect_only(self):
        """Clean room answer 366, c: the second radius is first, and an area trigger has its own size."""
        with tempfile.TemporaryDirectory() as cache:
            self.assertEqual(
                effect_text(cache).certain_text(35)[0],
                "Within 8, 8, 12 and 8 yards, or 0, 3 and 4, every 2 or 5.2 sec.",
            )

    def test_a_raw_text_gets_the_rows_of_its_periods_and_radii(self):
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            text.keep_raw_amounts([(33, "$t1, $t2, $a1 and $A7 of $AP"), (35, "$35a2 and $a1")])
            rows = {key: row.split("\t")[1] for key, row in text.level_amounts.effect_rows.items()}
        self.assertEqual(rows[(33, 2)], "t=5.2")
        self.assertEqual(rows[(33, 1)], "low=4 high=4 A=12.0 a=12.0 t=2")
        self.assertEqual(rows[(35, 1)], "low=4 high=4 a=8.5")
        self.assertEqual(rows[(35, 2)], "low=4 high=4 a=0.0")

    def test_a_duration_without_an_end(self):
        for client, end in (("mists", "until cancelled"), ("ptr", "until canceled")):
            with tempfile.TemporaryDirectory() as cache:
                self.assertEqual(effect_text(cache, client).certain_text(34)[0], f"Lasts {end}.")

    def test_each_branch_in_an_expression_is_calculated(self):
        """The first branch of 25 has a value of the player, so its text has the last branch only."""
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            self.assertEqual(
                text.certain_text(24)[0], "Burns for ${8.0*$#?s7[(1/2)][(1)]}."
            )
            self.assertEqual(text.certain_text(25)[0], "Burns for 16.")

    def test_conditions(self):
        for text, marked in (
            ("$?a1[x]?s2[y][z].", "$#?a1[x][$#?s2[y][z]]."),
            ("$?s1[x].", "s1[x]."),
            ("$? s1[x] \n\n[y].", "$#?s1[x][y]."),
            ("$?s1[x] ?s2[y] $?s3[z][q].", "$#?s1[x][y] $#?s3[z][q]."),
            ("$?s1[x]$?s2[y].", "$#?s1[x][y]."),
            ("$?s1][x][y].", "$#?s1[x][y]."),
            ("$?|CFFgreen|r $d", "|CFFgreen|r $d"),
            ("$???d. A", "??d. A"),
            ("$?c1[x]?s2[y][z].", "$#?c1[x][$#?s2[y][z]]."),
            ("$?pc1[x]?$s2[y][z].", "$#?s2[y][z]."),
            ("$?$p4[x][y].", "$#?p4[x][y]."),
            ("$?(s1|s2)[x]?c3[y][z].", "$#?(s1|s2)[x][$#?c3[y][z]]."),
            ("$?s1&!(s2 | $c3)[x][y].", "$#?s1&!(s2|c3)[x][y]."),
            ("$?$PL>=25[x]?FAC[y][z].", "$#?PL>=25[x][$#?FAC[y][z]]."),
            ("$?e1[x]?$w1>0[y][z].", "z."),
        ):
            self.assertEqual(mark_conditions(text), marked)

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

    def test_the_counts_of_a_spell(self):
        """Clean room answer 394, 5. The rows are the ones of no special difficulty."""
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            self.assertEqual(text.certain_text(62)[0], "31 of 101%, 0.0%, 2, 3, 0 and 101.")
            rows = text.named_spell_rows([(12, "$h $n $u $5u $5h $20i $62h for $d")])
        self.assertEqual(
            rows,
            {
                (12, 0): "lasts\td=60 h=0 n=2 u=0",
                (5, 0): "counts\th=101 u=3",
                (20, 0): "counts\ti=3",
                (62, 0): "counts\th=101",
            },
        )

    def test_the_proc_cooldown_is_cut_in_the_text_and_exact_in_an_expression(self):
        """Clean room answer 460."""
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            shown = text.certain_text(63)[0]
            rows = text.named_spell_rows([(12, "$proccooldown $5proccooldown $62proccooldown $h")])
        self.assertEqual(shown, "Every 0, 1, 0 sec or 1.5 and 6.")
        self.assertEqual(
            rows,
            {
                (12, 0): "counts\th=0 proccooldown=1.5",
                (5, 0): "counts\tproccooldown=0",
                (62, 0): "counts\tproccooldown=0",
            },
        )

    def test_wrath_and_era_have_the_rules_of_mists(self):
        """Without the table SpellScaling. The coefficient of the spell power stays in the row."""
        for client in ("wrath", "era"):
            with tempfile.TemporaryDirectory() as cache:
                for table, rows in CSV_FILES.items():
                    if table not in ("SpellScaling", "ExpectedStatMod"):
                        table_file(cache, client, table, "1").write_text(rows)
                text = EffectText(Tables(client, cache, "1"))
                self.assertEqual(text.certain_text(8)[0], "Burns for $#1s damage.")
                rows = text.level_amounts.effect_rows
                self.assertNotIn("always", str(rows))
                self.assertIn("sp=0.5", str(rows) + str(text.level_amounts.__dict__))

    def test_the_sex_of_the_player_stays_for_the_resolver(self):
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            text.spells[1]["Description_lang"] = "Heals $Ghis:her; friend $gt(1,2)."
            self.assertEqual(text.certain_text(1)[0], "")
            text.spells[1]["Description_lang"] = "Heals $Ghis:her; friend."
            self.assertEqual(text.certain_text(1)[0], "Heals $Ghis:her; friend.")


class TalentAmountTest(unittest.TestCase):
    """Only effect 2 of spell 1 changes with the rank of a talent."""

    def read(self, spell, description):
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            text.changeable = frozenset({(1, 1)})
            text.spells[spell]["Description_lang"] = description
            return text, text.certain_text(spell)

    def test_only_the_amount_that_changes_keeps_its_token(self):
        text, found = self.read(1, "Deals $s1 and $s2, ${$s2*2} in all.")
        self.assertEqual(found, ("Deals 2 and $1s2, ${$1s2*2} in all.", ""))
        self.assertEqual(self.read(3, "Takes $1s2 and $1s1.")[1], ("Takes $1s2 and 2.", ""))

    def test_a_text_with_such_an_amount_stays_outside_the_text_that_contains_it(self):
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            text.changeable = frozenset({(1, 1)})
            text.spells[1]["Description_lang"] = "Deals $s2."
            text.spells[5]["Description_lang"] = "Deals $s1."
            text.spells[3]["Description_lang"] = "$@spelldesc1 $@spelldesc5"
            self.assertEqual(text.certain_text(3)[0], "$@spelldesc1 Deals 4.")
            self.assertEqual(text.outside, {1})

    def test_a_text_keeps_the_tokens_of_its_enchant(self):
        shown = "Adds $ec1, $5ecs2 and $ec2s1% for $ecd, from $ecim to $5ecix."
        self.assertEqual(self.read(3, shown)[1], (shown, ""))

    def test_an_amount_of_an_enchant_is_rounded_away_from_zero(self):
        """Clean room answer 486: no lowest amount, and no stored amount for points of 0."""
        levels = SimpleNamespace(scale_curve=lambda *_: "Gem2", curves={"Gem2": {35: "2.5"}})
        row = {"ScalingClass": "-4", "Flags": "32", "MaxLevel": "35"}
        row |= {f"EffectPointsMin_{i}": "7" for i in range(3)}
        for points, shown in ((("0.18", "0", "0.2"), [0, 0, 1]), (("-0.2", "-0.18", "1"), [-1, 0, 3])):
            self.assertEqual(amounts(levels, row | {f"EffectScalingPoints_{i}": p for i, p in enumerate(points)}), shown)

    def test_a_text_keeps_the_tokens_of_the_player_and_calculations_with_an_enchant(self):
        for shown in ("Adds $ec1 $pri up to $ctrmax2067.", "Less by ${$ec2s1/-60000} min."):
            self.assertEqual(self.read(3, shown)[1], (shown, ""))
        self.assertEqual(self.read(3, "Up to $ctrmax807.")[1], ("Up to $ctrmax807.", ""))

    def test_an_item_level_of_an_older_era_is_an_error(self):
        row = {"ID": "7", "ItemLevelMin": "10", "ItemLevelMax": "344"}
        for client, era in (("retail", "0"), ("ptr", "2"), ("wowforever", "1")):
            self.assertEqual(item_levels(client, row | {"ItemSquishEraID": era}), ("10", "344"), client)
        with self.assertRaises(ValueError):
            item_levels("retail", row | {"ItemSquishEraID": "1"})

    def test_a_text_with_an_enchant_stays_outside_the_text_that_contains_it(self):
        with tempfile.TemporaryDirectory() as cache:
            text = effect_text(cache)
            text.spells[1]["Description_lang"] = "Adds $ec1."
            text.spells[5]["Description_lang"] = "Adds $ec1 for $Q."
            text.spells[3]["Description_lang"] = "Now: $@spelldesc1"
            self.assertEqual(text.certain_text(3), ("Now: $@spelldesc1", ""))
            self.assertEqual(text.outside, {1})
            text.spells[3]["Description_lang"] = "Now: $@spelldesc5"
            self.assertEqual(text.certain_text(3), ("", "$Q"))

    def test_the_highest_level_of_a_target(self):
        for text, shown in (("Level $v or lower.", "0"), ("Level $20v or lower.", "40"), ("Level $20V or lower.", "40")):
            self.assertEqual(self.read(5, text)[1], (f"Level {shown} or lower.", ""))

    def test_a_digit_behind_such_an_amount_is_an_error(self):
        self.assertEqual(self.read(1, "Deals $s2$s1.")[1], ("", "digit behind an amount of a talent"))


class RowTest(unittest.TestCase):
    def test_a_text_keeps_its_line_breaks(self):
        rows = [("2", "", "One.\r\n\r\n Two.  Three. "), ("5", "h", "\nFour\n"), ("9", "", "Last.\n5 x")]
        with tempfile.TemporaryDirectory() as folder:
            path = Path(folder) / "rows.tsv"
            write_rows(path, rows)
            self.assertEqual(read_rows(path), rows)
            with self.assertRaises(ValueError):
                write_rows(path, [("2", "", "a\tb")])


class CommittedTextTest(unittest.TestCase):
    def test_each_marker_of_a_text_has_its_row(self):
        """Also `$/77;#213m` in Flametongue Weapon: the simulator stops at a marker without a row."""
        for client in CLIENTS:
            texts = (OUTPUT / f"{client}-spells.tsv").read_text()
            rows = {row.split("\t")[0] for row in (OUTPUT / f"{client}-amounts.tsv").read_text().splitlines()}
            self.assertEqual(set(re.findall(r"#(\d+)[A-Za-z]", texts)) - rows, set(), client)

    def test_the_aura_texts_have_the_book_and_the_seeded_auras(self):
        """1130 is only a debuff of the Forever target. 19750 has no aura text."""
        parts = {"retail": "Intellect increased by $w1%.", "wowforever": "Increases Intellect by $s1."}
        for client, expected in parts.items():
            texts = {key: text for key, _, text in read_rows(OUTPUT / f"{client}-auras.tsv")}
            self.assertEqual(texts["1459"], expected)
            self.assertNotIn("19750", texts)
        self.assertIn("1130", texts)

    def test_default_enchants_and_argument_spells(self):
        for client in ("retail", "ptr"):
            rows = dict(row.split("\t", 1) for row in (OUTPUT / f"{client}-amounts.tsv").read_text().splitlines())
            # Enchant 6617 names 390116 in slot 2.
            self.assertEqual(rows["389417.0"], "counts\tec=4,0,0,5,390116,0,0,60,0,10,120 "
                             "ec199986=5,0,0,5,390117,0,0,60,0,10,120 ec200028=6,0,0,5,390119,0,0,60,0,10,120")
            self.assertEqual(rows["390116.1"], "level\tlow=3 high=3")
            # Ranks 13 and 14 only: the first row, enchant 7962.
            self.assertEqual(rows["1236057.0"], "counts\tec=15,186,0,63,7,0,0,80,0,120,0 "
                             "ec243953=19,232,0,63,7,0,0,80,0,120,0")
            # Flag 0x20 and MaxLevel 1: the amount of level 1, not of level 25.
            self.assertEqual(rows["389519.0"], "counts\tec=23,0,0,82,0,0,1,1,0,50,80 "
                             "ec200005=30,0,0,82,0,0,1,1,0,50,80 ec200047=38,0,0,82,0,0,1,1,0,50,80")
            # Clean room answer 485: the stored item levels.
            self.assertTrue(rows["1233394.0"].endswith(",350,0"))
            self.assertTrue(rows["1315084.0"].endswith(",266,344"))

    def test_the_enchant_of_an_item_has_its_text_and_its_amounts(self):
        """The spells of the items 244642 (Retail, PTR) and 273483 (Forever)."""
        for client, spell, part in (("retail", "1243979", "$ec1"), ("ptr", "1243979", "$ec1"),
                                    ("wowforever", "13421", "increase armor by $ec1.")):
            texts = {key: text for key, _, text in read_rows(OUTPUT / f"{client}-spells.tsv")}
            self.assertIn(part, texts[spell])
            amounts = dict(row.split("\t", 1) for row in (OUTPUT / f"{client}-amounts.tsv").read_text().splitlines())
            for key, text in texts.items():
                if re.search(r"(?i)\$ec", text):
                    self.assertIn("ec=", amounts[f"{key}.0"], (client, key))

    def test_word_of_glory_has_the_second_low_level_factor(self):
        """The row of 130551 in the text of 85673: clean room answer 323, A3."""
        texts = {key: text for key, _, text in read_rows(OUTPUT / "mists-spells.tsv")}
        amounts = dict(row.split("\t", 1) for row in (OUTPUT / "mists-amounts.tsv").read_text().splitlines())
        row = re.search(r"\$#(\d+)s", texts["85673"])[1]
        self.assertIn(" nerf=0.25 nerf_level=80 ", amounts[row])

    def test_the_spells_with_the_index_0_have_a_text(self):
        """The seven spells of clean room answer 327, A8."""
        spells = {"1253133", "282553", "383675", "449340", "405066", "422652", "1241529"}
        for client in ("retail", "ptr"):
            found = {key for key, _, text in read_rows(OUTPUT / f"{client}-spells.tsv") if text}
            self.assertEqual(spells - found, set(), client)

    def test_a_retail_text_with_other_effects_is_replaced(self):
        for client, start in (("mists", "Consecrates the land beneath you, causing ${$#"),
                              ("wowforever", "Consecrates the land beneath the Paladin, doing 16 Holy")):
            texts = {key: text for key, _, text in read_rows(OUTPUT / f"{client}-spells.tsv")}
            self.assertIn(start, texts["26573"])

    def test_a_retail_text_with_another_duration_or_radius_is_replaced(self):
        """The amounts of these texts are the same, or there are none."""
        for client, spell, start in (("mists", "3411", "while the target remains within 25 yards"),
                                     ("mists", "91023", "that enemy's armor for 10 sec"),
                                     ("wowforever", "8122", "within 8 yards to flee for $8122d.")):
            texts = {key: text for key, _, text in read_rows(OUTPUT / f"{client}-spells.tsv")}
            self.assertIn(start, texts.get(spell, ""), spell)

    def test_a_retail_text_with_other_words_is_replaced(self):
        """5502 has other words, and 2008 only other spaces. 475 of Mists is the same text and has no row."""
        for client, spell, part in (("mists", "99", "disorienting all enemies within 10 yards for 3 sec."),
                                    ("mists", "2008", "health and mana.  Cannot be cast"),
                                    ("ptr", "1319011", "additional $#"),
                                    ("wowforever", "5502", "Only one type of tracking"),
                                    ("wrath", "853", "interrupts non-player spellcasting for 3 sec."),
                                    ("era", "26573", "beneath Paladin, doing $#o Holy damage over 8 sec")):
            texts = {key: text for key, _, text in read_rows(OUTPUT / f"{client}-spells.tsv")}
            self.assertIn(part, re.sub(r"\$#\d+", "$#", texts.get(spell, "")), spell)
            if client == "mists":
                self.assertNotIn("475", texts)

    def test_a_level_amount_keeps_its_factor(self):
        """The least and the most damage of Flametongue Weapon (8024), and 8 times the damage of Vampiric Touch (48159)."""
        for client, spell, part in (("era", "8024", "Each hit causes $/77;#m to $/25;#M additional"),
                                    ("wrath", "48159", "it will cause $*8;#s damage")):
            texts = {key: text for key, _, text in read_rows(OUTPUT / f"{client}-spells.tsv")}
            self.assertIn(part, re.sub(r"#\d+", "#", texts.get(spell, "")), client)

    def test_each_spell_of_a_spellbook_or_a_trainer_has_a_text_or_a_reason(self):
        """107 is Block. The default player is a Paladin, so his book does not show 1953 (Blink) and 100 (Charge)."""
        provenance = json.loads((OUTPUT / "provenance.json").read_text())
        for client in CLIENTS:
            book = book_spells(client)
            self.assertTrue({"era": {107, 1953, 100}, "retail": {1953, 100}}.get(client, {1953}) <= book, client)
            texts = {int(key) for key, _, _ in read_rows(OUTPUT / f"{client}-spells.tsv")}
            left_out = set(map(int, provenance[client]["book spells left out"]))
            book |= trainer_spells(client)
            self.assertEqual(book - texts - shared_spells() - left_out, set(), client)

    def test_the_spells_that_trainer_spells_and_talents_lead_to_keep_their_texts(self):
        """A text of Judgement of Light names 20185, of Judgement of Wisdom 20186. Frostbite triggers 12494, Clearcasting
        of the druid is 34754, Divine Hymn triggers 64844. 47632 and 19993 only share a name with a trainer spell."""
        helpers = {"wrath": ("20185", "20186", "12494", "34754", "64844", "47632"), "era": ("19993",)}
        for client, spells in helpers.items():
            texts = {key for key, _, text in read_rows(OUTPUT / f"{client}-spells.tsv")}
            self.assertEqual(set(spells) - texts, set(), client)
        auras = {key: text for key, _, text in read_rows(OUTPUT / "wrath-auras.tsv")}
        self.assertEqual(auras["12494"], "Frozen.")
        self.assertIn("causing the attacker to be healed", auras["20185"])

    def test_wrath_and_era_have_only_the_raw_variables_of_the_client(self):
        """66109 of Wrath and 974, 1329 and 469059 of Era name a variable that they do not define. 772 of Wrath has the
        damage of the weapon itself; 22570 has the damage of the player."""
        failures = {"wrath": ["66109"], "era": ["974", "1329", "469059"]}
        for client, spells in failures.items():
            texts = {key: text for key, _, text in read_rows(OUTPUT / f"{client}-spells.tsv")}
            self.assertEqual([key for key, text in texts.items() if re.search(r"\$#[<{]", text)], spells)
            weapons = {key for key, text in texts.items() if re.search(r"(?i:\$[mor]w[bs])", text)}
            if client == "wrath":
                self.assertEqual(len(weapons), 14)
                self.assertIn("($MWB+$mwb)/2+$AP/14*$MWS", texts["772"])
                self.assertIn("$MWS*", texts["21084"])
                self.assertIn("$rwb", texts["26679"])
                self.assertIn("$mw", texts["22570"])
            else:
                self.assertFalse(weapons)
                self.assertIn("shielded target for $#<heal>.  This", texts["974"])
                self.assertIn("  6 charges.  Lasts 10 min.  ", texts["974"])

    def test_a_spell_without_a_text_in_the_client_has_an_empty_row(self):
        empty = {"mists": {"33757", "52172", "115869", "127850"}, "wowforever": {"6603"},
                 "wrath": {"33757", "52172"}, "era": {"6603", "16191"}}
        for client in ("retail", "ptr", "mists", "wowforever", "wrath", "era"):
            found = {key for key, _, text in read_rows(OUTPUT / f"{client}-spells.tsv") if not text.strip()}
            self.assertEqual(found, empty.get(client, set()), client)

    def test_a_retail_text_with_an_unreadable_variable_is_replaced(self):
        """14161 has `$b1`. The resolver has the variables of 31935, so its text stays."""
        for client in ("retail", "ptr", "mists"):
            texts = {key: text for key, _, text in read_rows(OUTPUT / f"{client}-spells.tsv")}
            self.assertIn("20% chance per combo point", texts.get("14161", ""), client)
            self.assertEqual("31935" in texts, client == "mists", client)

    def test_the_spells_in_the_own_text_of_a_talent_have_texts(self):
        """Holy Armaments contains the texts of 432496 and 432502, which no other source has."""
        for client in ("retail", "ptr"):
            texts = {key: text for key, _, text in read_rows(OUTPUT / f"{client}-spells.tsv")}
            self.assertIn("gain an absorb shield for 15.0% of your max health", texts.get("432496", ""), client)
            self.assertIn("reduced above 5. Lasts 20 sec.", texts.get("432502", ""), client)

    def test_a_text_in_a_constant_has_rows(self):
        """Devotion Aura 465 of Forever."""
        rows = (OUTPUT / "wowforever-amounts.tsv").read_text().splitlines()
        self.assertIn("465.1\tlevel\tlow=55 high=55 a=30.0", rows)

    def test_the_amounts_of_a_talent_have_tokens_and_rows(self):
        """268501 contains the text of 259491, whose amount the talent of 268501 does not change by itself."""
        parts = {"retail": {"378285": "(1+($378285s2/100))", "268501": "$@spelldesc259491", "259491": "$259491s1"},
                 "ptr": {"268501": "$@spelldesc259491"}, "wowforever": {}, "mists": {}, "wrath": {}, "era": {}}
        for client, expected in parts.items():
            texts = {key: text for key, _, text in read_rows(OUTPUT / f"{client}-spells.tsv")}
            for spell, part in expected.items():
                self.assertIn(part, texts.get(spell, ""), f"{client} {spell}")
            keys = {row.split("\t")[0] for row in (OUTPUT / f"{client}-amounts.tsv").read_text().splitlines()}
            tokens = {token for text in texts.values() for token in TALENT_TOKEN.findall(text)}
            self.assertEqual(bool(tokens), client in ("retail", "ptr", "wowforever"), client)
            self.assertEqual({re.sub(r"\$(\d+)[a-zA-Z](\d*)", lambda it: f"{it[1]}.{it[2] or 0}", token) for token in tokens} - keys, set(), client)

    def test_no_text_has_a_raw_token(self):
        """A mark with a digit behind it is an amount whose index was lost."""
        lost_index = re.compile(r"(?:\}|\$#\d+[smoSMO])\d")
        paths = sorted(OUTPUT.glob("*-spells.tsv")) + sorted(OUTPUT.glob("*-learn.tsv"))
        self.assertEqual({path.stem.split("-")[0] for path in paths}, CLIENTS)
        for path in paths:
            rows = read_rows(path)
            self.assertEqual("".join("\t".join(row) + "\n" for row in rows), path.read_bytes().decode())
            for row in rows:
                text = row[2]
                self.assertNotIn("$", MARKED.sub("", TALENT_TOKEN.sub("1", text)), f"{path.name} {row}")
                self.assertIsNone(lost_index.search(text), f"{path.name} {row}")


if __name__ == "__main__":
    unittest.main()
