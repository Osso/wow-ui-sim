#!/usr/bin/env python3
"""Generate item specialization inputs from build 12.1.5.70391 DB2 CSVs."""

# ItemSparse.Flags_0 bit copied into the derived record's itemFlag27 (WM58).
ITEM_FLAG_27 = 134217728

import argparse
import csv
from pathlib import Path

OUTPUT = Path(__file__).resolve().parents[1] / "crates/sim-data/data/blizzard/item_spec_inputs.rs"


def read_rows(data, name):
    with (data / f"{name}.csv").open(newline="", encoding="utf-8") as source:
        return list(csv.DictReader(source))


def stat_name(stats):
    # Keep names stable when a new item appears. Omit trailing empty slots.
    while stats and stats[-1] == -1:
        stats = stats[:-1]
    suffix = "_".join(str(value).replace("-", "M") for value in stats)
    return "STATS_" + (suffix or "EMPTY")


def generate(data):
    items = {int(row["ID"]): row for row in read_rows(data, "Item")}
    gems = {int(row["ID"]): int(row["Type"]) for row in read_rows(data, "GemProperties")}
    sparse = sorted(read_rows(data, "ItemSparse"), key=lambda row: int(row["ID"]))
    overrides = sorted(read_rows(data, "ItemSpecOverride"), key=lambda row: int(row["ItemID"]))
    specs = sorted(read_rows(data, "ChrSpecialization"), key=lambda row: int(row["ID"]))
    with OUTPUT.open("w", encoding="utf-8", newline="\n") as out:
        out.write("//! Generated from wago.tools DB2 CSV exports, build 12.1.5.70391 (enUS).\n")
        out.write("//! Regenerate with `python3 tools/gen_item_spec_data.py`.\n")
        out.write("pub static ITEMS: &[(u32, u8, u8, u8, i32, u32, [i8; 10], u8, bool)] = &[\n")
        stat_tuples = set()
        for row in sparse:
            item_id = int(row["ID"])
            item = items.get(item_id)
            if item is None:
                continue
            stats = tuple(int(row[f"StatModifier_bonusStat_{index}"]) for index in range(10))
            stat_tuples.add(stats)
            gem_type = gems.get(int(row["Gem_properties"]), 0)
            flag_27 = "true" if int(row["Flags_0"]) & ITEM_FLAG_27 else "false"
            out.write(
                f"    ({item_id}, {item['ClassID']}, {item['SubclassID']}, "
                f"{item['InventoryType']}, {row['AllowableClass']}, {gem_type}, {stat_name(stats)}, "
                f"{row['Bonding']}, {flag_27}),\n"
            )
        out.write("];\n\npub static RULES: &[(u8, u8, u8, u8, u8, u32)] = &[\n")
        for row in read_rows(data, "ItemSpec"):
            out.write(
                f"    ({row['MinLevel']}, {row['MaxLevel']}, {row['ItemType']}, "
                f"{row['PrimaryStat']}, {row['SecondaryStat']}, {row['SpecializationID']}),\n"
            )
        out.write("];\n\npub static OVERRIDES: &[(u32, u32)] = &[\n")
        for row in overrides:
            out.write(f"    ({row['ItemID']}, {row['SpecID']}),\n")
        out.write("];\n\npub static SPEC_CLASSES: &[(u32, u8, u8)] = &[\n")
        for row in specs:
            out.write(f"    ({row['ID']}, {row['ClassID']}, {row['OrderIndex']}),\n")
        out.write("];\n")
        for stats in sorted(stat_tuples):
            out.write(f"const {stat_name(stats)}: [i8; 10] = {list(stats)};\n")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("data", type=Path, help="folder with the CSV exports")
    generate(parser.parse_args().data)
