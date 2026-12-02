#!/usr/bin/env python3
"""Project the pinned Retail battle-pet parser inputs from CSV."""
import csv
import json
from pathlib import Path

DATA = Path(__file__).resolve().parents[1] / "data/db2/retail-12.1.5.70783"


def rows(table):
    with (DATA / f"{table}.csv").open(encoding="utf-8", newline="") as source:
        return list(csv.DictReader(source))


def normal_turns():
    return {
        row["ID"]: (int(row["BattlePetAbilityID"]), int(row["OrderIndex"]))
        for row in rows("BattlePetAbilityTurn") if row["TurnTypeEnum"] == "0"
    }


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
    turns = normal_turns()
    labels = effect_labels()
    result = {
        "effect_names": sorted({name for names in labels.values() for name in names if name}),
        "effects": effects(turns, labels),
        "turn_counts": {ability: max(order for a, order in turns.values() if a == ability)
                        for ability in {a for a, _ in turns.values()}},
        "state_ids": {row["LuaName"]: int(row["ID"])
                      for row in rows("BattlePetState") if row["LuaName"]},
        "state_modifications": state_modifications(),
    }
    text = json.dumps(result, ensure_ascii=False, sort_keys=True, separators=(",", ":"))
    (DATA / "pet-ability-effects.json").write_text(text + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
