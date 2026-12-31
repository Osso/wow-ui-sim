"""Tests of gen_shown_item_types.py."""

import unittest

from gen_shown_item_types import match_arms, shown_subclasses


def row(item_class, subclass, name="Mace", flags=0):
    return {"ClassID": str(item_class), "SubClassID": str(subclass), "DisplayName_lang": name, "DisplayFlags": str(flags)}


class ShownItemTypes(unittest.TestCase):
    def test_a_hidden_or_nameless_subclass_is_not_shown(self):
        rows = [row(2, 7), row(2, 4, flags=2), row(2, 9, flags=1), row(2, 14, flags=3), row(2, 5, name=""), row(4, 1)]
        self.assertEqual(shown_subclasses(rows, 2), [4, 7])

    def test_clients_with_the_same_list_share_an_arm(self):
        arms = match_arms({2: {"retail": [0, 9], "ptr": [0, 9], "era": [0]}})
        self.assertEqual(
            [arm.strip() for arm in arms],
            ["(Retail | Ptr, 2) => &[0, 9],", "(Era | Anniversary, 2) => &[0],"],
        )


if __name__ == "__main__":
    unittest.main()
