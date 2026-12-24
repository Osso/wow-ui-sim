#!/usr/bin/env python3
"""Write the GetExpansionDisplayInfo records of a client from its DB2 exports.

Reads UIExpansionDisplayInfo, UIExpansionDisplayInfoIcon and UiTextureAtlasElement
in data/db2/<export>. Writes expansion-display-records.json there, in the format of
the A_Admin.SetGlobalObservations field `expansionDisplayRecords`, and
expansion-display-provenance.json.
"""

import csv
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
EXPORTS = {"wowforever-1.60.1.70707": 16001}
# Locale is the source of the display expansion level in src/client_profile.rs.
SOURCE_TABLES = ["Locale", "UIExpansionDisplayInfo", "UIExpansionDisplayInfoIcon"]
# INFERRED: the unnamed column is the release type. The Forever row holds 1, the
# default of the native argument (clean-room answer 141).
RELEASE_TYPE = "Field_12_0_0_63854_004"


def read(directory, table):
    with open(directory / f"{table}.csv", encoding="utf-8-sig", newline="") as file:
        return list(csv.DictReader(file))


def sound_kit(value):
    # INFERRED: 0 means no sound kit; the documented field is nilable.
    return int(value) or None


def texture_kit(value):
    if value != "0":
        raise ValueError(f"texture kit {value} needs a UiTextureKit export")
    return ""


def features(info_id, icons):
    rows = sorted((row for row in icons if row["ParentID"] == info_id), key=lambda row: int(row["ID"]))
    return [{"icon": int(row["FeatureIcon"]), "text": row["FeatureDescription_lang"]} for row in rows]


def record(row, icons, atlases):
    return {
        "expansionLevel": int(row["ExpansionLevel"]),
        "releaseType": int(row[RELEASE_TYPE]),
        "info": {
            "logo": int(row["ExpansionLogo"]),
            "banner": atlases[row["ExpansionBanner"]],
            "features": features(row["ID"], icons),
            "highResBackgroundID": int(row["HighResBackgroundID"]),
            "lowResBackgroundID": int(row["LowResBackgroundID"]),
            "textureKit": texture_kit(row["UiTextureKitID"]),
            "glueAmbianceSoundKit": sound_kit(row["GlueAmbianceSoundKit"]),
            "glueMusicSoundKit": sound_kit(row["GlueMusicSoundKit"]),
            "glueCreditsSoundKit": sound_kit(row["GlueCreditsSoundKit"]),
        },
    }


def provenance(directory, export, interface):
    build = export.rsplit("-", 1)[1]
    tables = {}
    for table in SOURCE_TABLES:
        data = (directory / f"{table}.csv").read_bytes()
        tables[table] = {
            "source": f"https://wago.tools/db2/{table}/csv?build={build}",
            "sha256": hashlib.sha256(data).hexdigest(),
            "rows": len(read(directory, table)),
        }
    return {
        "build": build,
        "interface": interface,
        "tables": tables,
        "banner_names": "UiTextureAtlasElement.csv",
        "regenerate": "python3 tools/gen_expansion_display.py",
        "provenance_scope": "Build-specific Wago export; independent local-CASC equality is not established.",
    }


def write_json(path, value):
    path.write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def generate(export, interface):
    directory = ROOT / "data/db2" / export
    atlases = {row["ID"]: row["Name"] for row in read(directory, "UiTextureAtlasElement")}
    icons = read(directory, "UIExpansionDisplayInfoIcon")
    records = [record(row, icons, atlases) for row in read(directory, "UIExpansionDisplayInfo")]
    write_json(directory / "expansion-display-records.json", records)
    write_json(directory / "expansion-display-provenance.json", provenance(directory, export, interface))


if __name__ == "__main__":
    for name, interface_version in EXPORTS.items():
        generate(name, interface_version)
