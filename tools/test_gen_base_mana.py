import ast
import unittest

import gen_base_mana


def committed(client):
    """The Rust rows without `&` are a Python literal."""
    text = (gen_base_mana.OUTPUT / f"{client}.rs").read_text()
    return dict(ast.literal_eval(text.replace("&", "")))


class BaseMana(unittest.TestCase):
    def test_classes_follow_their_name_and_classes_without_mana_have_no_row(self):
        text = "Level\tRogue\tDruid\tPaladin\tAdventurer\n1\t0\t5.000\t7\t9\n2\t0\t6\t8\t9\n"
        self.assertEqual(gen_base_mana.class_rows(text), [(2, [7, 8]), (11, [5, 6])])

    def test_a_fraction_a_missing_level_and_an_unknown_class_stop_the_generator(self):
        for text in ("Level\tMage\n1\t1.5\n", "Level\tMage\n2\t1\n", "Level\tBard\n1\t1\n"):
            with self.assertRaises(ValueError):
                gen_base_mana.class_rows(text)

    def test_the_committed_values(self):
        for client, number, level, value in (
            ("retail", 2, 90, 250000),
            ("ptr", 2, 90, 250000),
            ("mists", 2, 60, 880),
            ("mists", 2, 90, 60000),
            ("mists", 5, 90, 300000),
            ("wowforever", 2, 60, 1512),
            ("wowforever", 8, 60, 1213),
        ):
            with self.subTest(client=client, number=number, level=level):
                self.assertEqual(committed(client)[number][level - 1], value)


if __name__ == "__main__":
    unittest.main()
