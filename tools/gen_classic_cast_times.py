"""Generate data/cast_times/<client>.tsv from the SpellMisc and SpellCastTimes tables.

Usage: python3 tools/gen_classic_cast_times.py CACHE_DIR
One row holds a cast time in milliseconds and the spells that have it. A spell
without a row is instant, except the spells that `cast_time` leaves out.
"""

import sys
from collections import defaultdict
from pathlib import Path

from classic_db2 import BUILDS, Tables

OUTPUT = Path(__file__).resolve().parent.parent / "data/cast_times"


def cast_time(row):
    """Milliseconds, or None.

    The formula for times that change with the level (`PerLevel`) is unknown; no
    class spell uses one. A negative base (hunter shots) is not a cast time.
    """
    base = int(row["Base"])
    return base if base > 0 and int(row["PerLevel"]) == 0 else None


def generate(client, cache):
    tables = Tables(client, cache)
    times = {index: cast_time(row) for index, row in tables.by_id("SpellCastTimes").items()}
    spells = defaultdict(list)
    for row in tables.rows("SpellMisc"):
        time = times.get(int(row["CastingTimeIndex"]))
        if row["DifficultyID"] == "0" and time:
            spells[time].append(int(row["SpellID"]))
    rows = [f"{time}\t{' '.join(map(str, sorted(ids)))}" for time, ids in sorted(spells.items())]
    header = tables.header(f"Spell cast times of the {client} client: milliseconds, spell IDs")
    OUTPUT.mkdir(parents=True, exist_ok=True)
    (OUTPUT / f"{client}.tsv").write_text("\n".join(header + rows) + "\n")
    print(client, sum(map(len, spells.values())), "spells,", len(rows), "cast times")


if __name__ == "__main__":
    for client in BUILDS:
        generate(client, sys.argv[1])
