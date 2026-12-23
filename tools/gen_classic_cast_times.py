"""Generate data/cast_times/<client>.tsv and data/channel_times/<client>.tsv.

Cast times: SpellMisc and SpellCastTimes. Channel times: SpellMisc and SpellDuration.

Usage: python3 tools/gen_classic_cast_times.py CACHE_DIR
One row holds a time in milliseconds and the spells that have it. A spell
without a cast row is instant, except the spells that `cast_time` leaves out.
"""

import sys
from collections import defaultdict
from pathlib import Path

from classic_db2 import BUILDS, Tables

DATA = Path(__file__).resolve().parent.parent / "data"
# Attributes_1 bits of a channeled spell (docs/specs/spell-cast-times.md).
CHANNELED = 0x4 | 0x40


def cast_time(row):
    """Milliseconds, or None.

    The formula for times that change with the level (`PerLevel`) is unknown; no
    class spell uses one. A negative base (hunter shots) is not a cast time.
    """
    base = int(row["Base"])
    return base if base > 0 and int(row["PerLevel"]) == 0 else None


def channel_time(row):
    """Milliseconds, or None.

    A duration of -1 or 0 has no end. Lock Jaw (48628, Wrath) has a range of
    durations with an unknown rule.
    """
    base = int(row["Duration"])
    return base if base > 0 and row["MaxDuration"] == row["Duration"] else None


def is_channeled(misc):
    return int(misc["Attributes_1"]) & CHANNELED != 0


# Directory, title, time table, its reader, its index in SpellMisc, spell filter.
KINDS = [
    ("cast_times", "cast", "SpellCastTimes", cast_time, "CastingTimeIndex", lambda misc: True),
    ("channel_times", "channel", "SpellDuration", channel_time, "DurationIndex", is_channeled),
]


def generate(client, cache, kind):
    directory, title, table, read_time, index, is_included = kind
    tables = Tables(client, cache)
    times = {key: read_time(row) for key, row in tables.by_id(table).items()}
    spells = defaultdict(list)
    for misc in tables.rows("SpellMisc"):
        time = times.get(int(misc[index]))
        if misc["DifficultyID"] == "0" and time and is_included(misc):
            spells[time].append(int(misc["SpellID"]))
    rows = [f"{time}\t{' '.join(map(str, sorted(ids)))}" for time, ids in sorted(spells.items())]
    header = tables.header(f"Spell {title} times of the {client} client: milliseconds, spell IDs")
    output = DATA / directory
    output.mkdir(parents=True, exist_ok=True)
    (output / f"{client}.tsv").write_text("\n".join(header + rows) + "\n")
    print(client, title, sum(map(len, spells.values())), "spells,", len(rows), "times")


if __name__ == "__main__":
    for client in BUILDS:
        for kind in KINDS:
            generate(client, sys.argv[1], kind)
