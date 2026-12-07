#!/usr/bin/env python3
"""Project Retail 12.1.5.70688 character creation DB2 CSV exports into the runtime catalog."""

import argparse
import csv
import hashlib
import json
from collections import defaultdict
from pathlib import Path

BUILD = "70688"
TABLES = (
    "ChrCustomizationCategory", "ChrCustomizationOption", "ChrCustomizationChoice",
    "ChrRaceXChrModel", "UiTextureAtlasMember",
)


def read_exports(directory):
    tables, hashes = {}, {}
    for table in TABLES:
        path = directory / f"{table}-{BUILD}.csv"
        hashes[table] = hashlib.sha256(path.read_bytes()).hexdigest()
        with path.open(encoding="utf-8-sig", newline="") as source:
            tables[table] = list(csv.DictReader(source))
    return tables, hashes


def index_choices(rows):
    choices = defaultdict(list)
    for row in sorted(rows, key=lambda row: int(row["UiOrderIndex"])):
        choices[int(row["ChrCustomizationOptionID"])].append({
            "id": int(row["ID"]), "name": row["Name_lang"], "sound_kit": int(row["SoundKitID"]),
        })
    return choices


def project_options(rows, choices):
    options = defaultdict(list)
    for row in sorted(rows, key=lambda row: int(row["OrderIndex"])):
        option_id = int(row["ID"])
        if option_id not in choices:
            continue
        options[int(row["ChrModelID"])].append({
            "category": int(row["ChrCustomizationCategoryID"]), "id": option_id,
            "name": row["Name_lang"], "order": int(row["OrderIndex"]),
            "option_type": int(row["OptionType"]), "choices": choices[option_id],
        })
    return options


def project_categories(rows, atlas_names):
    return [{
        "id": int(row["ID"]), "name": row["CategoryName_lang"],
        "icon_id": int(row["CustomizeIcon"]), "icon": atlas_names.get(row["CustomizeIcon"]),
        "selected_icon_id": int(row["CustomizeIconSelected"]),
        "selected_icon": atlas_names.get(row["CustomizeIconSelected"]),
        "order": int(row["OrderIndex"]), "zoom": int(row["CameraZoomLevel"]),
        "distance": float(row["CameraDistanceOffset"]), "flags": int(row["Flags"]),
        "form_id": int(row["SpellShapeshiftFormID"]),
    } for row in rows]


def project_catalog(tables, hashes):
    race_models = [[int(row[key]) for key in ("ChrRacesID", "Sex", "ChrModelID")]
                   for row in tables["ChrRaceXChrModel"]]
    # Use the first DB2 relationship for each race and sex; alternate model
    # eligibility is not part of this projection.
    default_models = {}
    for race, sex, model in race_models:
        default_models.setdefault((race, sex), model)
    choices = index_choices(tables["ChrCustomizationChoice"])
    options = project_options(tables["ChrCustomizationOption"], choices)
    rows = [option for model in set(default_models.values()) for option in options[model]]
    category_ids = {option["category"] for option in rows}
    atlas_names = {row["UiTextureAtlasElementID"]: row["CommittedName"]
                   for row in tables["UiTextureAtlasMember"]}
    categories = project_categories(tables["ChrCustomizationCategory"], atlas_names)
    return {
        "source": {"build": f"12.1.5.{BUILD}", "sha256": hashes},
        "models": [[race, sex, model] for (race, sex), model in default_models.items()],
        "categories": [row for row in categories if row["id"] in category_ids],
        "options": {model: options[model] for model in sorted(set(default_models.values()))},
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("csv_dir", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    catalog = project_catalog(*read_exports(args.csv_dir))
    args.output.write_text(json.dumps(catalog, ensure_ascii=False, separators=(",", ":")) + "\n")


if __name__ == "__main__":
    main()
