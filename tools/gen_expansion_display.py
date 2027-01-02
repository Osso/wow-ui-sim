#!/usr/bin/env python3
"""Write the GetExpansionDisplayInfo records of a client from its DB2 exports.

Reads the display tables of the export (EXPORTS) and UiTextureAtlasElement
in data/blizzard/db2/<export>. Writes expansion-display-records.json there, in the format of
the A_Admin.SetGlobalObservations field `expansionDisplayRecords`, and
expansion-display-provenance.json.
"""

import csv
import hashlib
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
# Locale is the source of the display expansion level in src/client_profile.rs.
MAINLINE_TABLES = ["Locale", "UIExpansionDisplayInfo", "UIExpansionDisplayInfoIcon"]
# Classic exports: Wago has no icon table, and `Locale` has no display level.
CLASSIC_TABLES = ["UIExpansionDisplayInfo"]
# Export: interface version and the tables that the provenance file records.
EXPORTS = {
    "wowforever-1.60.1.70707": (16001, MAINLINE_TABLES),
    "retail-12.1.5.70783": (120105, [*MAINLINE_TABLES, "UiTextureKit"]),
    "ptr-12.1.7.70493": (120107, [*MAINLINE_TABLES, "UiTextureKit"]),
    "mists-5.5.4.70268": (50504, CLASSIC_TABLES),
    "era-1.15.9.70003": (11509, CLASSIC_TABLES),
}
# INFERRED: the unnamed column is the release type. The Forever row holds 1, the
# default of the native argument (clean-room answer 141); the Classic exports hold
# 1 and 2, the values of `Enum.ReleaseType`.
RELEASE_TYPE = "Field_12_0_0_63854_004"


def read(directory, table):
    with open(directory / f"{table}.csv", encoding="utf-8-sig", newline="") as file:
        return list(csv.DictReader(file))


def sound_kit(value):
    # INFERRED: 0 means no sound kit; the documented field is nilable.
    return int(value) or None


def texture_kit(value, kits):
    # INFERRED: 0 means no texture kit; the documented field is not nilable.
    return "" if value == "0" else kits[value]


def features(info_id, icons):
    rows = sorted((row for row in icons if row["ParentID"] == info_id), key=lambda row: int(row["ID"]))
    return [{"icon": int(row["FeatureIcon"]), "text": row["FeatureDescription_lang"]} for row in rows]


def names(directory, table, column):
    return {row["ID"]: row[column] for row in read(directory, table)}


def record(row, icons, atlases, kits):
    return {
        "expansionLevel": int(row["ExpansionLevel"]),
        "releaseType": int(row[RELEASE_TYPE]),
        "info": {
            "logo": int(row["ExpansionLogo"]),
            # INFERRED: a banner without an atlas row has no name.
            "banner": atlases.get(row["ExpansionBanner"], ""),
            "features": features(row["ID"], icons),
            "highResBackgroundID": int(row["HighResBackgroundID"]),
            "lowResBackgroundID": int(row["LowResBackgroundID"]),
            "textureKit": texture_kit(row["UiTextureKitID"], kits),
            "glueAmbianceSoundKit": sound_kit(row["GlueAmbianceSoundKit"]),
            "glueMusicSoundKit": sound_kit(row["GlueMusicSoundKit"]),
            "glueCreditsSoundKit": sound_kit(row["GlueCreditsSoundKit"]),
        },
    }


def provenance(directory, export, interface, source_tables):
    build = export.rsplit("-", 1)[1]
    tables = {}
    for table in source_tables:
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


def generate(export, interface, source_tables):
    directory = ROOT / "data/blizzard/db2" / export
    atlases = names(directory, "UiTextureAtlasElement", "Name")
    kits = names(directory, "UiTextureKit", "KitPrefix") if "UiTextureKit" in source_tables else {}
    icon_table = "UIExpansionDisplayInfoIcon"
    icons = read(directory, icon_table) if icon_table in source_tables else []
    records = [record(row, icons, atlases, kits) for row in read(directory, "UIExpansionDisplayInfo")]
    write_json(directory / "expansion-display-records.json", records)
    write_json(
        directory / "expansion-display-provenance.json",
        provenance(directory, export, interface, source_tables),
    )


if __name__ == "__main__":
    for name, (interface_version, tables) in EXPORTS.items():
        generate(name, interface_version, tables)
