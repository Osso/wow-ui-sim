"""Tests of gen_socket_texts.py."""

import unittest
from types import SimpleNamespace

from gen_socket_texts import bonus_rows, clauses, enchant_text, gem_rows, rust_conditions


def item(item_id, gem=0, bonus=0, socket=0):
    row = {"ID": item_id, "Gem_properties": gem, "Socket_match_enchantment_ID": bonus}
    row |= {"SocketType_0": socket, "SocketType_1": 0, "SocketType_2": 0}
    return {key: str(value) for key, value in row.items()}


def tables(*items):
    gems = {7: {"Type": "2", "Enchant_ID": "70"}, 8: {"Type": "4", "Enchant_ID": "0"}}
    return SimpleNamespace(rows=lambda _: items, by_id=lambda _: gems)


def enchantment(name, scaling=0, highest=0, flags=0):
    row = {"Name_lang": name, "ScalingClass": scaling, "MaxLevel": highest, "Flags": flags}
    row |= {f"EffectPointsMin_{place}": place * 5 for place in range(3)}
    row |= {f"EffectScalingPoints_{place}": place + 0.5 for place in range(3)}
    return {key: str(value) for key, value in row.items()}


def condition(*found):
    row = {"ID": "1"}
    for place in range(5):
        color, code, other, count = found[place] if place < len(found) else (0, 0, 0, 0)
        row |= {f"Lt_operandType_{place}": str(color), f"Operator_{place}": str(code)}
        row |= {f"Rt_operandType_{place}": str(other), f"Rt_operand_{place}": str(count)}
    return row


class SocketTexts(unittest.TestCase):
    def test_a_gem_has_its_colors_and_its_enchantment(self):
        rows = gem_rows(tables(item(1, gem=7), item(2, gem=8), item(3)))
        self.assertEqual(list(rows), [(1, 2, "70")])

    def test_only_an_item_with_a_socket_has_a_bonus(self):
        rows = bonus_rows(tables(item(1, bonus=90, socket=2), item(2, bonus=90), item(3, socket=2)))
        self.assertEqual(list(rows), [(1, "", "90")])

    def test_a_stored_amount_is_at_least_1(self):
        text = SimpleNamespace(level_amounts=None, resolve=lambda _, name: name.replace("$9s1", "3"))
        self.assertEqual(enchant_text(text, enchantment("+$k2 Haste and $9s1%")), ("", "+5 Haste and 3%"))
        self.assertEqual(enchant_text(text, enchantment("+$k1 Agility")), ("", "+1 Agility"))
        self.assertEqual(enchant_text(text, enchantment("+$8s1 All Stats")), ("", "+$8s1 All Stats"))

    def test_the_letters_of_an_amount_need_a_digit(self):
        text = SimpleNamespace(level_amounts=None)
        random = enchantment("+$i Stamina (+$n/+$f)")
        self.assertEqual(enchant_text(text, random, True), ("", "+0 Stamina (++"))
        self.assertIsNone(enchant_text(text, random))
        self.assertEqual(enchant_text(text, enchantment("+$n2 and $f3, $k.")), ("", "+5 and 10, "))

    def test_a_scaling_amount_has_its_curve_and_its_levels(self):
        for client, last in (("retail", 123), ("mists", 100)):
            text = SimpleNamespace(level_amounts=SimpleNamespace(client=client, scale_curve=lambda *_: "Gem2"))
            found = enchant_text(text, enchantment("+$k1 Agility", scaling=-4))
            self.assertEqual(found, (f"Gem2 25 {last} 0.5 1.5 2.5", "+{1} Agility"))
            found = enchant_text(text, enchantment("+$k1 Agility", scaling=-4, highest=80, flags=32))
            self.assertEqual(found, ("Gem2 1 80 0.5 1.5 2.5", "+{1} Agility"))

    def test_the_clauses_keep_their_order(self):
        found = list(clauses(condition((4, 5, 0, 2), (4, 3, 3, 0))))
        self.assertEqual(found, [(3, None, 2), (3, 2, 1)])
        self.assertIn("\n    (9, &[(3, None, 2), (3, Some(2), 1)]),\n", rust_conditions([(9, found)]))
        with self.assertRaises(ValueError):
            list(clauses(condition((4, 2, 3, 0))))


if __name__ == "__main__":
    unittest.main()
