#!/usr/bin/env python3
"""Write the group-finder catalog of each client.

Reads the GroupFinder*.csv, MapChallengeMode.csv, LFGDungeons.csv and LFGDungeonGroup.csv exports in
data/blizzard/db2/<export> and writes src/lua_api/state/defaults/lfg/<module>.rs.

--sources DIR first writes the parts of large tables that the finder uses. DIR/retail has PlayerCondition.csv,
ContentTuning.csv and Map.csv of Retail, DIR/ptr has LFGDungeons.csv, ContentTuning.csv and Map.csv of PTR:
- GroupFinderCondition.csv of Retail: the conditions of the activities;
- LFGDungeonDetail.csv of Retail and PTR: the levels and the map name of each dungeon row;
- LFGDungeons.csv of PTR: only the rows that differ from Retail.
"""

import argparse
import csv
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
RETAIL = "retail-12.1.5.70783"
PTR = "ptr-12.1.7.70493"
# Its MythicPlusSeasonTrackedMap has the display seasons.
SEASONS = "retail-12.1.5.70391"
CATALOGS = {
    # The activities of PTR are the same.
    "retail": RETAIL,
    "wrath": "wrath-3.4.3.54261",
    "forever": "wowforever-1.60.1.71619",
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
# Type, subtype, difficulty and level values of LFGDungeons.
INSTANCE_TYPE, RAID_TYPE, HEROIC_GROUP_TYPE, RANDOM_TYPE = 1, 2, 5, 6
DUNGEON, RAID, SCENARIO = 1, 2, 3
NORMAL_DIFFICULTY, HEROIC_DIFFICULTY, FOLLOWER_DIFFICULTY = 1, 2, 205
RAID_FINDER_DIFFICULTIES = {7, 17}
CLOSED_LEVEL = 99
# Character level cap of Retail, and the value of a row without a maximum.
MAX_LEVEL, NO_MAX_LEVEL = 90, 255
WORLD_EVENTS_GROUP, TIMEWALKING_GROUP = "11", "44"
# Bit of LFGDungeons.Flags_0. INFERRED: Retail lists only the dungeons that have it.
LISTED_FLAG = 0x40
DETAIL_FIELDS = ["ID", "MinLevel", "MaxLevel", "MapName"]
EMPTY_VALUES = (0, "0", '""')
SHOWN_FIELDS = [
    "category", "group", "name", "short_name", "min_level", "max_level", "max_players", "difficulty", "remix",
]


def read(export, table):
    with open(ROOT / "data/blizzard/db2" / export / f"{table}.csv", encoding="utf-8-sig", newline="") as file:
        return list(csv.DictReader(file))


def text(value):
    return json.dumps(value, ensure_ascii=False)


def optional(export, table):
    return read(export, table) if (ROOT / "data/blizzard/db2" / export / f"{table}.csv").exists() else []


def load(source, table):
    with open(source / f"{table}.csv", encoding="utf-8-sig", newline="") as file:
        return {row["ID"]: row for row in csv.DictReader(file)}


def write_rows(export, table, fields, rows):
    with open(ROOT / "data/blizzard/db2" / export / f"{table}.csv", "w", encoding="utf-8", newline="") as file:
        writer = csv.DictWriter(file, fields, lineterminator="\n")
        writer.writeheader()
        writer.writerows(rows)


def write_conditions(source):
    """Keep the condition values that the activities use."""
    conditions, tunings = load(source, "PlayerCondition"), load(source, "ContentTuning")
    used = {row["PlayerConditionID"] for row in read(RETAIL, "GroupFinderActivity")}
    rows = []
    for row in (conditions[key] for key in sorted(used & conditions.keys(), key=int)):
        # INFERRED: AuraSpellLogic other than 0 asks for the absence of the aura.
        aura = row["AuraSpellID_0"] if row["AuraSpellLogic"] == "0" else "0"
        level = tunings.get(row["ContentTuningID"], {}).get("MinLevelSquish", "0")
        rows.append(dict(zip(CONDITION_FIELDS, [row["ID"], level, row["WorldStateExpressionID"], aura])))
    write_rows(RETAIL, "GroupFinderCondition", CONDITION_FIELDS, rows)


def write_details(source, export):
    """Keep the levels and the map names of the dungeon rows. INFERRED: the finder levels go before the others."""
    tunings, maps = load(source, "ContentTuning"), load(source, "Map")
    rows = []
    for row in read(export, "LFGDungeons"):
        tuning = tunings[row["ContentTuningID"]]
        levels = [
            tuning[f"Lfg{end}Level"] if tuning[f"Lfg{end}Level"] != "0" else tuning[f"{end}LevelSquish"]
            for end in ("Min", "Max")
        ]
        map_name = maps.get(row["MapID"], {}).get("MapName_lang", "")
        rows.append(dict(zip(DETAIL_FIELDS, [row["ID"], *levels, map_name])))
    write_rows(export, "LFGDungeonDetail", DETAIL_FIELDS, rows)


def write_changed_dungeons(source):
    retail = {row["ID"]: row for row in read(RETAIL, "LFGDungeons")}
    changed = [row for key, row in load(source, "LFGDungeons").items() if row != retail.get(key)]
    write_rows(PTR, "LFGDungeons", list(changed[0]), changed)


def write_sources(source):
    write_conditions(source / "retail")
    write_details(source / "retail", RETAIL)
    write_changed_dungeons(source / "ptr")
    write_details(source / "ptr", PTR)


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
        "icon": row["IconTextureFileID"],
        "map": row["MapID"],
    }


def display_seasons(groups, rows):
    """The display season of each season group: the one with the same maps."""
    maps = {mode["ID"]: mode["MapID"] for mode in read(RETAIL, "MapChallengeMode")}
    seasons = {}
    for row in read(SEASONS, "MythicPlusSeasonTrackedMap"):
        seasons.setdefault(row["DisplaySeasonID"], set()).add(maps.get(row["MapChallengeModeID"]))
    result = {}
    for key, group in groups.items():
        if "Season" in group["Name_lang"]:
            used = {row["MapID"] for row in rows if row["Group_ID"] == key and row["TypeID"] != str(RANDOM_TYPE)}
            result[key] = next(int(season) for season, tracked in seasons.items() if tracked == used)
    return result


class DungeonTable:
    """LFGDungeons of a client with the tables that its rows name."""

    def __init__(self, export, rows):
        self.retail = export == RETAIL
        self.wrath = export == CATALOGS["wrath"]
        self.rows = {row["ID"]: row for row in rows if int(row.get("MinLevel", 0)) < CLOSED_LEVEL}
        self.groups = {row["ID"]: row for row in read(export, "LFGDungeonGroup")}
        self.details = {row["ID"]: row for name in (export, PTR) for row in optional(name, "LFGDungeonDetail")}
        self.seasons = display_seasons(self.groups, rows) if self.retail else {}
        self.remix_conditions = {
            row["Required_player_condition_ID"]
            for row in rows
            if row["TypeID"] == str(RANDOM_TYPE) and self.is_remix_group(row)
        } - REMOVED_CONDITIONS

    def group_value(self, row, field):
        return self.groups.get(row["Group_ID"], {}).get(field, "")

    def is_remix_group(self, row):
        return self.group_value(row, "Name_lang").startswith("Timerunning")

    def is_remix(self, row):
        return self.is_remix_group(row) or row["Required_player_condition_ID"] in self.remix_conditions

    def levels(self, row):
        """Retail has the levels in ContentTuning."""
        source = self.details[row["ID"]] if self.retail else row
        return int(source["MinLevel"]), int(source["MaxLevel"]) or NO_MAX_LEVEL

    def in_heroic_group(self, row):
        heroic_type = self.group_value(row, "TypeID") == str(HEROIC_GROUP_TYPE)
        return heroic_type or "Heroic" in self.group_value(row, "Name_lang")

    def difficulty(self, row):
        """Some random heroic queues have no difficulty of their own."""
        if row["DifficultyID"] == "0" and self.in_heroic_group(row):
            return HEROIC_DIFFICULTY
        return int(row["DifficultyID"])

    def meets_queue(self, row):
        """INFERRED: a dungeon outside the levels of its random queue is an old row."""
        queue = self.rows.get(row["Random_ID"])
        if queue is None:
            return True
        (low, high), (queue_low, queue_high) = self.levels(row), self.levels(queue)
        return low <= queue_high and queue_low <= high

    def is_listed(self, row):
        """Below a header: the dungeons, and the raids for the Raid Browser of Wrath."""
        kind, subtype = int(row["TypeID"]), int(row["Subtype"])
        if self.wrath and kind == RAID_TYPE:
            return True
        if (kind, subtype) != (INSTANCE_TYPE, DUNGEON):
            return False
        shown = {NORMAL_DIFFICULTY, HEROIC_DIFFICULTY, FOLLOWER_DIFFICULTY}
        return not self.retail or (
            int(row["Flags_0"]) & LISTED_FLAG != 0 and self.difficulty(row) in shown and self.meets_queue(row)
        )

    def is_closed(self, row):
        """INFERRED: no event runs, and Retail opens old raids, story raids and scenarios outside the finder."""
        if row["Group_ID"] in (WORLD_EVENTS_GROUP, TIMEWALKING_GROUP):
            return True
        if not self.retail or self.is_remix(row):
            return False
        if row["Subtype"] == str(RAID):
            no_wing = self.difficulty(row) not in RAID_FINDER_DIFFICULTIES
            return no_wing or self.levels(row)[1] > MAX_LEVEL
        return row["Subtype"] == str(SCENARIO)

    def subtype(self, row):
        """Constants.lua counts the heroic dungeons as a subtype of their own."""
        subtype = int(row["Subtype"])
        normal = {0, NORMAL_DIFFICULTY, FOLLOWER_DIFFICULTY}
        heroic = subtype == DUNGEON and self.difficulty(row) not in normal
        return subtype + 1 if subtype > DUNGEON or heroic else subtype

    def recommended(self, row):
        names = ("Target_level", "Target_level_min", "Target_level_max")
        unnamed = [f"Field_1_15_8_63829_{number}" for number in ("017", "018", "019")]
        return [int(row.get(name, row.get(other, 0))) or self.levels(row)[1] for name, other in zip(names, unnamed)]

    def dungeon(self, row):
        """A row with the fields of the queues. A row of the dungeon list names its header, -Group_ID."""
        low, high = self.levels(row)
        # LFDFrame.lua of Wrath reads the heroic difficulty from the type, the others from the subtype.
        heroic = self.wrath and self.in_heroic_group(row) and int(row["TypeID"]) == INSTANCE_TYPE
        return {
            "id": row["ID"],
            "name": text(row["Name_lang"]),
            "type_id": HEROIC_GROUP_TYPE if heroic else row["TypeID"],
            "min_level": low,
            "max_level": high,
            "subtype": self.subtype(row),
            "recommended": self.recommended(row),
            "max_players": sum(int(row[f"Count_{role}"]) for role in ("tank", "healer", "damage")),
            "min_gear": row["MinGear"],
            "expansion": row["ExpansionLevel"],
            "difficulty": self.difficulty(row),
            "header": -int(row["Group_ID"]) if self.is_listed(row) else 0,
            "description": text(row["Description_lang"]),
            "map_name": text(self.details.get(row["ID"], {}).get("MapName", "")),
            "background": row["RewardsBgTextureFileID"],
            "icon": row["IconTextureFileID"],
            # -1 is no map.
            "map": max(int(row["MapID"]), 0),
            "season": self.seasons.get(row["Group_ID"], 0),
            **{field: "true" for field in self.marks(row)},
        }

    def marks(self, row):
        timewalking = row["Group_ID"] == TIMEWALKING_GROUP and row["TypeID"] == str(RANDOM_TYPE)
        marks = {
            "follower": self.difficulty(row) == FOLLOWER_DIFFICULTY,
            "holiday": row["Group_ID"] == WORLD_EVENTS_GROUP,
            "timewalking": timewalking,
            "remix": self.retail and self.is_remix(row),
            "closed": self.is_closed(row),
        }
        return [field for field, marked in marks.items() if marked]

    def shown(self):
        """The headers with their dungeons in list order, then the other rows, the raid wings in their order."""
        dungeons = [self.dungeon(row) for row in self.rows.values()]
        result = []
        for group in sorted(self.groups.values(), key=lambda group: int(group["Order_index"])):
            members = [row for row in dungeons if row["header"] == -int(group["ID"])]
            if members:
                result += [self.header(group), *sorted(members, key=lambda row: (row["min_level"], row["name"]))]
        return result + sorted((row for row in dungeons if row["header"] == 0), key=self.wing_order)

    def header(self, group):
        kind = int(group["TypeID"]) if self.wrath else INSTANCE_TYPE
        return {"id": -int(group["ID"]), "name": text(group["Name_lang"]), "type_id": kind, "header": -int(group["ID"])}

    def wing_order(self, dungeon):
        row = self.rows[dungeon["id"]]
        wing = (row["TypeID"], row["Subtype"]) == (str(INSTANCE_TYPE), str(RAID))
        return int(row["Order_index"]) + 1 if wing else 0


def dungeon_rows(export):
    rows = read(export, "LFGDungeons")
    if (ROOT / "data/blizzard/db2" / export / "LFGDungeonGroup.csv").exists():
        return DungeonTable(export, rows).shown()
    era_rows = {row["ID"]: row for row in read(CATALOGS["era"], "LFGDungeons")}
    return [vanilla_dungeon(row, era_rows) for row in rows]


def ptr_changes(retail_rows):
    """The rows of PTR that Retail does not have in this form."""
    changed = {row["ID"]: row for row in read(PTR, "LFGDungeons")}
    table = {row["ID"]: row for row in read(RETAIL, "LFGDungeons")} | changed
    return [row for row in DungeonTable(RETAIL, list(table.values())).shown() if row not in retail_rows]


def dungeon_static(name, rows):
    return ["", "#[rustfmt::skip]", f"{name}: &[DungeonRow] = &[", *(row_line("DungeonRow", row) for row in rows), "];"]


def catalog_source(export):
    shown = activities(export)
    dungeons = dungeon_rows(export)
    changes = [
        "",
        f"/// Rows of {PTR} that replace or follow the Retail rows.",
        *dungeon_static("pub(super) static PTR_DUNGEONS", ptr_changes(dungeons))[1:],
    ] if export == RETAIL else []
    return "\n".join([
        f"//! Generated by tools/gen_lfg_catalog.py from data/blizzard/db2/{export}.",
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
        *dungeon_static("static DUNGEONS", dungeons),
        *changes,
        "",
    ])


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--sources", type=Path, metavar="DIR")
    source = parser.parse_args().sources
    if source:
        write_sources(source)
    for module, export in CATALOGS.items():
        path = ROOT / "crates/sim-base/src/lua_api/state/defaults/lfg" / f"{module}.rs"
        path.write_text(catalog_source(export), encoding="utf-8")


if __name__ == "__main__":
    main()
