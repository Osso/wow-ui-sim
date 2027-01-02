#!/usr/bin/env python3
"""Generate the flight master networks of Era (also read by Anniversary) and Mists, and the
taxi map textures of all clients.

Usage: tools/gen_taxi_network.py [--cache DIR]
Writes data/blizzard/taxi_network/<client>.tsv. Rows:
  N  node ID, continent, world x, world y, flags, AreaTable ID, name
  P  from node, to node, cost in copper, length of the flight in yards
Nodes without a faction flag (transports, quests, tests) and their paths are left out.
Writes data/blizzard/taxi_map_art.tsv. Rows: client, UiMap ID, texture file ID.
"""

import argparse
import math
import random
import time
import urllib.error
from collections import defaultdict
from itertools import pairwise
from pathlib import Path

from classic_db2 import Tables
from gen_areas import PIECES, SUB_ZONE, TILE_YARDS, tile_areas
from gen_zone_position_grid import Source

DATA = Path(__file__).resolve().parent.parent / "data/blizzard"
OUTPUT = DATA / "taxi_network"
CLIENTS = ("era", "mists")
ART_CLIENTS = ("retail", "ptr", "wowforever", "mists", "wrath", "era")
FACTIONS = 1 | 2
TAXI_SYSTEM = "1"
ATTEMPTS = 7
RETRY_CODES = (429, 502, 503, 504)
NODE_COLUMNS = ("ContinentID", "Pos_0", "Pos_1")


def faction_flags(row):
    return int(row["Flags"]) & FACTIONS


def path_lengths(tables):
    """The integer sum of the distances between the points of each path."""
    points = defaultdict(list)
    for row in sorted(tables.rows("TaxiPathNode"), key=lambda row: int(row["NodeIndex"])):
        points[int(row["PathID"])].append([float(row[f"Loc_{axis}"]) for axis in range(3)])
    return {path: int(sum(math.dist(*leg) for leg in pairwise(row))) for path, row in points.items()}


def taxi_map_textures(tables):
    """The last tile of the art of each taxi map, in phase 0."""
    tiles = {row["UiMapArtID"]: row["FileDataID"] for row in tables.rows("UiMapArtTile")
             if row["FileDataID"] != "0"}
    arts = {row["UiMapID"]: row["UiMapArtID"] for row in tables.rows("UiMapXMapArt")
            if row["PhaseID"] == "0"}
    for ui_map, row in sorted(tables.by_id("UiMap").items()):
        if row["System"] == TAXI_SYSTEM:
            yield "\t".join([tables.client, str(ui_map), tiles[arts[str(ui_map)]]])


class GameFiles(Source):
    """The files of one build, kept in the cache; the server limits the rate of the requests."""

    def __init__(self, tables):
        super().__init__(tables.build)
        self.cache = tables.cache

    def file(self, file_id):
        path = self.cache / f"file-{self.build}-{file_id}"
        if not path.exists():
            path.write_bytes(self.download(file_id))
        return path.read_bytes()

    def download(self, file_id):
        for attempt in range(ATTEMPTS):
            try:
                return super().file(file_id)
            except urllib.error.HTTPError as error:
                if error.code not in RETRY_CODES or attempt == ATTEMPTS - 1:
                    raise
                wait = float(error.headers.get("Retry-After") or 2**attempt)
                time.sleep(wait + random.random())


def terrain_place(node):
    """The world map, the terrain file (column, row) and the index of the piece in it."""
    column, row = (int((32 - float(node[axis]) / TILE_YARDS) * PIECES) for axis in ("Pos_1", "Pos_0"))
    tile = (column // PIECES, row // PIECES)
    return node["ContinentID"], tile, row % PIECES * PIECES + column % PIECES


def ground_areas(tables, nodes):
    """The area of the terrain below each node."""
    source = GameFiles(tables)
    # The older clients do not export this column.
    maps = {row["ID"]: int(row["WdtFileDataID"]) for row in Tables("retail", tables.cache).rows("Map")}
    places = {key: terrain_place(node) for key, node in nodes.items()}
    tiles = sorted({(world, tile) for world, tile, _ in places.values()})
    areas = {(world, tile): tile_areas(source, maps[world], tile) for world, tile in tiles}
    return {key: areas[world, tile][piece] for key, (world, tile, piece) in places.items()}


def zone_of(areas, area):
    while int(areas[area]["Flags_0"]) & SUB_ZONE and int(areas[area]["ParentAreaID"]) in areas:
        area = int(areas[area]["ParentAreaID"])
    return area


def node_areas(tables, nodes):
    """The area of the terrain. INFERRED: a zone of the same world with the name of the node
    replaces it, for the terrain does not name a city that is a building, such as Ironforge."""
    areas = tables.by_id("AreaTable")
    zones = {(row["ContinentID"], row["AreaName_lang"]): key for key, row in sorted(areas.items())
             if zone_of(areas, key) == key}
    result = ground_areas(tables, nodes)
    for key, node in nodes.items():
        named = zones.get((node["ContinentID"], node["Name_lang"].split(",")[0]))
        if named and zone_of(areas, result[key]) != named:
            print(f"{tables.client}: {node['Name_lang']}: {result[key]} -> {named}")
            result[key] = named
    return result


def network_lines(tables):
    nodes = {key: row for key, row in tables.by_id("TaxiNodes").items() if faction_flags(row)}
    areas = node_areas(tables, nodes)
    for key, row in sorted(nodes.items()):
        columns = [row[column] for column in NODE_COLUMNS]
        numbers = [str(faction_flags(row)), str(areas[key])]
        yield "\t".join(["N", str(key), *columns, *numbers, row["Name_lang"]])
    lengths = path_lengths(tables)
    for path, row in sorted(tables.by_id("TaxiPath").items()):
        ends = [int(row["FromTaxiNode"]), int(row["ToTaxiNode"])]
        if all(end in nodes for end in ends):
            yield "\t".join(["P", *map(str, ends), row["Cost"], str(lengths[path])])


def write_client(tables):
    lines = list(network_lines(tables))
    header = tables.header("Flight masters. Generated by tools/gen_taxi_network.py.")
    OUTPUT.mkdir(exist_ok=True)
    path = OUTPUT / f"{tables.client}.tsv"
    path.write_text("\n".join([*header, *lines, ""]))
    print(f"{path.name}: {len(lines)} rows")


def main():
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--cache", default="/tmp/taxi-network-db2")
    cache = parser.parse_args().cache
    for client in CLIENTS:
        write_client(Tables(client, cache))
    clients = [Tables(client, cache) for client in ART_CLIENTS]
    lines = [line for tables in clients for line in taxi_map_textures(tables)]
    builds = ", ".join(f"{tables.client} {tables.build}" for tables in clients)
    header = ["# Taxi map textures. Generated by tools/gen_taxi_network.py.", f"# {builds}"]
    (DATA / "taxi_map_art.tsv").write_text("\n".join([*header, *lines, ""]))


if __name__ == "__main__":
    main()
