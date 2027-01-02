#!/usr/bin/env python3
"""Project the pinned Retail battle-pet parser inputs from CSV."""
import csv
from collections import defaultdict
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
# Optional argument: a data/blizzard/db2/<profile-build> directory; default is Retail.
DATA = ROOT / (sys.argv[1] if len(sys.argv) > 1 else "data/blizzard/db2/retail-12.1.5.70783")


def rows(table):
    with (DATA / f"{table}.csv").open(encoding="utf-8", newline="") as source:
        return list(csv.DictReader(source))


def catalog_turns():
    groups = defaultdict(list)
    for row in rows("BattlePetAbilityTurn"):
        groups[int(row["BattlePetAbilityID"])].append(row)
    turns, normal_counts, proc_indices = {}, {}, {}
    for ability, entries in groups.items():
        # R88h258: VERIFIED type-0 then type-1 passes, one-based ordinal.
        # INFERRED tie order: tie on stored OrderIndex breaks by row ID.
        ordered = sorted(entries, key=lambda row: tuple(int(row[key]) for key in (
            "TurnTypeEnum", "OrderIndex", "ID")))
        for index, row in enumerate(ordered, 1):
            turns[row["ID"]] = (ability, index)
            if row["TurnTypeEnum"] == "0":
                normal_counts[ability] = index
            elif row["TurnTypeEnum"] == "1":
                event = int(row["EventTypeEnum"])
                proc_indices.setdefault(ability, {}).setdefault(event, index)
    return turns, normal_counts, proc_indices


def effect_labels():
    return {
        row["ID"]: [row[f"ParamLabel_{slot}"].lower() for slot in range(6)]
        for row in rows("BattlePetEffectProperties")
    }


def effects(turns, labels):
    result = {}
    for row in rows("BattlePetAbilityEffect"):
        turn = turns.get(row["BattlePetAbilityTurnID"])
        properties = row["BattlePetEffectPropertiesID"]
        if turn is None or properties == "0":
            continue
        ability, order = turn
        entries = result.setdefault(ability, {}).setdefault(order, {})
        index = int(row["OrderIndex"])
        if index in entries:
            raise ValueError(f"Duplicate effect: {(ability, order, index)}")
        names = labels[properties]
        entries[index] = {
            name: int(row[f"Param_{slot}"])
            for slot, name in enumerate(names) if name
        }
    return result


def state_modifications():
    result = {}
    for row in rows("BattlePetAbilityState"):
        ability = int(row["BattlePetAbilityID"])
        state = int(row["BattlePetStateID"])
        mods = result.setdefault(ability, {})
        if state in mods:
            raise ValueError(f"Duplicate ability state: {(ability, state)}")
        mods[state] = int(row["Value"])
    return result


def main():
    turns, normal_counts, proc_indices = catalog_turns()
    labels = effect_labels()
    result = {
        "effect_names": sorted({name for names in labels.values() for name in names if name}),
        "effects": effects(turns, labels),
        "turn_counts": normal_counts,
        "proc_indices": proc_indices,
        "state_ids": {row["LuaName"]: int(row["ID"])
                      for row in rows("BattlePetState") if row["LuaName"]},
        "state_modifications": state_modifications(),
    }
    text = json.dumps(result, ensure_ascii=False, sort_keys=True, separators=(",", ":"))
    (DATA / "pet-ability-effects.json").write_text(text + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
