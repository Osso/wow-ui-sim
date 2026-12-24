#!/usr/bin/env python3
"""Project LFGDungeons ID and signed Flags_0 rows, sorted by numeric ID (TSV, no header).

Usage: gen_lfg_queue_flags.py <csv dir> <output>
"""
import argparse
import csv
from pathlib import Path


def rows(directory, table):
    with (directory / f"{table}.csv").open(encoding="utf-8-sig", newline="") as source:
        return list(csv.DictReader(source))


def project(directory):
    flags = sorted((int(row["ID"]), int(row["Flags_0"])) for row in rows(directory, "LFGDungeons"))
    return "".join(f"{dungeon}\t{value}\n" for dungeon, value in flags)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("csv_dir", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    args.output.write_text(project(args.csv_dir), encoding="utf-8")


if __name__ == "__main__":
    main()
