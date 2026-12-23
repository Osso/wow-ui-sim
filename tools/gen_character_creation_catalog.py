#!/usr/bin/env python3
"""Project the enUS ChrRaces, ChrClasses and ChrRaceRacialAbility CSV exports."""
import argparse
import csv
import hashlib
import json
from pathlib import Path

BUILDS = {"retail": "12.1.5.70688", "ptr": "12.1.7.70493", "wowforever": "1.60.1.70707"}


def read_rows(directory, table, build):
    path = directory / f"{table}-{build}.csv"
    with path.open(encoding="utf-8", newline="") as stream:
        rows = list(csv.DictReader(stream))
    return rows, hashlib.sha256(path.read_bytes()).hexdigest()


def race_text(row):
    return {
        "name": row["Name_lang"],
        "female_name": row["Name_female_lang"],
        "file_name": row["ClientFileString"],
        "lore_description": row["LoreDescription_lang"],
    }


def racial_ability(row):
    return {
        "order": int(row["_Order"]),
        "name": row["Name_lang"],
        "description": row["DescriptionShort_lang"],
        "icon": int(row["Icon"]),
    }


def class_info(row):
    return {
        "name": row["Name_lang"],
        "male_name": row["Name_male_lang"],
        "female_name": row["Name_female_lang"],
        "file_name": row["Filename"],
        "description": row["Description_lang"],
        "role_info": row["RoleInfoString_lang"],
        "disabled_string": row["DisabledString_lang"],
        "main_kit": int(row["MaleCharacterCreationVisualFallback"]) or None,
        "ground_kit": int(row["CharacterCreationGroundVisualFallback"]) or None,
        "loop_wait_ms": int(row["CharacterCreationAnimLoopWaitTimeMsFallback"]),
    }


def project(directory, build, part):
    if part == "races":
        races, race_sha = read_rows(directory, "ChrRaces", build)
        abilities, ability_sha = read_rows(directory, "ChrRaceRacialAbility", build)
        grouped = {}
        for row in abilities:
            grouped.setdefault(row["ChrRacesID"], []).append(racial_ability(row))
        return {
            "source": source(build, ChrRaces=race_sha, ChrRaceRacialAbility=ability_sha),
            "races": {row["ID"]: race_text(row) for row in races},
            "abilities": grouped,
        }
    classes, sha = read_rows(directory, "ChrClasses", build)
    return {"source": source(build, ChrClasses=sha),
            "classes": {row["ID"]: class_info(row) for row in classes}}


def source(build, **sha256):
    return {
        "build": build,
        "locale": "enUS",
        "csv_url_template": f"https://wago.tools/db2/{{table}}/csv?build={build}",
        "sha256": sha256,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("input", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("part", choices=("races", "classes"))
    parser.add_argument("--profile", choices=tuple(BUILDS), action="append")
    args = parser.parse_args()
    args.output.mkdir(exist_ok=True, parents=True)
    for profile in args.profile or BUILDS:
        build = BUILDS[profile]
        output = args.output / f"{profile}-{build}-{args.part}.json"
        model = project(args.input, build, args.part)
        output.write_text(json.dumps(model, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
