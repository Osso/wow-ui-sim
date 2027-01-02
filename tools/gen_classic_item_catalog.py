#!/usr/bin/env python3
"""Project the classic ItemClass/ItemSubClass DB2 exports into catalog JSON."""

import csv
import json
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
BUILDS = {"era": "era-1.15.9.70003", "mists": "mists-5.5.4.70268"}
BATTLE_PET_CLASS = 17
BATTLE_PET_STRINGS = ROOT / "data/blizzard/db2/mists-5.5.4.70268/GlobalStrings.csv"
BATTLE_PET_FAMILIES = 10


def read_rows(path):
    with path.open(newline="", encoding="utf-8") as source:
        return list(csv.DictReader(source))


def classes(build):
    rows = read_rows(ROOT / "data/blizzard/db2" / build / "ItemClass.csv")
    return [{"class_id": int(r["ClassID"]), "name": r["ClassName_lang"]} for r in rows]


def subclass(row):
    return {
        "class_id": int(row["ClassID"]),
        "subclass_id": int(row["SubClassID"]),
        "name": row["VerboseName_lang"] or row["DisplayName_lang"],
        "auction_order": int(row["AuctionHouseSortOrder"]),
        "display_flags": int(row["DisplayFlags"]),
    }


def battle_pet_subclasses():
    """ItemSubClass has no family rows: class 17 uses the pet family names."""
    strings = {r["BaseTag"]: r["TagText_lang"] for r in read_rows(BATTLE_PET_STRINGS)}
    return [
        {
            "class_id": BATTLE_PET_CLASS,
            "subclass_id": index,
            "name": strings[f"BATTLE_PET_NAME_{index + 1}"],
            "auction_order": 0,
            "display_flags": 0,
        }
        for index in range(BATTLE_PET_FAMILIES)
    ]


def subclasses(profile, build):
    rows = read_rows(ROOT / "data/blizzard/db2" / build / "ItemSubClass.csv")
    rows.sort(key=lambda r: int(r["ID"]))
    result = [subclass(r) for r in rows if int(r["SubClassID"]) >= 0]
    if profile == "mists":
        result = [r for r in result if r["class_id"] != BATTLE_PET_CLASS]
        result += battle_pet_subclasses()
    # A stable sort: equal AuctionHouseSortOrder values keep the record order.
    return sorted(result, key=lambda r: (r["class_id"], r["auction_order"]))


def main():
    for profile, build in BUILDS.items():
        catalog = {
            "build": build,
            "classes": classes(build),
            "subclasses": subclasses(profile, build),
        }
        output = ROOT / f"data/blizzard/classic-item-catalog-{profile}.json"
        output.write_text(json.dumps(catalog, indent=1) + "\n", encoding="utf-8")
        print(f"{output.name}: {len(catalog['subclasses'])} subclasses")


if __name__ == "__main__":
    main()
