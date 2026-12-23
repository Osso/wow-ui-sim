#!/usr/bin/env python3
"""Project the WoD garrison architect catalog from full wago DB2 CSV exports.

Usage: gen_garrison_architect_catalog.py <csv dir> <output json>
Selection: GarrPlot 12, 13, 14 and their level-1 buildings of GarrTypeID 2, in
GarrPlotBuilding row order. No owned plans are inferred (needsPlan is true).
"""
import argparse
import csv
import json
from pathlib import Path

PLOTS = (12, 13, 14)


def rows(directory, table):
    with (directory / f"{table}.csv").open(encoding="utf-8", newline="") as source:
        return list(csv.DictReader(source))


def duration(seconds):
    parts = ((seconds // 3600, "hr"), (seconds % 3600 // 60, "min"), (seconds % 60, "sec"))
    return " ".join(f"{value} {unit}" for value, unit in parts if value)


def building(row, plot, kits):
    return {
        "buildingID": int(row["ID"]), "sizeID": plot, "name": row["AllianceName_lang"],
        "hordeName": row["HordeName_lang"], "icon": int(row["IconFileDataID"]),
        "description": row["Description_lang"], "rank": int(row["UpgradeLevel"]),
        "currencyID": int(row["CurrencyTypeID"]), "currencyQty": int(row["CurrencyQty"]),
        "goldQty": int(row["GoldCost"]), "buildTime": duration(int(row["BuildSeconds"])),
        "needsPlan": True, "textureKit": kits[row["AllianceUiTextureKitID"]],
        "hordeTextureKit": kits[row["HordeUiTextureKitID"]],
    }


def project(directory):
    kits = {row["ID"]: row["KitPrefix"] for row in rows(directory, "UiTextureKit")}
    buildings = {row["ID"]: row for row in rows(directory, "GarrBuilding")
                 if row["GarrTypeID"] == "2" and row["UpgradeLevel"] == "1"}
    sizes = [{"id": int(row["ID"]), "name": row["Name"]}
             for row in rows(directory, "GarrPlot") if int(row["ID"]) in PLOTS]
    relations = [(int(row["GarrPlotID"]), buildings.get(row["GarrBuildingID"]))
                 for row in rows(directory, "GarrPlotBuilding")]
    return {"sizes": sizes, "buildings": [
        building(row, plot, kits) for plot, row in relations if plot in PLOTS and row]}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("csv_dir", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    text = json.dumps(project(args.csv_dir), ensure_ascii=False, indent=2)
    args.output.write_text(text + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
