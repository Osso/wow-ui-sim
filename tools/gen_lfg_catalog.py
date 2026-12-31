#!/usr/bin/env python3
"""Write the group-finder catalog of each client.

Reads the GroupFinder*.csv, MapChallengeMode.csv, LFGDungeons.csv and LFGDungeonGroup.csv exports in
data/db2/<export> and writes src/lua_api/state/defaults/lfg/<module>.rs.

--conditions DIR first writes GroupFinderCondition.csv of the Retail export: the parts of PlayerCondition.csv
and ContentTuning.csv in DIR that the activities use.
"""

import argparse
import csv
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RETAIL = "retail-12.1.5.70783"
CATALOGS = {
    # The rows of PTR 12.1.7.70493 are the same.
    "retail": RETAIL,
    "wrath": "wrath-3.4.3.54261",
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
    ("map", "MapID"),
    ("expansion", "ExpansionID"),
    ("flags", "Flags"),
]
TEXT_FIELDS = {"name", "short_name"}
CONDITION_FIELDS = ["ID", "MinLevel", "WorldStateExpressionID", "AuraSpellID"]
# WorldStateExpression of the content that is removed from the game, such as Torghast, and the
# PlayerCondition rows with it. INFERRED: the classic clients have the same two rows.
REMOVED_STATE = "3785"
REMOVED_CONDITIONS = {"5703", "21439"}
# Aura of a Legion Remix character. The Remix activities need it.
REMIX_AURA = "1213439"
KEYSTONE_DIFFICULTY = "8"
# Subtype, difficulty and level values of LFGDungeons.
DUNGEON = 1
NORMAL_DIFFICULTY = 1
CLOSED_LEVEL = 99
EMPTY_VALUES = (0, "0", '""')
SHOWN_FIELDS = [
    "category", "group", "name", "short_name", "min_level", "max_level", "max_players", "difficulty", "remix",
]


def read(export, table):
    with open(ROOT / "data/db2" / export / f"{table}.csv", encoding="utf-8-sig", newline="") as file:
        return list(csv.DictReader(file))


def text(value):
    return json.dumps(value, ensure_ascii=False)


def optional(export, table):
    return read(export, table) if (ROOT / "data/db2" / export / f"{table}.csv").exists() else []


def write_conditions(source):
    """Keep the condition values that the finder uses."""
    def load(table):
        with open(source / f"{table}.csv", encoding="utf-8-sig", newline="") as file:
            return {row["ID"]: row for row in csv.DictReader(file)}

    conditions, tunings = load("PlayerCondition"), load("ContentTuning")
    used = {row["PlayerConditionID"] for row in read(RETAIL, "GroupFinderActivity")}
    path = ROOT / "data/db2" / RETAIL / "GroupFinderCondition.csv"
    with open(path, "w", encoding="utf-8", newline="") as file:
        writer = csv.DictWriter(file, CONDITION_FIELDS, lineterminator="\n")
        writer.writeheader()
        for row in (conditions[key] for key in sorted(used & conditions.keys(), key=int)):
            # INFERRED: AuraSpellLogic other than 0 asks for the absence of the aura.
            aura = row["AuraSpellID_0"] if row["AuraSpellLogic"] == "0" else "0"
            level = tunings.get(row["ContentTuningID"], {}).get("MinLevelSquish", "0")
            values = [row["ID"], level, row["WorldStateExpressionID"], aura]
            writer.writerow(dict(zip(CONDITION_FIELDS, values)))


def words(name):
    return set(re.findall(r"\w+", name.lower()))


def challenge_map(row, challenges):
    """The keystone dungeon of a row. A map with two of them has them told apart by name, then by age."""
    if row["DifficultyID"] != KEYSTONE_DIFFICULTY:
        return 0
    if row["MapChallengeModeID"] != "0":
        return int(row["MapChallengeModeID"])
    name = words(row["FullName_lang"])
    candidates = [mode for mode in challenges if mode["MapID"] == row["MapID"]]
    ranked = sorted(candidates, key=lambda mode: (-len(name & words(mode["Name_lang"])), int(mode["ID"])))
    return int(ranked[0]["ID"]) if ranked else 0


def activity(row, conditions, challenges):
    values = {
        field: text(row[columns[0]]) if field in TEXT_FIELDS else max(int(row.get(column, 0)) for column in columns)
        for field, *columns in ACTIVITY_FIELDS
    }
    condition = conditions.get(row["PlayerConditionID"], {})
    values["challenge_map"] = challenge_map(row, challenges) if challenges else 0
    values["required_level"] = int(condition.get("MinLevel", 0))
    values["remix"] = "true" if condition.get("AuraSpellID") == REMIX_AURA else 0
    return values


def activities(export):
    """The rows without the removed ones. INFERRED: rows that show the same are alternatives of one activity."""
    conditions = {row["ID"]: row for row in optional(export, "GroupFinderCondition")}
    challenges = optional(export, "MapChallengeMode")
    removed = REMOVED_CONDITIONS | {
        key for key, row in conditions.items() if row["WorldStateExpressionID"] == REMOVED_STATE
    }
    categories = {
        row["ID"] for row in read(export, "GroupFinderCategory") if row.get("Field_12_0_5_66330_004") not in removed
    }
    shown = {}
    for row in sorted(read(export, "GroupFinderActivity"), key=lambda row: int(row["ID"])):
        if row["PlayerConditionID"] in removed or row["GroupFinderCategoryID"] not in categories:
            continue
        values = activity(row, conditions, challenges)
        shown.setdefault(tuple(values.get(field, 0) for field in SHOWN_FIELDS), values)
    return list(shown.values())


def row_line(kind, row):
    values = ", ".join(f"{field}: {value}" for field, value in row.items() if value not in EMPTY_VALUES)
    return f"    {kind} {{ {values}, ..{kind}::EMPTY }},"


def category_lines(rows, shown):
    used = {str(row["category"]) for row in shown}
    ordered = sorted((row for row in rows if row["ID"] in used), key=lambda row: int(row["OrderIndex"]))
    return [
        f"    ({row['ID']}, {text(row['Name_lang'])}, {text(row['Description_lang'])}, "
        f"{row['OrderIndex']}, {row['Flags']}),"
        for row in ordered
    ]


def group_lines(rows, shown):
    used = {str(row["group"]) for row in shown}
    return [f"    ({row['ID']}, {text(row['Name_lang'])}, {row['OrderIndex']})," for row in rows if row["ID"] in used]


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


def dungeon_lines(export):
    """Empty without an export: the simulator has authored rows for that client."""
    rows = optional(export, "LFGDungeons")
    if (ROOT / "data/db2" / export / "LFGDungeonGroup.csv").exists():
        return [row_line("DungeonRow", row) for row in finder_dungeons(export, rows)]
    era_rows = {row["ID"]: row for row in read(CATALOGS["era"], "LFGDungeons")}
    return [row_line("DungeonRow", vanilla_dungeon(row, era_rows)) for row in rows]


def catalog_source(export):
    shown = activities(export)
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
        *(row_line("ActivityRow", row) for row in shown),
        "];",
        "",
        "#[rustfmt::skip]",
        "static CATEGORIES: &[(i32, &str, &str, i32, u32)] = &[",
        *category_lines(read(export, "GroupFinderCategory"), shown),
        "];",
        "",
        "#[rustfmt::skip]",
        "static GROUPS: &[(u32, &str, i32)] = &[",
        *group_lines(read(export, "GroupFinderActivityGrp"), shown),
        "];",
        "",
        "#[rustfmt::skip]",
        "static DUNGEONS: &[DungeonRow] = &[",
        *dungeon_lines(export),
        "];",
        "",
    ])


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--conditions", type=Path, metavar="DIR")
    source = parser.parse_args().conditions
    if source:
        write_conditions(source)
    for module, export in CATALOGS.items():
        path = ROOT / "src/lua_api/state/defaults/lfg" / f"{module}.rs"
        path.write_text(catalog_source(export), encoding="utf-8")


if __name__ == "__main__":
    main()
