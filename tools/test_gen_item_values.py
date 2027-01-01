"""Tests of `gen_item_values.py` with small tables."""

import struct
import unittest

import gen_item_values as values


def sparse(item_id, **columns):
    row = {f"{limit}Damage_{place}": "0" for limit in ("Min", "Max") for place in range(5)}
    row |= {f"Resistances_{school}": "0" for school in range(7)}
    row |= {"ID": item_id, "ItemDelay": "0", "DmgVariance": "0", "DamageType": "0", "QualityModifier": "0"}
    return row | columns


def item(class_id, *schools):
    schools = [*schools, 0, 0, 0, 0, 0][:5]
    return {"ClassID": class_id} | {f"DamageType_{place}": school for place, school in enumerate(schools)}


class FixtureTables:
    def __init__(self, client, tables):
        self.client, self.tables = client, tables

    def rows(self, name):
        return self.tables[name]

    def by_id(self, name):
        return {int(row["ID"]): row for row in self.rows(name)}


class RowTest(unittest.TestCase):
    def test_each_damage_has_the_school_of_its_place_in_item(self):
        poker = sparse(7682, MinDamage_0="21", MaxDamage_0="39", MinDamage_1="5", MaxDamage_1="7")
        entries = values.row_damages({7682: item(2, 0, 2)}, {7682: poker})
        self.assertEqual(
            [values.DAMAGE.unpack(entry) for entry in entries], [(7682, 21, 39, 0, 0), (7682, 5, 7, 1, 2)]
        )

    def test_a_damage_with_a_fraction_is_an_error(self):
        with self.assertRaises(ValueError):
            values.row_damages({1: item(2)}, {1: sparse(1, MaxDamage_0="1.5")})

    def test_resistances_have_the_order_of_the_tooltip_and_no_holy(self):
        columns = {f"Resistances_{school}": str(school * 10) for school in range(7)}
        (entry,) = values.row_resistances({5: sparse(5, **columns)})
        self.assertEqual(values.RESISTANCE.unpack(entry), (5, 60, 20, 30, 40, 50))
        self.assertEqual(values.row_resistances({5: sparse(5, Resistances_1="9")}), [])

    def test_armor_keeps_its_sign(self):
        (entry,) = values.row_armor({5: sparse(5, Resistances_0="-50"), 6: sparse(6)})
        self.assertEqual(values.ARMOR.unpack(entry), (5, -50))


class WeaponTest(unittest.TestCase):
    def test_only_weapons_and_their_flags(self):
        rows = {
            9: sparse(9, ItemDelay="2600", DmgVariance="0.6000000238", DamageType="3", Flags_1="512", Flags_4="256"),
            8: sparse(8, ItemDelay="1000"),
        }
        entries = values.weapons({9: item(2), 8: item(4)}, rows, (2,))
        both = values.CASTER | values.REDUCED
        self.assertEqual([values.WEAPON.unpack(entry) for entry in entries], [(9, 2600, 60, 3, both)])

    def test_a_modifier_is_kept_for_the_classes_that_read_it(self):
        rows = {8: sparse(8, QualityModifier="5"), 9: sparse(9, QualityModifier="-20"), 10: sparse(10)}
        items = {8: item(4), 9: item(2), 10: item(2)}
        for classes, want in [((2,), [(9, -20.0)]), ((2, 4), [(8, 5.0), (9, -20.0)])]:
            entries = values.modifiers(items, rows, classes)
            self.assertEqual([values.MODIFIER.unpack(entry) for entry in entries], want)

    def test_a_variance_that_the_format_cannot_hold_is_an_error(self):
        with self.assertRaises(ValueError):
            values.weapon(sparse(9, DmgVariance="0.123"))


class StatTest(unittest.TestCase):
    @staticmethod
    def row(item_id, *stats, **columns):
        """Each stat: type, share of a socket, allocation, amount."""
        row = {"ID": item_id}
        for place in range(values.STATS):
            kind, share, allocation, amount = (*stats, *[(-1, 0, 0, 0)] * values.STATS)[place]
            row[f"StatModifier_bonusStat_{place}"] = str(kind)
            row[f"StatPercentageOfSocket_{place}"] = str(share)
            row[f"StatModifier_bonusAmount_{place}"] = str(amount)
            row[f"StatPercentEditor_{place}"] = str(allocation)
            row[f"{values.MISTS_ALLOCATION}_{place}"] = str(allocation + 1)
        return row | columns

    def lists(self, sections):
        unpacked = [values.STAT_LIST.unpack(entry) for entry in sections["stat_lists"]]
        return [(item_id, place // 16, place % 16) for item_id, place in unpacked]

    def test_items_with_the_same_stats_share_them(self):
        one, two = (7, 0, 10, 0), (4, 0.5, 20, 0)
        rows = {3: self.row(3, one, two), 1: self.row(1, two), 2: self.row(2, one, two), 4: self.row(4)}
        sections = values.item_stats(rows, "retail")
        self.assertEqual(self.lists(sections), [(1, 0, 1), (2, 1, 2), (3, 1, 2)])
        kinds = [values.STAT_KIND.unpack(entry) for entry in sections["stat_kinds"]]
        self.assertEqual(kinds, [(4, 0.5), (7, 0), (4, 0.5)])

    def test_each_client_has_only_the_numbers_that_it_reads(self):
        rows = {1: self.row(1, (7, 0, 10, 5))}
        for client, allocations, amounts in [("era", [], [5]), ("mists", [11], [5]), ("retail", [10], [])]:
            sections = values.item_stats(rows, client)
            for name, want in [("stat_allocations", allocations), ("stat_amounts", amounts)]:
                self.assertEqual([values.STAT_NUMBER.unpack(entry)[0] for entry in sections[name]], want, client)


class LevelTest(unittest.TestCase):
    def test_a_gap_is_an_error(self):
        tables = FixtureTables("mists", {"T": [{"ID": 1, "A": "1.5"}, {"ID": 3, "A": "2"}]})
        with self.assertRaises(ValueError):
            values.level_table(tables, "T", ["A"])
        tables.tables["T"].append({"ID": 2, "A": "0.25"})
        self.assertEqual([struct.unpack("<f", row)[0] for row in values.level_table(tables, "T", ["A"])], [1.5, 0.25, 2])

    def test_the_curve_is_straight_between_its_points(self):
        points = [(2, 10), (6, 20)]
        self.assertEqual([values.curve_value(points, level) for level in (1, 2, 4, 6, 9)], [10, 10, 15, 20, 20])

    def test_block_has_one_curve_for_each_quality(self):
        curves = [{"CurveID": str(90 + quality), "Type": "35", "Subtype": str(quality)} for quality in range(5)]
        points = [
            {"CurveID": str(90 + quality), "Pos_0": str(level), "Pos_1": str(level * quality * 0.5)}
            for quality in range(5)
            for level in (1, 3)
        ]
        tables = FixtureTables("wowforever", {"GlobalCurve": curves, "CurvePoint": points})
        rows = [struct.unpack("<5f", row) for row in values.block_table(tables)]
        self.assertEqual(rows, [(0, 1, 1, 2, 2), (0, 1, 2, 3, 4), (0, 2, 3, 5, 6)])

    def test_the_clients_read_different_tables(self):
        needs = values.needs_table
        self.assertTrue(needs("wowforever", "ItemDamageRanged"))
        self.assertFalse(needs("retail", "ItemDamageRanged"))
        self.assertTrue(needs("mists", "ItemArmorShield"))
        self.assertFalse(needs("era", "ItemArmorShield"))


if __name__ == "__main__":
    unittest.main()
