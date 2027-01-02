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
from classic_db2 import MAINLINE_BUILDS, Tables, table_file
from gen_spell_table import (
    ANY_UNIT,
    ATTACK_ACTION,
    AUTO_REPEAT,
    CLIENTS,
    CORPSE_ALLY,
    DATA,
    ENEMY_UNIT,
    FRIENDLY_ACTION,
    FRIENDLY_UNIT,
    HARMFUL,
    HARMFUL_ACTION,
    HELPFUL,
    ITEM,
    ITEM_ID,
    NOT_FOUND_BY_NAME,
    Spell,
    build_table,
    check_table,
    source_rows,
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
SPELL_MISC = """SpellID,DifficultyID,SpellIconFileDataID,SchoolMask,Attributes_0,Attributes_2,Attributes_4,Attributes_7
7,2,999,127,96,1,0,0
7,0,135812,4,0,2,0,0
300,0,11,16,65,0,0,0
70000,0,135812,1,33,1,0,0
20,0,136243,2,18,32,16777217,0
44511,0,0,0,96,0,-1,0
4,5,12,4,64,0,0,0
"""
SPELL = """ID,NameSubtext_lang
70000,Rang 1
7,Rank 1
300,Rank 1
"""
SPELL_EFFECT = """SpellID,DifficultyID,EffectIndex,Effect,EffectAttributes,ImplicitTarget_0,ImplicitTarget_1
7,0,1,6,0,1,0
7,0,0,2,0,6,0
300,4,0,2,4096,6,21
70000,0,0,78,0,25,0
70000,0,2,6,0,0,57
44511,0,0,113,0,121,0
"""
TARGETS = """SpellID,DifficultyID,Targets
4,0,32768
20,0,1536
300,0,258
300,0,512
7,3,32768
7,0,16384
44511,0,2097152
"""
ENEMY = ENEMY_UNIT + HARMFUL + HARMFUL_ACTION
FRIEND = HELPFUL + FRIENDLY_ACTION
ANY_FRIEND = FRIEND + ANY_UNIT + FRIENDLY_UNIT
EPEE_FLAGS = 2 + 64 + ANY_FRIEND + ATTACK_ACTION
ROWS = [
    (4, Spell("No Misc Row", flags=8)),
    (7, Spell("Fireball", 135812, "Rank 1", school=4, target=6, flags=ENEMY + ITEM, effects=2)),
    (20, Spell("", 136243, school=2, flags=4 + 16 + 32 + ATTACK_ACTION + AUTO_REPEAT)),
    (300, Spell("Fireball", 11, "Rank 1", school=16, flags=1 + ANY_FRIEND)),
    (44511, Spell("No Icon", target=121, flags=7 + FRIEND + ITEM_ID + NOT_FOUND_BY_NAME, effects=1)),
    (70000, Spell("Épée", 135812, "Rang 1", school=1, target=25, flags=EPEE_FLAGS, effects=3)),
]
SOURCES = {
    "SpellName": SPELL_NAME,
    "SpellMisc": SPELL_MISC,
    "Spell": SPELL,
    "SpellEffect": SPELL_EFFECT,
    "SpellTargetRestrictions": TARGETS,
}


def flags_of(client, effects, mask=0):
    """The flags of one spell with the effects `(attributes, first target, second target)`."""
    effect_rows = [f"1,0,{i},2,{a},{b},{c}" for i, (a, b, c) in enumerate(effects)]
    with tempfile.TemporaryDirectory() as name:
        folder = Path(name)
        for table, rows in (
            ("SpellEffect", effect_rows),
            ("SpellTargetRestrictions", [f"1,0,{mask}"] if mask else []),
        ):
            header = SOURCES[table].partition("\n")[0]
            text = "\n".join([header, *rows, ""])
            table_file(folder, client, table).write_text(text)
        return target_flags(Tables(client, folder)).get(1, 0)


class SpellTableTest(unittest.TestCase):
    def test_a_table_has_the_values_of_its_source_tables(self):
        with tempfile.TemporaryDirectory() as name:
            folder = Path(name)
            for table, text in SOURCES.items():
                table_file(folder, "era", table).write_text(text)
            write_table("era", folder, folder)
            data = (folder / "spells_era.bin").read_bytes()
            self.assertEqual(read_table(data), ROWS)
            self.assertEqual(data, FIXTURE.read_bytes())
            provenance = json.loads((folder / "spells_era.provenance.json").read_text())
            keys = ("spells", "without_icon", "without_name", "auto_repeat")
            self.assertEqual([provenance[key] for key in keys], [6, 2, 1, 1])

    def test_the_corpse_target_of_an_effect_counts_on_retail_ptr_and_forever_only(self):
        with tempfile.TemporaryDirectory() as name:
            folder = Path(name)
            for client in CLIENTS:
                table_file(folder, client, "SpellTargetRestrictions").write_text(TARGETS)
                table_file(folder, client, "SpellEffect").write_text(SPELL_EFFECT)
                with self.subTest(client):
                    expected = CORPSE_ALLY if client in MAINLINE_BUILDS else 0
                    flags = target_flags(Tables(client, folder))[44511]
                    self.assertEqual(flags & CORPSE_ALLY, expected)

    def test_the_class_of_a_spell_comes_from_its_mask_then_from_all_effects(self):
        cases = (
            ("an enemy in the second effect", [(0, 1, 0), (0, 6, 0)], 0, HARMFUL),
            ("an enemy in the second target", [(0, 22, 15)], 0, HARMFUL),
            ("the attribute of an effect", [(0x1000, 1, 0)], 0, HARMFUL),
            ("one ally", [(0, 21, 0)], 0, HELPFUL),
            ("a neutral effect and the caster", [(0, 25, 0), (0, 1, 0)], 0, HELPFUL),
            ("any unit", [(0, 25, 0)], 0, 0),
            ("the ally of the mask is first", [(0, 6, 0)], 0x182, HELPFUL),
            ("the enemy of the mask", [(0, 1, 0)], 0x82, HARMFUL),
            ("any unit of the mask", [(0, 6, 0)], 0x2, 0),
            ("another bit of the mask", [(0, 6, 0)], 0x8000, HARMFUL),
        )
        for client in CLIENTS:
            for name, effects, mask, expected in cases:
                with self.subTest(name, client=client):
                    flags = flags_of(client, effects, mask)
                    self.assertEqual(flags & (HARMFUL | HELPFUL), expected)

    def test_three_targets_have_a_class_on_some_clients_only(self):
        for client in CLIENTS:
            mainline, new = client in MAINLINE_BUILDS, client in ("ptr", "wowforever")
            expected = {53: HARMFUL * mainline, 61: HELPFUL * (not mainline), 153: HELPFUL * new}
            for target, kind in expected.items():
                with self.subTest(target, client=client):
                    flags = flags_of(client, [(0, target, 0)])
                    self.assertEqual(flags & (HARMFUL | HELPFUL), kind)

    def test_an_action_reads_the_first_effect_only_on_retail_ptr_and_forever(self):
        cases = (
            ("an enemy", [(0, 6, 0)], HARMFUL_ACTION, HARMFUL_ACTION),
            ("an enemy in the second effect", [(0, 1, 0), (0, 6, 0)], 0, HARMFUL_ACTION),
            ("an area around the caster", [(0, 22, 15)], 0, HARMFUL_ACTION),
            ("the caster", [(0, 1, 0)], 0, FRIENDLY_ACTION),
            ("one ally", [(0, 21, 0)], FRIENDLY_ACTION, FRIENDLY_ACTION),
        )
        for client in CLIENTS:
            for name, effects, mainline, classic in cases:
                with self.subTest(name, client=client):
                    flags = flags_of(client, effects) & (HARMFUL_ACTION | FRIENDLY_ACTION)
                    self.assertEqual(flags, mainline if client in MAINLINE_BUILDS else classic)

    def test_a_missing_column_is_an_error(self):
        columns = (
            ("SpellMisc", "Attributes_0", "Attributes_2", "Attributes_4", "Attributes_7"),
            ("SpellEffect", "Effect", "EffectAttributes", "ImplicitTarget_0", "ImplicitTarget_1"),
            ("SpellTargetRestrictions", "Targets"),
        )
        with tempfile.TemporaryDirectory() as name:
            folder = Path(name)
            for table, text in SOURCES.items():
                table_file(folder, "era", table).write_text(text)
            for table, *names in columns:
                path, header = table_file(folder, "era", table), SOURCES[table].partition("\n")[0]
                for column in names:
                    other = [column + "x" if c == column else c for c in header.split(",")]
                    path.write_text(SOURCES[table].replace(header, ",".join(other), 1))
                    with self.subTest(column), self.assertRaises(KeyError):
                        source_rows(Tables("era", folder))
                path.write_text(SOURCES[table])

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
