#!/usr/bin/env python3
"""Generate the zone position tables of the clients that read their own map exports.

`Map.ZmpFileDataID` names a grid of 128 x 128 AreaTable IDs for a world map
(clean-room answer 138). The output has the runs of equal cells of each world map
that a `UiMapAssignment` row uses, and the AreaTable columns of the areas in them.
A client without a `UiMap` export here also gets the maps with a system other than 0.

Usage: python3 tools/gen_zone_position_grid.py
"""

import csv
import hashlib
import io
import json
import struct
import urllib.request
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1] / "data/blizzard/db2"
CLIENTS = {
    "era-1.15.9.70003": "1.15.9.70003",
    "wowforever-1.60.1.70707": "1.60.1.70707",
    "mists-5.5.4.70268": "5.5.4.70268",
    "retail-12.1.5.70783": "12.1.5.70783",
}
CELLS = 128 * 128


class Source:
    """Downloads of one build, with the receipt of each."""

    def __init__(self, build):
        self.build = build
        self.receipts = {}

    def fetch(self, name, url):
        request = urllib.request.Request(url, headers={"User-Agent": "wow-ui-sim"})
        data = urllib.request.urlopen(request, timeout=600).read()
        self.receipts[name] = {"url": url, "sha256": hashlib.sha256(data).hexdigest()}
        return data

    def table(self, name):
        data = self.fetch(name, f"https://wago.tools/db2/{name}/csv?build={self.build}")
        return list(csv.DictReader(io.StringIO(data.decode("utf-8"))))

    def file(self, file_id):
        url = f"https://wago.tools/api/casc/{file_id}?version={self.build}"
        return self.fetch(f"file {file_id}", url)

    def grid(self, file_id):
        return parse_grid(self.file(file_id))


def parse_grid(data):
    if len(data) != CELLS * 4:
        raise ValueError(f"a zone position grid has {CELLS * 4} bytes, not {len(data)}")
    return struct.unpack(f"<{CELLS}I", data)


def runs(cells):
    """The first cell of each run of equal area IDs, in row-major order."""
    return [(i, area) for i, area in enumerate(cells) if i == 0 or cells[i - 1] != area]


def with_ancestors(area_ids, areas):
    """The known areas and all their parents. The grids also name deleted areas."""
    found = set()
    for area in area_ids:
        while area in areas and area not in found:
            found.add(area)
            area = int(areas[area]["ParentAreaID"])
    return sorted(found)


def write_csv(path, header, rows):
    lines = [header, *(",".join(map(str, row)) for row in rows)]
    path.write_text("\n".join(lines) + "\n")


def write_systems(directory, source):
    systems = [(int(row["ID"]), int(row["System"])) for row in source.table("UiMap")]
    write_csv(directory / "UiMapSystem.csv", "ID,System", sorted(row for row in systems if row[1]))


def generate(directory, build):
    source = Source(build)
    with open(directory / "UiMapAssignment.csv") as file:
        used_maps = {int(row["MapID"]) for row in csv.DictReader(file)}
    grids = {
        int(row["ID"]): source.grid(int(row["ZmpFileDataID"]))
        for row in source.table("Map")
        if int(row["ID"]) in used_maps and int(row["ZmpFileDataID"])
    }
    areas = {int(row["ID"]): row for row in source.table("AreaTable")}
    known = with_ancestors({area for grid in grids.values() for area in grid}, areas)
    write_csv(
        directory / "ZonePositionRuns.csv",
        "MapID,FirstCell,AreaID",
        [(world, *run) for world in sorted(grids) for run in runs(grids[world])],
    )
    write_csv(
        directory / "ZonePositionAreas.csv",
        "ID,ContinentID,ParentAreaID",
        [(id, areas[id]["ContinentID"], areas[id]["ParentAreaID"]) for id in known],
    )
    if not (directory / "UiMap.csv").exists():
        write_systems(directory, source)
    receipt = {
        "build": build,
        "generator": "tools/gen_zone_position_grid.py",
        "sources": source.receipts,
    }
    path = directory / "zone-position-provenance.json"
    path.write_text(json.dumps(receipt, indent=2) + "\n")


if __name__ == "__main__":
    for client, build in CLIENTS.items():
        generate(ROOT / client, build)
