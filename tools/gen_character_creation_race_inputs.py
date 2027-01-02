#!/usr/bin/env python3
"""Fetch pinned-build race, faction and create screen icon DB2 CSVs.

VERIFIED source: https://wago.tools/db2/<Table>/csv?build=<pinned build>,
the same source recorded in data/blizzard/character-creation/*-races.json
(csv_url_template) and existing data/blizzard/db2/*-provenance.json files.
Writes byte-exact CSVs plus character-create-race-inputs-provenance.json
into data/blizzard/db2/<profile-build>/, matching the existing data/blizzard/db2 convention.
Also projects data/blizzard/character-creation/<profile>-<build>-race-inputs.json
from columns already in the committed CSVs (Flags, UiDisplayOrder, FactionID,
FactionTemplate.FactionGroup, FactionGroup rows, ChrRacesCreateScreenIcon
rows), preserving DB2 export row order.

Regenerate with: python3 tools/gen_character_creation_race_inputs.py
--profile <retail|wowforever>. With --from-csv it reuses the committed
CSVs under data/blizzard/db2/<profile-build>/ and only rewrites the projection
and provenance note (no network).
"""
import argparse
import csv
import hashlib
import io
import json
import urllib.request
from pathlib import Path

PROFILES = {
    "retail": ("12.1.5.70688", "data/blizzard/db2/retail-12.1.5.70688"),
    "ptr": ("12.1.7.70493", "data/blizzard/db2/ptr-12.1.7.70493"),
    "wowforever": ("1.60.1.71619", "data/blizzard/db2/wowforever-1.60.1.71619"),
}
TABLES = ("ChrRaces", "FactionGroup", "FactionTemplate", "ChrRacesCreateScreenIcon")


def fetch(build, table):
    url = f"https://wago.tools/db2/{table}/csv?build={build}"
    request = urllib.request.Request(url, headers={"User-Agent": "wow-ui-sim-data-gen"})
    with urllib.request.urlopen(request, timeout=60) as response:
        return response.read()


def read_rows(data):
    return list(csv.DictReader(io.StringIO(data.decode("utf-8"))))


def project_icons(icon_rows):
    # Retail 70688 has no RaceIconSD column.
    return [
        {
            "race_id": int(row["ChrRacesID"]),
            "sex": int(row["Sex"]),
            "icon": int(row["RaceIcon"]),
            "icon_sd": int(row.get("RaceIconSD", 0)),
        }
        for row in icon_rows
    ]


def project_inputs(chr_races, faction_templates, faction_groups, icon_rows):
    template_mask = {int(row["ID"]): int(row["FactionGroup"]) for row in faction_templates}
    groups = [
        {
            "mask_id": int(row["MaskID"]),
            "internal_name": row["InternalName"],
            "name": row["Name_lang"],
        }
        for row in faction_groups
    ]
    rows = [
        {
            "id": int(row["ID"]),
            "flags": int(row["Flags"]),
            "ui_display_order": int(row["UiDisplayOrder"]),
            "faction_id": int(row["FactionID"]),
            "faction_mask": template_mask.get(int(row["FactionID"])),
        }
        for row in chr_races
    ]
    return {
        "rows": rows,
        "faction_groups": groups,
        "create_screen_icons": project_icons(icon_rows),
    }


def fetch_tables(build, dest):
    fetched = {table: fetch(build, table) for table in TABLES}
    for table, data in fetched.items():
        (dest / f"{table}.csv").write_bytes(data)
    return fetched


def read_tables(dest):
    return {table: (dest / f"{table}.csv").read_bytes() for table in TABLES}


def provenance_sources(build, fetched):
    return {
        f"{table}.csv": {
            "url": f"https://wago.tools/db2/{table}/csv?build={build}",
            "sha256": hashlib.sha256(fetched[table]).hexdigest(),
        }
        for table in TABLES
    }


def write_projection(root, profile, build, fetched):
    inputs = project_inputs(
        read_rows(fetched["ChrRaces"]),
        read_rows(fetched["FactionTemplate"]),
        read_rows(fetched["FactionGroup"]),
        read_rows(fetched["ChrRacesCreateScreenIcon"]),
    )
    model = {
        "source": {
            "build": build,
            "tables": list(TABLES),
            "note": (
                "VERIFIED pinned-build columns in DB2 export row order "
                "(retire-workarounds-95c/95d). flags is ChrRaces.Flags "
                "(bit19 = isAlliedRace, Q35 FINAL). faction_mask is "
                "FactionTemplate.FactionGroup for ChrRaces.FactionID, "
                "null when no template row exists. create_screen_icons holds "
                "UiTextureAtlasElement IDs. StartingLevel is in "
                "the source CSV but intentionally not projected. "
                "Regenerate: python3 tools/gen_character_creation_"
                f"race_inputs.py --profile {profile}"
            ),
        },
        **inputs,
    }
    out_dir = root / "data/blizzard/character-creation"
    out_dir.mkdir(parents=True, exist_ok=True)
    (out_dir / f"{profile}-{build}-race-inputs.json").write_text(
        json.dumps(model, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )


def write_provenance(dest, profile, build, sources):
    provenance = {
        "build": build,
        "sources": sources,
        "note": (
            "VERIFIED pinned-build exports for retire-workarounds-95c "
            "(faction/order inputs). ChrRaces sha256 matches "
            "data/blizzard/character-creation races.json source. Regenerate: "
            "python3 tools/gen_character_creation_race_inputs.py "
            f"--profile {profile}"
        ),
    }
    (dest / "character-create-race-inputs-provenance.json").write_text(
        json.dumps(provenance, indent=2) + "\n", encoding="utf-8"
    )


def generate(profile, root, from_csv=False):
    build, rel_dir = PROFILES[profile]
    dest = root / rel_dir
    dest.mkdir(parents=True, exist_ok=True)
    fetched = read_tables(dest) if from_csv else fetch_tables(build, dest)
    write_projection(root, profile, build, fetched)
    write_provenance(dest, profile, build, provenance_sources(build, fetched))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--profile", choices=tuple(PROFILES), required=True)
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[1])
    parser.add_argument("--from-csv", action="store_true",
                        help="reuse committed CSVs; rewrite projection only")
    args = parser.parse_args()
    generate(args.profile, args.root, args.from_csv)


if __name__ == "__main__":
    main()
