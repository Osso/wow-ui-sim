"""Tests of gen_shown_item_types.py."""

import unittest

from gen_shown_item_types import free_off_hand_weapons, match_arms, mount_categories, one_table, shown_subclasses


def row(item_class, subclass, name="Mace", flags=0):
    return {"ClassID": str(item_class), "SubClassID": str(subclass), "DisplayName_lang": name, "DisplayFlags": str(flags)}


class ShownItemTypes(unittest.TestCase):
    def test_a_hidden_or_nameless_subclass_is_not_shown(self):
        rows = [row(2, 7), row(2, 4, flags=2), row(2, 9, flags=1), row(2, 14, flags=3), row(2, 5, name=""), row(4, 1)]
        self.assertEqual(shown_subclasses(rows, 2), [(4, "Mace"), (7, "Mace")])

    def test_clients_with_the_same_list_share_an_arm(self):
        arms = match_arms({2: {"retail": [(0, "Axe"), (9, "Bow")], "ptr": [(0, "Axe"), (9, "Bow")], "era": [(0, "Axe")]}})
        self.assertEqual(
            [arm.strip() for arm in arms],
            ['(Retail | Ptr, 2) => &[(0, "Axe"), (9, "Bow")],', '(Era | Anniversary, 2) => &[(0, "Axe")],'],
        )

    def test_an_off_hand_weapon_with_the_flag_is_free(self):
        def item(number, flags, kind="22"):
            return {"ID": str(number), "InventoryType": kind, "Flags_2": str(flags)}

        rows = [item(1, 0x80000), item(2, 0x40000), item(3, 0x80000, "13"), item(4, 0x880000)]
        self.assertEqual(free_off_hand_weapons(rows), ({1, 4}, {2}))

    def test_the_first_teaching_spell_selects_the_mount_category(self):
        types = [{"ID": str(number), "Type": str(flags)} for number, flags in ((230, 0), (248, 5), (231, 2))]
        mounts = [{"SourceSpellID": str(spell), "MountTypeID": kind} for spell, kind in ((10, "248"), (11, "231"), (12, "9"))]
        effects = [(1, 1, 11, 6, 1), (1, 2, 10, 6, 0), (2, 3, 0, 6, 0), (2, 4, 11, 6, 1), (3, 5, 12, 6, 0), (4, 6, 10, 0, 0)]
        self.assertEqual(mount_categories(effects, mounts, types), {1: 1, 2: 2, 3: 0})

    def test_a_different_value_in_two_clients_stops(self):
        self.assertEqual(one_table([{1: 0}, {1: 0, 2: 1}]), {1: 0, 2: 1})
        with self.assertRaises(SystemExit):
            one_table([{1: 0}, {1: 1}])


if __name__ == "__main__":
    unittest.main()
