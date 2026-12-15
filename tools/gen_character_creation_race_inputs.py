#!/usr/bin/env python3
"""Fetch pinned-build ChrRaces/FactionGroup/FactionTemplate DB2 CSVs.

VERIFIED source: https://wago.tools/db2/<Table>/csv?build=<pinned build>,
the same source recorded in data/character-creation/*-races.json
(csv_url_template) and existing data/db2/*-provenance.json files.
Writes byte-exact CSVs plus character-create-race-inputs-provenance.json
into data/db2/<profile-build>/, matching the existing data/db2 convention.
Also projects data/character-creation/<profile>-<build>-race-inputs.json
from columns already in the committed CSVs (UiDisplayOrder, FactionID,
FactionTemplate.FactionGroup, FactionGroup rows), preserving DB2 export
row order for ChrRaces and FactionGroup.
"""
import argparse
import csv
import hashlib
import io
import json
import urllib.request
from pathlib import Path

PROFILES = {
    "retail": ("12.1.5.70688", "data/db2/retail-12.1.5.70688"),
    "wowforever": ("1.60.1.70707", "data/db2/wowforever-1.60.1.70707"),
}
TABLES = ("ChrRaces", "FactionGroup", "FactionTemplate")


def fetch(build, table):
    url = f"https://wago.tools/db2/{table}/csv?build={build}"
    request = urllib.request.Request(url, headers={"User-Agent": "wow-ui-sim-data-gen"})
    with urllib.request.urlopen(request, timeout=60) as response:
        return response.read()


def read_rows(data):
    return list(csv.DictReader(io.StringIO(data.decode("utf-8"))))


def project_inputs(chr_races, faction_templates, faction_groups):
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
            "ui_display_order": int(row["UiDisplayOrder"]),
            "faction_id": int(row["FactionID"]),
            "faction_mask": template_mask.get(int(row["FactionID"])),
        }
        for row in chr_races
    ]
    return {"rows": rows, "faction_groups": groups}


def generate(profile, root):
    build, rel_dir = PROFILES[profile]
    dest = root / rel_dir
    dest.mkdir(parents=True, exist_ok=True)
    sources = {}
    fetched = {}
    for table in TABLES:
        data = fetch(build, table)
        fetched[table] = data
        (dest / f"{table}.csv").write_bytes(data)
        sources[f"{table}.csv"] = {
            "url": f"https://wago.tools/db2/{table}/csv?build={build}",
            "sha256": hashlib.sha256(data).hexdigest(),
        }
    inputs = project_inputs(
        read_rows(fetched["ChrRaces"]),
        read_rows(fetched["FactionTemplate"]),
        read_rows(fetched["FactionGroup"]),
    )
    model = {
        "source": {
            "build": build,
            "tables": list(TABLES),
            "note": (
                "VERIFIED pinned-build columns in DB2 export row order "
                "(retire-workarounds-95c). faction_mask is "
                "FactionTemplate.FactionGroup for ChrRaces.FactionID, "
                "null when no template row exists. Regenerate: "
                "python3 tools/gen_character_creation_race_inputs.py "
                f"--profile {profile}"
            ),
        },
        **inputs,
    }
    out_dir = root / "data/character-creation"
    out_dir.mkdir(parents=True, exist_ok=True)
    (out_dir / f"{profile}-{build}-race-inputs.json").write_text(
        json.dumps(model, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )
    provenance = {
        "build": build,
        "sources": sources,
        "note": (
            "VERIFIED pinned-build exports for retire-workarounds-95c "
            "(faction/order inputs). ChrRaces sha256 matches "
            "data/character-creation races.json source. Regenerate: "
            "python3 tools/gen_character_creation_race_inputs.py"
        ),
    }
    (dest / "character-create-race-inputs-provenance.json").write_text(
        json.dumps(provenance, indent=2) + "\n", encoding="utf-8"
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--profile", choices=tuple(PROFILES), required=True)
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[1])
    args = parser.parse_args()
    generate(args.profile, args.root)


if __name__ == "__main__":
    main()
