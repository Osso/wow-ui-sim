#!/usr/bin/env python3
"""Project battle-pet DB2 CSV rows into the immutable Lua query catalog.

Usage: gen_pet_ability_catalog.py [data/blizzard/db2/<build> directory]; default is Retail.
"""
import collections
import csv
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
DATA = ROOT / (sys.argv[1] if len(sys.argv) > 1 else "data/blizzard/db2/retail-12.1.5.70783")


def rows(name):
    with (DATA / f"{name}.csv").open(encoding="utf-8", newline="") as source:
        return list(csv.DictReader(source))


def abilities():
    return {
        int(row["ID"]): [
            row["Name_lang"], int(row["IconFileDataID"]), int(row["PetTypeEnum"]) + 1,
            int(row["Cooldown"]), row["Description_lang"], int(row["Flags"]),
        ]
        for row in rows("BattlePetAbility")
    }


def species(ability_ids):
    groups = collections.defaultdict(list)
    for row in rows("BattlePetSpeciesXAbility"):
        level, slot, link, ability = (int(row[key]) for key in (
            "RequiredLevel", "SlotEnum", "ID", "BattlePetAbilityID"))
        if ability not in ability_ids:
            raise ValueError(f"Missing ability {ability} for link {link}")
        groups[int(row["BattlePetSpeciesID"])].append((level, slot, link, ability))
    return {
        species_id: [[ability, level] for level, _, _, ability in sorted(entries)]
        for species_id, entries in sorted(groups.items())
    }


def main():
    metadata = abilities()
    result = {"species": species(metadata), "abilities": dict(sorted(metadata.items()))}
    output = DATA / "pet-ability-catalog.json"
    output.write_text(json.dumps(result, ensure_ascii=False, separators=(",", ":")) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
