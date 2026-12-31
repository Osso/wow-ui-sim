#!/usr/bin/env python3
"""Write the group-finder catalogs of the classic clients.

Reads the GroupFinder*.csv, LFGDungeons.csv and LFGDungeonGroup.csv exports in data/db2/<export> and writes
src/lua_api/state/defaults/lfg/<module>.rs.
"""

import argparse
import csv
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CATALOGS = {
    "forever": "wowforever-1.60.1.70707",
    "era": "era-1.15.9.70003",
    "mists": "mists-5.5.4.70268",
}
ACTIVITY_FIELDS = [
    ("id", "ID"),
    ("category", "GroupFinderCategoryID"),
    ("group", "GroupFinderActivityGrpID"),
    ("name", "FullName_lang"),
    ("short_name", "ShortName_lang"),
    # INFERRED: Mists keeps its minimum in the unnamed column.
    ("min_level", "MinLevel", "Field_11_0_7_57361_013"),
    ("max_level", "MaxLevelSuggestion"),
    ("max_players", "MaxPlayers"),
    ("item_level", "MinGearLevelSuggestion"),
    ("order", "OrderIndex"),
    ("display_type", "DisplayType"),
    ("difficulty", "DifficultyID"),
]
TEXT_FIELDS = {"name", "short_name"}
# Subtype, difficulty and level values of LFGDungeons.
DUNGEON = 1
NORMAL_DIFFICULTY = 1
CLOSED_LEVEL = 99
EMPTY_VALUES = (0, "0", '""')


def read(export, table):
    with open(ROOT / "data/db2" / export / f"{table}.csv", encoding="utf-8-sig", newline="") as file:
        return list(csv.DictReader(file))


def text(value):
    return json.dumps(value, ensure_ascii=False)


def activity_line(row):
    values = (
        f"{field}: {text(row[columns[0]]) if field in TEXT_FIELDS else max(int(row[column]) for column in columns)}"
        for field, *columns in ACTIVITY_FIELDS
    )
    return f"    ActivityRow {{ {', '.join(values)} }},"


def category_lines(rows):
    ordered = sorted(rows, key=lambda row: int(row["OrderIndex"]))
    return [f"    ({row['ID']}, {text(row['Name_lang'])}, {row['OrderIndex']})," for row in ordered]


def group_lines(rows, activities):
    """A group takes its category from its activities; other groups are unused."""
    category = {row["GroupFinderActivityGrpID"]: row["GroupFinderCategoryID"] for row in activities}
    return [
        f"    ({row['ID']}, {category[row['ID']]}, {text(row['Name_lang'])}, {row['OrderIndex']}),"
        for row in rows
        if row["ID"] in category
    ]


def vanilla_dungeon(row, era_rows):
    """The Forever table has no levels; the Era row with the same ID gives them."""
    levels = era_rows.get(row["ID"], {"MinLevel": 0, "MaxLevel": 0})
    return {
        "id": row["ID"],
        "name": text(row["Name_lang"]),
        "type_id": row["TypeID"],
        "min_level": levels["MinLevel"],
        "max_level": levels["MaxLevel"],
    }


def finder_dungeon(row):
    """A row with the fields of the queues. A row of the dungeon list names its header, -Group_ID."""
    subtype = int(row["Subtype"])
    heroic = subtype == DUNGEON and int(row["DifficultyID"]) != NORMAL_DIFFICULTY
    recommended = [int(row[f"Field_1_15_8_63829_{number}"]) for number in ("017", "018", "019")]
    listed = row["TypeID"] == "1" and subtype == DUNGEON
    return {
        "id": row["ID"],
        "name": text(row["Name_lang"]),
        "type_id": row["TypeID"],
        "min_level": row["MinLevel"],
        "max_level": row["MaxLevel"],
        # Constants.lua counts the heroic dungeons as a subtype of their own.
        "subtype": subtype + 1 if subtype > DUNGEON or heroic else subtype,
        "recommended": [value or int(row["MaxLevel"]) for value in recommended],
        "max_players": sum(int(row[f"Count_{role}"]) for role in ("tank", "healer", "damage")),
        "min_gear": row["MinGear"],
        "expansion": row["ExpansionLevel"],
        "difficulty": row["DifficultyID"],
        "header": -int(row["Group_ID"]) if listed else 0,
        "description": text(row["Description_lang"]),
    }


def header_row(group):
    return {"id": -int(group["ID"]), "name": text(group["Name_lang"]), "type_id": 1, "header": -int(group["ID"])}


def finder_dungeons(export, rows):
    """The headers with their dungeons in list order, then the other rows. Level 99 closes a row (INFERRED)."""
    rows = [row for row in rows if int(row["MinLevel"]) < CLOSED_LEVEL]
    dungeons = [finder_dungeon(row) for row in rows]
    result = []
    for group in sorted(read(export, "LFGDungeonGroup"), key=lambda group: int(group["Order_index"])):
        members = [row for row in dungeons if row["header"] == -int(group["ID"])]
        if members:
            result += [header_row(group), *sorted(members, key=lambda row: (int(row["min_level"]), row["name"]))]
    return result + [row for row in dungeons if row["header"] == 0]


def dungeon_line(row):
    values = ", ".join(f"{field}: {value}" for field, value in row.items() if value not in EMPTY_VALUES)
    return f"    DungeonRow {{ {values}, ..DungeonRow::EMPTY }},"


def dungeon_lines(export):
    rows = read(export, "LFGDungeons")
    if (ROOT / "data/db2" / export / "LFGDungeonGroup.csv").exists():
        return map(dungeon_line, finder_dungeons(export, rows))
    era_rows = {row["ID"]: row for row in read(CATALOGS["era"], "LFGDungeons")}
    return [dungeon_line(vanilla_dungeon(row, era_rows)) for row in rows]


def catalog_source(export):
    activities = read(export, "GroupFinderActivity")
    return "\n".join([
        f"//! Generated by tools/gen_lfg_catalog.py from data/db2/{export}.",
        "",
        "use super::catalog::{ActivityRow, Catalog, DungeonRow};",
        "",
        "pub(super) static CATALOG: Catalog = Catalog {",
        "    activities: ACTIVITIES,",
        "    categories: CATEGORIES,",
        "    groups: GROUPS,",
        "    dungeons: DUNGEONS,",
        "};",
        "",
        "#[rustfmt::skip]",
        "static ACTIVITIES: &[ActivityRow] = &[",
        *map(activity_line, activities),
        "];",
        "",
        "static CATEGORIES: &[(i32, &str, i32)] = &[",
        *category_lines(read(export, "GroupFinderCategory")),
        "];",
        "",
        "static GROUPS: &[(u32, i32, &str, i32)] = &[",
        *group_lines(read(export, "GroupFinderActivityGrp"), activities),
        "];",
        "",
        "#[rustfmt::skip]",
        "static DUNGEONS: &[DungeonRow] = &[",
        *dungeon_lines(export),
        "];",
        "",
    ])


def main():
    argparse.ArgumentParser(description=__doc__).parse_args()
    for module, export in CATALOGS.items():
        path = ROOT / "src/lua_api/state/defaults/lfg" / f"{module}.rs"
        path.write_text(catalog_source(export), encoding="utf-8")


if __name__ == "__main__":
    main()
