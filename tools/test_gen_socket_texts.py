"""Tests of gen_socket_texts.py."""

import unittest
from types import SimpleNamespace

from gen_socket_texts import bonus_rows, enchant_text, gem_rows


def item(item_id, gem=0, bonus=0, socket=0):
    row = {"ID": item_id, "Gem_properties": gem, "Socket_match_enchantment_ID": bonus}
    row |= {"SocketType_0": socket, "SocketType_1": 0, "SocketType_2": 0}
    return {key: str(value) for key, value in row.items()}


def tables(*items):
    gems = {7: {"Type": "2", "Enchant_ID": "70"}, 8: {"Type": "4", "Enchant_ID": "0"}}
    return SimpleNamespace(rows=lambda _: items, by_id=lambda _: gems)


def enchantment(name):
    row = {"Name_lang": name, "ScalingClass": "0"}
    return row | {f"EffectPointsMin_{place}": str(place + 5) for place in range(3)}


class SocketTexts(unittest.TestCase):
    def test_a_gem_has_its_colors_and_its_enchantment(self):
        rows = gem_rows(tables(item(1, gem=7), item(2, gem=8), item(3)))
        self.assertEqual(list(rows), [(1, 2, "70")])

    def test_only_an_item_with_a_socket_has_a_bonus(self):
        rows = bonus_rows(tables(item(1, bonus=90, socket=2), item(2, bonus=90), item(3, socket=2)))
        self.assertEqual(list(rows), [(1, "", "90")])

    def test_the_text_has_the_amounts_of_the_enchantment(self):
        text = SimpleNamespace(level_amounts=None, resolve=lambda _, name: name.replace("$9s1", "3"))
        self.assertEqual(enchant_text(text, enchantment("+$k1 Haste and $9s1%")), "+5 Haste and 3%")
        self.assertEqual(enchant_text(text, enchantment("+4 Agility")), "+4 Agility")
        self.assertIsNone(enchant_text(text, enchantment("+$8s1 All Stats")))


if __name__ == "__main__":
    unittest.main()
