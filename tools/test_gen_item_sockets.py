"""Tests of `gen_item_sockets.py`."""

import unittest

from gen_item_sockets import merged, socket_types


class SocketTest(unittest.TestCase):
    def test_a_row_gives_its_three_types(self):
        row = {"ID": "5", "SocketType_0": "2", "SocketType_1": "7", "SocketType_2": "0"}
        self.assertEqual(socket_types([row]), {5: (2, 7, 0)})

    def test_two_clients_share_a_list_without_the_items_that_have_no_socket(self):
        retail, ptr = {9: (1, 0, 0), 3: (0, 0, 0)}, {9: (1, 0, 0), 4: (18, 16, 0)}
        self.assertEqual(list(merged([retail, ptr]).items()), [(4, (18, 16, 0)), (9, (1, 0, 0))])

    def test_a_shared_item_with_other_sockets_is_an_error(self):
        for other in ((0, 0, 0), (2, 0, 0)):
            with self.assertRaises(ValueError):
                merged([{9: (1, 0, 0)}, {9: other}])


if __name__ == "__main__":
    unittest.main()
