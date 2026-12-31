"""Tests of the durations in texts: python3 -m unittest tools/test_spell_durations.py"""

import tempfile
import unittest
from pathlib import Path

from classic_db2 import Tables, table_file
from spell_durations import DurationForms, SpellDurations, STRING_FILES

TABLE = Path(__file__).resolve().parent.parent / "tests/data/spell_duration_texts.tsv"
DURATIONS = {
    "retail": """ID,Duration,MaxDuration,DurationPerResource
1,4000,34000,4000
2,0,5000,1000
3,10000,8000,0
4,-1,-1,0
5,9000,0,0
""",
    "mists": """ID,Duration,DurationPerLevel,MaxDuration
1,4000,0,34000
2,0,0,5000
3,10000,0,8000
4,-1,0,-1
5,9000,0,0
""",
}
MISC = "SpellID,DurationIndex,Attributes_0\n10,1,0\n11,1,0\n12,2,0\n13,3,0\n14,4,0\n15,5,0\n16,0,0\n17,3,64\n"
# 11 costs one combo point and at most 4 more, 12 up to 7; 10 costs energy.
POWER = "SpellID,PowerType,ManaCost,OptionalCost\n10,3,25,0\n11,4,1,4\n11,3,25,0\n12,4,1,6\n"


def durations(client):
    with tempfile.TemporaryDirectory() as cache:
        for table, rows in {"SpellDuration": DURATIONS[client], "SpellMisc": MISC, "SpellPower": POWER}.items():
            table_file(cache, client, table, "1").write_text(rows)
        tables = Tables(client, cache, "1")
        return SpellDurations(tables, {int(row["SpellID"]): row for row in tables.rows("SpellMisc")})


class DurationTest(unittest.TestCase):
    def test_the_forms_of_each_client(self):
        lines = [line.split("\t") for line in TABLE.read_text().splitlines() if not line.startswith("#")]
        clients = {client: column for column, names in enumerate(lines[0][1:], 1) for client in names.split()}
        for client in STRING_FILES:
            forms = DurationForms(client)
            for line in lines[1:]:
                self.assertEqual(forms.text(int(line[0])), line[clients[client]], (client, line[0]))

    def test_the_shown_duration(self):
        """Clean room answer 394, 4: the combo points of the cost, the maximum, and a passive spell."""
        for client, shown in (
            ("retail", {10: 4000, 11: 24000, 12: 5000, 13: 8000, 14: -1, 15: 0, 16: 0, 17: -1}),
            ("mists", {10: 4000, 11: 4000, 12: 0, 13: 8000, 14: -1, 15: 0, 16: 0, 17: -1}),
        ):
            found = durations(client)
            self.assertEqual({spell: found.milliseconds(spell) for spell in shown}, shown, client)


if __name__ == "__main__":
    unittest.main()
