import tempfile
import unittest
from pathlib import Path

from classic_db2 import Tables, table_file
from talent_points import changes, point_rows

ROWS = """ID,TraitDefinitionID,EffectIndex,OperationType,CurveID
4,9,0,1,12
1,9,1,0,10
2,7,0,0,10
3,7,0,1,11
5,8,0,0,10
6,8,0,-1,10
"""
CURVES = "ID,Type,Flags\n10,0,0\n11,0,0\n12,2,0\n13,1,0\n"
POINTS = """Pos_0,Pos_1,ID,CurveID,OrderIndex
2,100,1,10,1
1,0,2,10,0
0,1,3,11,0
2,2.5,4,11,1
0,0,5,12,0
99,99,6,12,2
0,99,7,12,1
1,1,8,13,0
2,2,9,13,1
"""


def read(rows=ROWS):
    with tempfile.TemporaryDirectory() as cache:
        for table, text in (("TraitDefinitionEffectPoints", rows), ("Curve", CURVES), ("CurvePoint", POINTS)):
            table_file(cache, "retail", table, "1").write_text(text)
        return list(point_rows(changes(Tables("retail", cache, "1"))))


class TalentPointsTest(unittest.TestCase):
    def test_the_last_row_of_an_effect_counts_and_the_points_keep_their_order(self):
        """The last row of 8 has the operation -1, so it changes nothing."""
        self.assertEqual(
            read(), ["7.1\t1\t0\t0:1 2:2.5\n", "9.1\t1\t2\t0:0 0:99 99:99\n", "9.2\t0\t0\t1:0 2:100\n"]
        )

    def test_a_curve_without_a_method_stops_the_generator(self):
        for curve, kind in ((13, "type 1 with 2"), (99, "type none with 0")):
            with self.assertRaisesRegex(ValueError, f"definition 5, effect 3: .* {kind} points"):
                read(ROWS + f"7,5,2,0,{curve}\n")


if __name__ == "__main__":
    unittest.main()
