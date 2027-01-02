#!/usr/bin/env python3
"""Write data/blizzard/achievements/wrath.tsv: achievement categories, achievements and statistics.

Usage: tools/gen_wrath_achievements.py CACHE_DIR OUTPUT

Rows:
  C  category ID, parent ID, name
  A  ID, category ID, faction (0 Horde, 1 Alliance, -1 both), previous ID, points, flags,
     icon file ID, name, description, reward
"""

import sys
from pathlib import Path

from classic_db2 import Tables

# The highest ID of the 3.3.5a content ("Collector's Edition: Mini Thor"). The table is of
# the 2022-2023 Classic client, which adds IDs from 15018. INFERRED from the ID gap.
LAST_ID = 4824

CATEGORY = ("ID", "Parent", "Name_lang")
ACHIEVEMENT = ("ID", "Category", "Faction", "Supercedes", "Points", "Flags", "IconFileID",
               "Title_lang", "Description_lang", "Reward_lang")


def clean(text):
    return " ".join(text.split())


def lines(tables):
    def order(row):
        return int(row["Ui_order"]), int(row["ID"])

    original = (row for row in tables.rows("Achievement") if int(row["ID"]) <= LAST_ID)
    achievements = sorted(original, key=order)
    categories = sorted(tables.rows("Achievement_Category"), key=order)
    # INFERRED: a category without content ("BCC") is not in the client list.
    used = {row["Category"] for row in achievements} | {row["Parent"] for row in categories}
    for row in (row for row in categories if row["ID"] in used):
        yield "\t".join(["C", *(clean(row[name]) for name in CATEGORY)])
    for row in achievements:
        yield "\t".join(["A", *(clean(row[name]) for name in ACHIEVEMENT)])


def main():
    cache, output = map(Path, sys.argv[1:])
    tables = Tables("wrath", cache)
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text("\n".join([*tables.header("Wrath achievements"), *lines(tables)]) + "\n")


if __name__ == "__main__":
    main()
