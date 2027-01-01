#!/usr/bin/env python3
"""Generate the scaling list that an item without bonus lists takes: data/item-descriptor/plain-scaling.tsv.

INFERRED from public item levels (docs/specs/item-levels.md): the lists are those of the default
context 0 of the bonus trees of the item. A list that only names another list does not count. Of
several lists the one with the highest priority number is the plain version; the others are the
rare and epic versions of the same item.
"""
import argparse
from collections import defaultdict
from itertools import chain
from pathlib import Path

from classic_db2 import MAINLINE_BUILDS, Tables

ROOT = Path(__file__).resolve().parents[1]
OUTPUT = ROOT / "data/item-descriptor/plain-scaling.tsv"
DEFAULT_CONTEXT = "0"
SCALING_TYPES = ("49", "51")


def grouped(rows, key):
    groups = defaultdict(list)
    for row in rows:
        groups[row[key]].append(row)
    return groups


def default_lists(tree, nodes):
    for node in nodes[tree]:
        if node["ChildItemBonusTreeID"] != "0":
            yield from default_lists(node["ChildItemBonusTreeID"], nodes)
        if node["ChildItemBonusListID"] != "0":
            yield node["ChildItemBonusListID"]


def plain_scaling(trees, nodes, bonuses):
    """The bonus type and the scaling config of the plain version, None without a scaling list."""
    lists = chain.from_iterable(default_lists(tree, nodes) for tree in trees)
    rows = [row for name in lists for row in bonuses[name] if row["Type"] in SCALING_TYPES]
    if not rows:
        return None
    plain = max(rows, key=lambda row: int(row["Value_1"]))
    return int(plain["Type"]), int(plain["Value_0"])


def groups_by_scaling(links, nodes, bonuses):
    groups = defaultdict(list)
    for item, rows in links.items():
        scaling = plain_scaling([row["ItemBonusTreeID"] for row in rows], nodes, bonuses)
        if scaling:
            groups[scaling].append(int(item))
    return groups


def differences(items):
    """The first ID, then the distance of each ID to the one before it."""
    items = sorted(items)
    return " ".join(str(item - before) for before, item in zip([0, *items], items))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cache", type=Path, required=True, help="directory of the DB2 exports")
    tables = Tables("retail", parser.parse_args().cache, MAINLINE_BUILDS["retail"])
    nodes = [row for row in tables.by_id("ItemBonusTreeNode").values() if row["ItemContext"] == DEFAULT_CONTEXT]
    groups = groups_by_scaling(
        grouped(tables.by_id("ItemXBonusTree").values(), "ItemID"),
        grouped(nodes, "ParentItemBonusTreeID"),
        grouped(tables.by_id("ItemBonus").values(), "ParentItemBonusListID"),
    )
    lines = [f"{kind}\t{config}\t{differences(items)}\n" for (kind, config), items in sorted(groups.items())]
    OUTPUT.write_text("Type\tItemScalingConfigID\tItemIDDifferences\n" + "".join(lines))


if __name__ == "__main__":
    main()
