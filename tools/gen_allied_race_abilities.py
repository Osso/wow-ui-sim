#!/usr/bin/env python3
"""Write data/blizzard/allied-races/racial-abilities.json from the enUS client tables.

AlliedRace selects the races; ChrRaceRacialAbility gives name, long description,
icon and order. Source: https://wago.tools/db2/<Table>/csv?build=<build>.
"""
import argparse
import csv
import hashlib
import io
import json
import urllib.request
from pathlib import Path

BUILD = "12.1.5.70783"
URL = "https://wago.tools/db2/{table}/csv?build={build}"
OUTPUT = Path(__file__).resolve().parents[1] / "data/blizzard/allied-races/racial-abilities.json"


def fetch(table, build):
    request = urllib.request.Request(
        URL.format(table=table, build=build), headers={"User-Agent": "wow-ui-sim-data-gen"}
    )
    with urllib.request.urlopen(request, timeout=60) as response:
        return response.read()


def read_rows(data):
    return list(csv.DictReader(io.StringIO(data.decode("utf-8"))))


def project(allied_races, abilities):
    races = sorted(int(row["RaceID"]) for row in allied_races)
    ordered = sorted(abilities, key=lambda row: int(row["_Order"]))
    return {
        str(race): [
            {
                "name": row["Name_lang"],
                "description": row["Description_lang"],
                "icon": int(row["Icon"]),
            }
            for row in ordered
            if int(row["ChrRacesID"]) == race
        ]
        for race in races
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--build", default=BUILD)
    parser.add_argument("--output", type=Path, default=OUTPUT)
    args = parser.parse_args()
    data = {table: fetch(table, args.build) for table in ("AlliedRace", "ChrRaceRacialAbility")}
    model = {
        "source": {
            "build": args.build,
            "csv_url_template": URL.replace("{build}", args.build),
            "sha256": {table: hashlib.sha256(raw).hexdigest() for table, raw in data.items()},
        },
        "abilities": project(*(read_rows(raw) for raw in data.values())),
    }
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(model, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
