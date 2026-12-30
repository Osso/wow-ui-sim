#!/usr/bin/env python3
"""Generate static timed-POI classification from pinned client CSV exports."""

import argparse
import csv
import hashlib
from pathlib import Path

POI_CONDITION_COLUMN = "PlayerConditionID"
POI_FLAGS_COLUMN = "Flags"
CONDITION_EXPRESSION_COLUMN = "WorldStateExpressionID"


def read_rows(path):
    with path.open(newline="", encoding="utf-8-sig") as source:
        return list(csv.DictReader(source))


def sha256(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--build", required=True, help="client build of the two exports")
    parser.add_argument("--area-poi", type=Path, required=True)
    parser.add_argument("--player-condition", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    conditions = {
        int(row["ID"]): int(row[CONDITION_EXPRESSION_COLUMN])
        for row in read_rows(args.player_condition)
    }
    rows = []
    for row in read_rows(args.area_poi):
        condition = int(row[POI_CONDITION_COLUMN])
        if conditions.get(condition, 0) != 0:
            rows.append((int(row["ID"]), bool(int(row[POI_FLAGS_COLUMN]) & (1 << 22))))
    if len({row[0] for row in rows}) != len(rows):
        raise ValueError("duplicate timed POI ID")
    lines = [
        f"//! PROVENANCE: wago.tools AreaPOI and PlayerCondition {args.build} enUS.",
        f"//! AreaPOI SHA256: {sha256(args.area_poi)}",
        f"//! PlayerCondition SHA256: {sha256(args.player_condition)}",
        "//! Selection: referenced condition exists and its expression field is nonzero.",
        "",
        "pub static TIMED_AREA_POIS: &[(i32, bool)] = &[",
    ]
    lines.extend(f"    ({poi}, {str(hidden).lower()})," for poi, hidden in sorted(rows))
    lines.extend(["];", ""])
    args.output.write_text("\n".join(lines), encoding="utf-8")
    print(f"Generated {len(rows)} timed area POIs")


if __name__ == "__main__":
    main()
