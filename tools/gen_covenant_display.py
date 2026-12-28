#!/usr/bin/env python3
"""Project the covenant catalog from full wago DB2 CSV exports.

One record for each row of Covenant, in ID order. A covenant without a UiCovenantDisplayInfo row
gets an empty texture kit and no sounds.

Usage: gen_covenant_display.py <csv dir> <output>
"""
import argparse
import csv
import json
from pathlib import Path


def rows(directory, table):
    with (directory / f"{table}.csv").open(encoding="utf-8-sig", newline="") as source:
        return list(csv.DictReader(source))


SOUNDS = (
    "CelebrationSoundKitID", "AnimaChannelSelectSoundKitID", "AnimaChannelActiveSoundKitID",
    "AnimaGemsFullSoundKitID", "AnimaNewGemSoundKitID", "AnimaReinforceSelectSoundKitID",
    "UpgradeTabSelectSoundKitID", "ReservoirFullSoundKitID", "BeginResearchSoundKitID",
    "RenownFanfareSoundKitID",
)


def project(directory):
    infos = {row["CovenantID"]: row for row in rows(directory, "UiCovenantDisplayInfo")}
    kits = {row["ID"]: row["KitPrefix"] for row in rows(directory, "UiTextureKit")}
    displays = []
    for covenant in rows(directory, "Covenant"):
        info = infos.get(covenant["ID"])
        displays.append({
            "id": int(covenant["ID"]), "name": covenant["Name_lang"],
            "textureKit": kits[info["UiTextureKitID"]] if info else "",
            "factionId": int(covenant["FactionID"]),
            "sounds": [int(info[column]) if info else 0 for column in SOUNDS],
        })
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
