#!/usr/bin/env python3
"""Join Covenant.FactionID -> UiCovenantDisplayInfo.FactionFontColor -> GlobalColor.

Usage: gen_major_faction_font_colors.py data/blizzard/db2/<build>
Writes MajorFactionFontColors.tsv there; factions without a complete join are omitted.
"""
import csv
import sys
from pathlib import Path


def rows(data, name):
    with (data / f"{name}.csv").open(encoding="utf-8", newline="") as source:
        return list(csv.DictReader(source))


def main():
    data = Path(__file__).resolve().parents[1] / sys.argv[1]
    colors = {row["ID"]: row for row in rows(data, "GlobalColor")}
    displays = {row["CovenantID"]: row["FactionFontColor"] for row in rows(data, "UiCovenantDisplayInfo")}
    result = []
    for covenant in rows(data, "Covenant"):
        color = colors.get(displays.get(covenant["ID"]))
        if covenant["FactionID"] == "0" or color is None:
            continue
        argb = int(color["Color"]) & 0xFFFFFFFF
        result.append((int(covenant["FactionID"]), color["ID"], color["LuaConstantName"], argb))
    lines = ["FactionID\tGlobalColorID\tBaseTag\tARGB"]
    lines += ["\t".join(map(str, row)) for row in sorted(result)]
    (data / "MajorFactionFontColors.tsv").write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
