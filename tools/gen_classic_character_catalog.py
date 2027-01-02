#!/usr/bin/env python3
"""Generate the Classic character-creation catalogs from the clients' DB2 exports.

Reads data/blizzard/db2/<build>/*.csv (URL and sha256 in character-create-provenance.json)
and writes data/blizzard/character-creation/<build>-classic.rs.

INFERRED selection rules (no native evidence):
- playable race: has CharBaseInfo rows and NeutralRaceID 0 (the faction copies of
  a neutral race are not listed), ordered by UiDisplayOrder;
- player customization choice: its ChrCustomizationReq has ReqType bit 1.
"""

import collections
import csv
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BUILDS = ["era-1.15.9.70003", "mists-5.5.4.70268"]
PLAYER_REQUIREMENT = 1
CUSTOMIZATION_OPTIONS = 5


def read_table(directory: Path, name: str, provenance: dict) -> list[dict]:
    data = (directory / name).read_bytes()
    expected = provenance["files"][name]["sha256"]
    if hashlib.sha256(data).hexdigest() != expected:
        raise SystemExit(f"{directory / name}: sha256 differs from the provenance record")
    return list(csv.DictReader(data.decode("utf-8-sig").splitlines()))


def text(value: str) -> str:
    return json.dumps(value, ensure_ascii=False)


def choice_masks(choices: list[dict], requirements: dict) -> str:
    """Count the player choices of one option per class mask."""
    masks = collections.Counter()
    for choice in choices:
        requirement = requirements.get(choice["ChrCustomizationReqID"])
        if requirement is None:
            masks[-1] += 1
        elif int(requirement["ReqType"]) & PLAYER_REQUIREMENT:
            masks[int(requirement["ClassMask"]) or -1] += 1
    return ", ".join(f"({mask}, {count})" for mask, count in sorted(masks.items()))


def option_rows(tables: dict, model: str) -> str:
    requirements = {row["ID"]: row for row in tables["ChrCustomizationReq"]}
    by_index = {
        int(row["OrderIndex"]): row
        for row in tables["ChrCustomizationOption"]
        if row["ChrModelID"] == model
    }
    rows = []
    for order in range(1, CUSTOMIZATION_OPTIONS + 1):
        option = by_index.get(order)
        if option is None:
            rows.append('OptionRow { name: "", choices: &[] }')
            continue
        choices = [
            row for row in tables["ChrCustomizationChoice"]
            if row["ChrCustomizationOptionID"] == option["ID"]
        ]
        rows.append(
            f'OptionRow {{ name: {text(option["Name_lang"])}, '
            f"choices: &[{choice_masks(choices, requirements)}] }}"
        )
    return "[" + ", ".join(rows) + "]"


def random_names(tables: dict, race: str, sex: int) -> str:
    names = [
        text(row["Name"]) for row in tables["NameGen"]
        if row["RaceID"] == race and int(row["Sex"]) == sex
    ]
    return "&[" + ", ".join(names) + "]"


def faction_mask(tables: dict, race: dict) -> str:
    templates = {row["ID"]: row["FactionGroup"] for row in tables["FactionTemplate"]}
    return templates[race["FactionID"]]


def race_row(tables: dict, race: dict, classes: list[int]) -> str:
    models = {
        int(row["Sex"]): row["ChrModelID"]
        for row in tables["ChrRaceXChrModel"]
        if row["ChrRacesID"] == race["ID"]
    }
    options = ", ".join(option_rows(tables, models[sex]) for sex in (0, 1))
    names = ", ".join(random_names(tables, race["ID"], sex) for sex in (0, 1))
    return (
        "    RaceRow {\n"
        f"        id: {race['ID']},\n"
        f"        file: {text(race['ClientFileString'])},\n"
        f"        name: {text(race['Name_lang'])},\n"
        f"        name_female: {text(race['Name_female_lang'])},\n"
        f"        faction_mask: {faction_mask(tables, race)},\n"
        f"        classes: &{classes},\n"
        f"        options: [{options}],\n"
        f"        random_names: [{names}],\n"
        "    },\n"
    )


def playable_races(tables: dict) -> list[tuple[dict, list[int]]]:
    classes = collections.defaultdict(list)
    for row in tables["CharBaseInfo"]:
        classes[row["RaceID"]].append(int(row["ClassID"]))
    races = [
        row for row in tables["ChrRaces"]
        if row["ID"] in classes and int(row["NeutralRaceID"]) == 0
    ]
    races.sort(key=lambda row: (int(row["UiDisplayOrder"]), int(row["ID"])))
    return [(row, sorted(set(classes[row["ID"]]))) for row in races]


def class_rows(tables: dict) -> str:
    rows = sorted(tables["ChrClasses"], key=lambda row: int(row["ID"]))
    return "".join(
        f"    ClassRow {{ id: {row['ID']}, file: {text(row['Filename'])}, "
        f"name: {text(row['Name_lang'])} }},\n"
        for row in rows
    )


def generate(build: str) -> None:
    directory = ROOT / "data/blizzard/db2" / build
    provenance = json.loads((directory / "character-create-provenance.json").read_text())
    tables = {
        name.removesuffix(".csv"): read_table(directory, name, provenance)
        for name in provenance["files"]
    }
    races = "".join(race_row(tables, race, classes) for race, classes in playable_races(tables))
    output = ROOT / "data/blizzard/character-creation" / f"{build}-classic.rs"
    output.parent.mkdir(parents=True, exist_ok=True)
    output.write_text(
        f"// Generated by tools/gen_classic_character_catalog.py from data/blizzard/db2/{build}.\n"
        "pub static RACES: &[RaceRow] = &[\n"
        f"{races}];\n\n"
        "pub static CLASSES: &[ClassRow] = &[\n"
        f"{class_rows(tables)}];\n"
    )


def main() -> None:
    for build in BUILDS:
        generate(build)


if __name__ == "__main__":
    main()
