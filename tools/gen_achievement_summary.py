#!/usr/bin/env python3
"""Generate the Retail achievement summary records from pinned DB2 exports."""
import csv
import hashlib
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
# Optional argument: "ptr"; default is Retail.
PROFILE = sys.argv[1] if len(sys.argv) > 1 else "retail"
BUILD = {"retail": "12.1.5.70688", "ptr": "12.1.7.70493"}[PROFILE]
SOURCE = ROOT / "data/blizzard/db2" / f"{PROFILE}-{BUILD}"
OUTPUT = ROOT / f"crates/sim-data-profile/data/blizzard/achievement_summary_{PROFILE}.rs"
MISSING_SUMMARY_IDS = {7, 42, 116, 503, 513, 545, 948, 978, 1017, 6566, 7433}


def rows(table):
    with (SOURCE / f"{table}.csv").open(encoding="utf-8", newline="") as source:
        return list(csv.DictReader(source))


def main():
    lines = [f"//! Generated from {PROFILE} DB2 build {BUILD} by tools/gen_achievement_summary.py."]
    for table in ("Achievement", "Achievement_Category"):
        digest = hashlib.sha256((SOURCE / f"{table}.csv").read_bytes()).hexdigest()
        lines.extend([f"//! https://wago.tools/db2/{table}/csv?build={BUILD}&locale=enUS", f"//! SHA-256: {digest}"])
    lines.append("pub const SUMMARY_ROWS: &[(i32, &str, &str, i32, i32, u32)] = &[")
    selected = [row for row in rows("Achievement") if int(row["ID"]) in MISSING_SUMMARY_IDS]
    assert {int(row["ID"]) for row in selected} == MISSING_SUMMARY_IDS
    for row in sorted(selected, key=lambda row: int(row["ID"])):
        values = [row["ID"], json.dumps(row["Title_lang"]), json.dumps(row["Description_lang"]), row["Points"], row["Flags"], row["IconFileID"]]
        lines.append(f"    ({', '.join(values)}),")
    lines.append("];")
    lines.append("pub const ROOT_CATEGORY_NAMES: &[(i32, &str)] = &[")
    for row in sorted(rows("Achievement_Category"), key=lambda row: int(row["ID"])):
        if row["Parent"] == "-1":
            lines.append(f"    ({row['ID']}, {json.dumps(row['Name_lang'])}),")
    lines.append("];")
    OUTPUT.write_text("\n".join(lines) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
