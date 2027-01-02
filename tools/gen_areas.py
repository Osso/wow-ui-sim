#!/usr/bin/env python3
"""Generate data/blizzard/areas: the areas of each client and those around the start place.

CLIENT.tsv has the AreaTable rows: ID, parent ID, 1 for a subzone, name. Retail and PTR
have their names in `sim_data_profile::area_names_retail`.
CLIENT-start.tsv has the areas of the terrain file (ADT) with the start place: 16 x 16
pieces of 33 yards, as runs of equal area IDs in row-major order. The first line has the
world map, the column and the row of the file. PTR reads the Retail tables.

Usage: python3 tools/gen_areas.py
"""

import argparse
import csv
import json
import struct
from collections import namedtuple

from gen_zone_position_grid import ROOT as DB2
from gen_zone_position_grid import Source, runs

OUTPUT = DB2.parent / "areas"
TILE_YARDS = 1600 / 3
PIECES = 16
SUB_ZONE = 0x40000000  # INFERRED from the rows: `AreaTable.Flags_0`.
# `Map.WdtFileDataID`. The older clients do not export this column.
AZEROTH_WDT = 775971
KHAZ_ALGAR_WDT = 4540695

# `position` is `DEFAULT_PLAYER_MAP_POSITION`; `maps` has the `UiMapAssignment` rows.
Start = namedtuple("Start", "maps ui_map position wdt")
CLIENTS = {
    "era": ("1.15.9.70003", Start("era-1.15.9.70003", 1429, (0.42, 0.65), AZEROTH_WDT)),
    "wowforever": (
        "1.60.1.71619",
        Start("wowforever-1.60.1.70707", 1436, (0.533, 0.493), AZEROTH_WDT),
    ),
    "mists": ("5.5.4.70268", Start("mists-5.5.4.70268", 37, (0.42, 0.65), AZEROTH_WDT)),
    "retail": (
        "12.1.5.70783",
        Start("retail-12.1.5.70783", 2248, (0.497, 0.472), KHAZ_ALGAR_WDT),
    ),
    # Its terrain does not name the district of a city.
    "wrath": ("3.4.3.54261", None),
}


def chunks(data):
    offset = 0
    while offset + 8 <= len(data):
        size = struct.unpack_from("<I", data, offset + 4)[0]
        yield data[offset : offset + 4][::-1], data[offset + 8 : offset + 8 + size]
        offset += 8 + size


def terrain_tile(assignment, position):
    """The column and row of the terrain file at a position of the UI map."""
    low_x, low_y, high_x, high_y = (float(assignment[f"Region_{i}"]) for i in (0, 1, 3, 4))
    world_x = high_x + (low_x - high_x) * position[1]
    world_y = high_y + (low_y - high_y) * position[0]
    return int(32 - world_y / TILE_YARDS), int(32 - world_x / TILE_YARDS)


def tile_areas(source, wdt, tile):
    column, row = tile
    files = dict(chunks(source.file(wdt)))[b"MAID"]
    terrain = struct.unpack_from("<I", files, (row * 64 + column) * 32)[0]
    pieces = [data for name, data in chunks(source.file(terrain)) if name == b"MCNK"]
    if len(pieces) != PIECES * PIECES:
        raise ValueError(f"terrain file {terrain} has {len(pieces)} pieces")
    return [struct.unpack_from("<I", piece, 0x34)[0] for piece in pieces]


def start_rows(source, start):
    with open(DB2 / start.maps / "UiMapAssignment.csv") as file:
        rows = csv.DictReader(file)
        assignment = next(row for row in rows if int(row["UiMapID"]) == start.ui_map)
    tile = terrain_tile(assignment, start.position)
    return [(assignment["MapID"], *tile), *runs(tile_areas(source, start.wdt, tile))]


def area_row(row, with_name):
    is_sub_zone = int(bool(int(row["Flags_0"]) & SUB_ZONE))
    name = [row["AreaName_lang"]] if with_name else []
    return (row["ID"], row["ParentAreaID"], is_sub_zone, *name)


def write_rows(name, rows):
    lines = ["\t".join(map(str, row)) for row in rows]
    (OUTPUT / name).write_text("\n".join(lines) + "\n")


def generate(client, build, start):
    source = Source(build)
    areas = sorted(source.table("AreaTable"), key=lambda row: int(row["ID"]))
    write_rows(f"{client}.tsv", [area_row(row, client != "retail") for row in areas])
    if start:
        write_rows(f"{client}-start.tsv", start_rows(source, start))
    return {"build": build, "sources": source.receipts}


def main():
    argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    ).parse_args()
    OUTPUT.mkdir(exist_ok=True)
    receipts = {client: generate(client, *row) for client, row in CLIENTS.items()}
    provenance = {"generator": "tools/gen_areas.py", "clients": receipts}
    (OUTPUT / "provenance.json").write_text(json.dumps(provenance, indent=2) + "\n")


if __name__ == "__main__":
    main()
