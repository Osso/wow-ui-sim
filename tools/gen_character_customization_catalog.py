#!/usr/bin/env python3
"""Project character customization DB2 CSV exports (<Table>-<build number>.csv) into the runtime catalog.

Rows that no player can see are left out, so a missing row is not a data fault: a choice whose requirement has
ReqType bit 0 clear and whose Flags do not have 0x40 (show as locked), and an option whose requirement has
ReqType bit 0 clear.

Usage: gen_character_customization_catalog.py <csv dir> <output json> --build 12.1.7.70493
"""

import argparse
import csv
import hashlib
import json
from collections import defaultdict
from pathlib import Path

TABLES = (
    "ChrCustomizationCategory", "ChrCustomizationOption", "ChrCustomizationChoice",
    "ChrCustomizationReq", "ChrCustomizationReqChoice",
    "ChrRaceXChrModel", "ChrRaces", "UiTextureAtlasElement",
    "ChrModel", "ConditionalChrModel", "PlayerCondition", "ContentTuning",
)
# ConditionalChrModel.Flags: the models of an ordinary barber chair (1 warlock, 2 druid). The other
# bits are mounts and other chairs.
ORDINARY_CHAIR = 1 | 2
# ChrCustomizationReq.ReqType bit 0 and ChrCustomizationChoice.Flags.
PLAYER_REQUIREMENT, SHOW_LOCKED = 1, 0x40


def read_exports(directory, build):
    tables, hashes = {}, {}
    for table in TABLES:
        path = directory / f"{table}-{build.rsplit('.', 1)[1]}.csv"
        hashes[table] = hashlib.sha256(path.read_bytes()).hexdigest()
        with path.open(encoding="utf-8-sig", newline="") as source:
            tables[table] = list(csv.DictReader(source))
    return tables, hashes


def client_patch(build):
    """1.60.1.70707 -> 16001, 12.1.5.70688 -> 120105."""
    major, minor, patch, _ = map(int, build.split("."))
    return major * 10000 + minor * 100 + patch


def without_defaults(**fields):
    return {name: value for name, value in fields.items() if value}


def novelty(row, requirements, patch):
    """Why a choice can be new. All other values of AddedInPatch have no effect."""
    if int(row["AddedInPatch"]) == patch:
        return "patch"
    requirement = requirements.get(int(row["ChrCustomizationReqID"]), {})
    unlocked = any(requirement.get(key) for key in ("achievement", "quest"))
    return "unlock" if row["AddedInPatch"] == "0" and unlocked else None


def for_players(requirement_id, requirements):
    return requirement_id not in requirements or requirements[requirement_id]["type"] & PLAYER_REQUIREMENT


def index_choices(rows, requirements, patch):
    choices = defaultdict(list)
    for row in sorted(rows, key=lambda row: int(row["UiOrderIndex"])):
        shown_locked = int(row["Flags"]) & SHOW_LOCKED
        if not (shown_locked or for_players(int(row["ChrCustomizationReqID"]), requirements)):
            continue
        choices[int(row["ChrCustomizationOptionID"])].append({
            "id": int(row["ID"]), "name": row["Name_lang"], "sound_kit": int(row["SoundKitID"]),
            **without_defaults(req=int(row["ChrCustomizationReqID"]), flags=int(row["Flags"]),
                               new=novelty(row, requirements, patch)),
        })
    return choices


def restriction_mask(*words):
    """Signed 32-bit words, lowest first. 0 and "all bits" both mean no restriction."""
    mask = sum((int(word) & 0xFFFFFFFF) << (32 * index) for index, word in enumerate(words))
    return 0 if mask == (1 << (32 * len(words))) - 1 else mask


def allowed_races(row, race_bits):
    """The races of RaceMasks, whose bits are ChrRaces.PlayableRaceBit. Empty is no restriction."""
    mask = restriction_mask(row["RaceMasks_0"], row["RaceMasks_1"])
    return [race for race, bit in race_bits if mask >> bit & 1]


def group_required_choices(rows, option_of_choice):
    groups = defaultdict(lambda: defaultdict(list))
    for row in rows:
        choice = int(row["ChrCustomizationChoiceID"])
        if choice in option_of_choice:
            groups[int(row["ChrCustomizationReqID"])][option_of_choice[choice]].append(choice)
    return groups


def project_requirements(rows, groups, race_bits):
    return {int(row["ID"]): {"type": int(row["ReqType"]), **without_defaults(
        source=row["ReqSource_lang"],
        classes=restriction_mask(row["ClassMask"]),
        races=allowed_races(row, race_bits),
        achievement=int(row["ReqAchievementID"]),
        quest=int(row["ReqQuestID"]),
        appearance=int(row["ReqItemModifiedAppearanceID"]),
        no_reader=int(row["RegionGroupMask"]),
        choices=list(groups[int(row["ID"])].items()),
    ), **({} if row["OverrideArchive"] == "-1" else {"archive": int(row["OverrideArchive"])})}
        for row in rows}


def used_requirements(options, forms, requirements):
    used = {row.get("req") for option in options for row in (option, *option["choices"])}
    used |= {form.get("req") for form in forms}
    used = {key: value for key, value in requirements.items() if key in used}
    if unread := [key for key, value in used.items() if "no_reader" in value]:
        raise SystemExit(f"region requirements have no reader: {unread}")
    return used


def project_options(rows, choices, requirements):
    options = defaultdict(list)
    for row in sorted(rows, key=lambda row: int(row["OrderIndex"])):
        option_id = int(row["ID"])
        if option_id not in choices or not for_players(int(row["Requirement"]), requirements):
            continue
        options[int(row["ChrModelID"])].append({
            "category": int(row["ChrCustomizationCategoryID"]), "id": option_id,
            "name": row["Name_lang"], "order": int(row["SecondaryOrderIndex"]),
            "option_type": int(row["OptionType"]), "choices": choices[option_id],
            **without_defaults(req=int(row["Requirement"]), flags=int(row["Flags"])),
        })
    return options


def project_categories(rows, atlas_names):
    return [{
        "id": int(row["ID"]), "name": row["CategoryName_lang"],
        "icon_id": int(row["CustomizeIcon"]), "icon": atlas_names.get(row["CustomizeIcon"]),
        "selected_icon_id": int(row["CustomizeIconSelected"]),
        "selected_icon": atlas_names.get(row["CustomizeIconSelected"]),
        "order": int(row["OrderIndex"]), "zoom": int(row["CameraZoomLevel"]),
        "distance": float(row["CameraDistanceOffset"]), "flags": int(row["Flags"]),
        "form_id": int(row["SpellShapeshiftFormID"]),
    } for row in rows]


def form_condition(condition, tunings):
    """The spell or the level that a PlayerCondition asks for."""
    spell, tuning = int(condition["SpellID_0"]), condition["ContentTuningID"]
    level = 0 if tuning == "0" else int(tunings[tuning]["MinLevelSquish"])
    if not (spell or level):
        raise SystemExit(f"PlayerCondition {condition['ID']} has no reader")
    return without_defaults(spell=spell, level=level)


def project_forms(tables):
    conditions = {row["ID"]: row for row in tables["PlayerCondition"]}
    tunings = {row["ID"]: row for row in tables["ContentTuning"]}
    return [{
        "model": int(row["ChrModelID"]), "category": int(row["ChrCustomizationCategoryID"]),
        **without_defaults(req=int(row["ChrCustomizationReqID"])),
        **(form_condition(conditions[row["PlayerConditionID"]], tunings) if row["PlayerConditionID"] != "0" else {}),
    } for row in tables["ConditionalChrModel"] if int(row["Flags"]) & ORDINARY_CHAIR]


def project_catalog(tables, hashes, build):
    race_models = [[int(row[key]) for key in ("ChrRacesID", "Sex", "ChrModelID")]
                   for row in tables["ChrRaceXChrModel"]]
    # Use the first DB2 relationship for each race and sex; alternate model
    # eligibility is not part of this projection.
    default_models = {}
    for race, sex, model in race_models:
        default_models.setdefault((race, sex), model)
    choice_rows = tables["ChrCustomizationChoice"]
    option_of_choice = {int(row["ID"]): int(row["ChrCustomizationOptionID"]) for row in choice_rows}
    groups = group_required_choices(tables["ChrCustomizationReqChoice"], option_of_choice)
    race_bits = [(int(row["ID"]), int(row["PlayableRaceBit"])) for row in tables["ChrRaces"]
                 if row["PlayableRaceBit"] != "-1"]
    requirements = project_requirements(tables["ChrCustomizationReq"], groups, race_bits)
    choices = index_choices(choice_rows, requirements, client_patch(build))
    options = project_options(tables["ChrCustomizationOption"], choices, requirements)
    forms = project_forms(tables)
    models = sorted({*default_models.values(), *(form["model"] for form in forms)})
    rows = [option for model in models for option in options[model]]
    category_ids = {row["category"] for row in (*rows, *forms)}
    atlas_names = {row["ID"]: row["Name"] for row in tables["UiTextureAtlasElement"]}
    categories = project_categories(tables["ChrCustomizationCategory"], atlas_names)
    return {
        "source": {"build": build, "sha256": hashes},
        "models": [[race, sex, model] for (race, sex), model in default_models.items()],
        "categories": [row for row in categories if row["id"] in category_ids],
        "requirements": used_requirements(rows, forms, requirements),
        "options": {model: options[model] for model in models},
        "forms": forms,
        "model_ids": sorted(int(row["ID"]) for row in tables["ChrModel"]),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("csv_dir", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--build", required=True)
    args = parser.parse_args()
    catalog = project_catalog(*read_exports(args.csv_dir, args.build), args.build)
    args.output.write_text(json.dumps(catalog, ensure_ascii=False, separators=(",", ":")) + "\n")


if __name__ == "__main__":
    main()
