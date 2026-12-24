#!/usr/bin/env python3
"""Project the covenant display catalog from full wago DB2 CSV exports.

Usage: gen_covenant_display.py <csv dir> <output>
"""
import argparse
import csv
import json
from pathlib import Path


def rows(directory, table):
    with (directory / f"{table}.csv").open(encoding="utf-8-sig", newline="") as source:
        return list(csv.DictReader(source))


# The four Shadowlands covenants; later Covenant rows are renown factions.
COVENANTS = ("1", "2", "3", "4")
SOUNDS = (
    "CelebrationSoundKitID", "AnimaChannelSelectSoundKitID", "AnimaChannelActiveSoundKitID",
    "AnimaGemsFullSoundKitID", "AnimaNewGemSoundKitID", "AnimaReinforceSelectSoundKitID",
    "UpgradeTabSelectSoundKitID", "ReservoirFullSoundKitID", "BeginResearchSoundKitID",
    "RenownFanfareSoundKitID",
)


def project(directory):
    covenants = {row["ID"]: row for row in rows(directory, "Covenant") if row["ID"] in COVENANTS}
    kits = {row["ID"]: row["KitPrefix"] for row in rows(directory, "UiTextureKit")}
    displays = [{
        "id": int(covenant["ID"]), "name": covenant["Name_lang"],
        "textureKit": kits[info["UiTextureKitID"]], "factionId": int(covenant["FactionID"]),
        "sounds": [int(info[column]) for column in SOUNDS],
    } for info in rows(directory, "UiCovenantDisplayInfo")
        if (covenant := covenants.get(info["CovenantID"]))]
    displays.sort(key=lambda row: row["id"])
    return json.dumps(displays, ensure_ascii=False, indent=2) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("csv_dir", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    args.output.write_text(project(args.csv_dir), encoding="utf-8")


if __name__ == "__main__":
    main()
