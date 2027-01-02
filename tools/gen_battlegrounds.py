#!/usr/bin/env python3
"""Generate the battleground list of each client from its own tables.

Usage: tools/gen_battlegrounds.py [--cache DIR]
Writes crates/sim-data-profile/data/blizzard/battlegrounds_<client>.rs and, without Wrath, war_games_<client>.rs. The rules
are in docs/specs/battleground-list.md and docs/specs/war-games.md.
"""

import argparse
import json
from pathlib import Path

from classic_db2 import BUILDS, Tables

CLIENT_BUILDS = {
    **BUILDS,
    "retail": "12.1.5.70783",
    "ptr": "12.1.7.70493",
    "wowforever": "1.60.1.71619",
}
LISTED = 0x10
WAR_GAME = 0x08
ALL_ARENAS = 6
RANDOM_BATTLEGROUND = 32
# Mists, Era and Wrath number the kinds 0 and 1; the 12.x tables use the instance types 3 and 4.
BATTLEGROUND_KINDS = (0, 3)
ARENA_KINDS = (1, 4)
MISTS_FIRST = (32, 1082, 1083, 1084)
OUTPUT = Path(__file__).resolve().parent.parent / "crates/sim-data-profile/data/blizzard"


def first_maps(tables):
    """Battleground ID to its first map. Wrath has the maps in the row itself."""
    battlegrounds = tables.rows("BattlemasterList")
    if "MapID_0" in battlegrounds[0]:
        return {int(row["ID"]): int(row["MapID_0"]) for row in battlegrounds}
    links = sorted(tables.rows("BattlemasterListXMap"), key=lambda row: int(row["ID"]), reverse=True)
    return {int(row["BattlemasterListID"]): int(row["MapID"]) for row in links}


def linked_maps(tables, battleground):
    return {int(row["MapID"]) for row in tables.rows("BattlemasterListXMap") if int(row["BattlemasterListID"]) == battleground}


def level_range(row):
    return int(row["MinLevel"]), int(row["MaxLevel"])


def within_row_bounds(brackets, bounds):
    """Mists tests the bounds of the row that are not zero before the brackets."""
    low, high = bounds
    cut = [(max(first, low), min(last, high or last)) for first, last in brackets]
    return [(first, last) for first, last in cut if first <= last]


def entry_levels(client, row, map_id, difficulties):
    brackets = sorted(level_range(entry) for entry in difficulties if int(entry["MapID"]) == map_id)
    if not brackets:
        return [level_range(row)]
    if client == "mists":
        return within_row_bounds(brackets, level_range(row))
    return brackets


def is_listed(client, tables):
    """Vanilla: no row has the flag, but its battlemaster window reads the rows, so the
    rows with a known map are listed (INFERRED)."""
    if client != "era":
        return lambda row: int(row["Flags"]) & LISTED
    maps, known = first_maps(tables), tables.by_id("Map")
    return lambda row: maps.get(int(row["ID"])) in known


def listed_rows(client, tables):
    def order(row):
        battleground = int(row["ID"])
        special = client == "mists" and battleground in MISTS_FIRST
        return not special, int(row["MinLevel"]), battleground

    return sorted(filter(is_listed(client, tables), tables.rows("BattlemasterList")), key=order)


def rust_row(client, row, map_id, difficulties):
    levels = ", ".join(map(str, entry_levels(client, row, map_id, difficulties)))
    fields = {
        "id": row["ID"],
        "map_id": map_id,
        "name": json.dumps(row["Name_lang"], ensure_ascii=False),
        "game_type": json.dumps(row["GameType_lang"], ensure_ascii=False),
        "short_description": json.dumps(row["ShortDescription_lang"], ensure_ascii=False),
        "long_description": json.dumps(row["LongDescription_lang"], ensure_ascii=False),
        "max_players": row["MaxPlayers"],
        "icon": row["IconFileDataID"],
        "player_condition": row["Required_Player_Condition_ID"],
        "entry_levels": f"&[{levels}]",
    }
    body = ", ".join(f"{name}: {value}" for name, value in fields.items())
    return f"    BattlegroundRow {{ {body} }},"


def war_game_row(row, map_id, difficulties):
    brackets = sorted(level_range(entry) for entry in difficulties if int(entry["MapID"]) == map_id)
    levels = ", ".join(map(str, brackets or [level_range(row)]))
    fields = {
        "id": row["ID"],
        "is_arena": str(int(row["InstanceType"]) in ARENA_KINDS).lower(),
        "name": json.dumps(row["Name_lang"], ensure_ascii=False),
        "short_description": json.dumps(row["ShortDescription_lang"], ensure_ascii=False),
        "long_description": json.dumps(row["LongDescription_lang"], ensure_ascii=False),
        "min_players": row["MinPlayers"],
        "max_players": row["MaxPlayers"],
        "icon": row["IconFileDataID"],
        "levels": f"&[{levels}]",
    }
    body = ", ".join(f"{name}: {value}" for name, value in fields.items())
    return f"    WarGameRow {{ {body} }},"


def war_games(tables):
    """Battlegrounds, then arenas; in each group by the fewest players and the ID, with the
    rows for all arenas and the random battleground last."""
    maps, arena_maps = first_maps(tables), linked_maps(tables, ALL_ARENAS)

    def is_war_game(row):
        kind = int(row["InstanceType"])
        return int(row["Flags"]) & WAR_GAME and (kind in BATTLEGROUND_KINDS or kind in ARENA_KINDS and maps.get(int(row["ID"])) in arena_maps)

    def order(row):
        battleground = int(row["ID"])
        return int(row["InstanceType"]), battleground in (ALL_ARENAS, RANDOM_BATTLEGROUND), int(row["MinPlayers"]), battleground

    difficulties = tables.rows("PVPDifficulty")
    rows = sorted(filter(is_war_game, tables.rows("BattlemasterList")), key=order)
    return [war_game_row(row, maps.get(int(row["ID"]), 0), difficulties) for row in rows]


def write_war_games(client, build, cache):
    tables = Tables(client, cache, build)
    rows = war_games(tables)
    lines = [line.replace("# ", "//! ", 1) for line in tables.header(
        "War games in native order. Generated by tools/gen_battlegrounds.py."
    )]
    lines += ["", "use crate::battleground_row::WarGameRow;", ""]
    lines += ["#[rustfmt::skip]", "pub static WAR_GAMES: &[WarGameRow] = &["]
    path = OUTPUT / f"war_games_{client}.rs"
    path.write_text("\n".join([*lines, *rows, "];", ""]))
    print(f"{path.name}: {len(rows)} war games")


def write_client(client, build, cache):
    tables = Tables(client, cache, build)
    maps = first_maps(tables)
    difficulties = tables.rows("PVPDifficulty")
    rows = [
        rust_row(client, row, maps.get(int(row["ID"]), 0), difficulties)
        for row in listed_rows(client, tables)
    ]
    lines = [line.replace("# ", "//! ", 1) for line in tables.header(
        "Listed battlegrounds in native order. Generated by tools/gen_battlegrounds.py."
    )]
    lines += ["", "use crate::battleground_row::BattlegroundRow;", ""]
    lines += ["#[rustfmt::skip]", "pub static BATTLEGROUNDS: &[BattlegroundRow] = &["]
    path = OUTPUT / f"battlegrounds_{client}.rs"
    path.write_text("\n".join([*lines, *rows, "];", ""]))
    print(f"{path.name}: {len(rows)} battlegrounds")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cache", default="/tmp/battlegrounds-db2")
    cache = parser.parse_args().cache
    for client, build in CLIENT_BUILDS.items():
        write_client(client, build, cache)
        if client != "wrath":
            write_war_games(client, build, cache)


if __name__ == "__main__":
    main()
