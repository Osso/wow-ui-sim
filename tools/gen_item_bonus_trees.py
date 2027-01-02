#!/usr/bin/env python3
"""Write data/blizzard/item-bonus-trees: the client tables that give a dropped item its bonus lists.

The tables are those of the pinned Retail build (`classic_db2.MAINLINE_BUILDS`). The reader is
crates/sim-base/src/c_api/item_descriptor/trees.rs, the rules are in docs/specs/item-levels.md.
"""
import argparse
from collections import defaultdict
from pathlib import Path

from classic_db2 import MAINLINE_BUILDS, Tables

ROOT = Path(__file__).resolve().parent.parent
CHILDREN = (
    ("tree", "ChildItemBonusTreeID"),
    ("list", "ChildItemBonusListID"),
    ("selector", "ChildItemLevelSelectorID"),
    ("group", "ChildItemBonusListGroupID"),
)
# A tree with one of these flags is only for caster weapons (8) or only for other items (16).
CASTER_FLAGS = 8 | 16
# INFERRED: the native mask 0x200 is in the second flag column of ItemSparse.
CASTER_WEAPON = 0x200


def write_tsv(path, header, rows):
    lines = ["\t".join(header), *("\t".join(map(str, row)) for row in rows)]
    path.write_text("\n".join(lines) + "\n")


def deltas(numbers):
    """Ascending numbers, each one as the distance to the number before it."""
    return " ".join(str(b - a) for a, b in zip([0, *numbers], numbers))


def item_trees(links, sparse):
    """The items of each list of trees, in the order of the rows."""
    trees = defaultdict(list)
    for key in sorted(links):
        item = int(links[key]["ItemID"])
        if item in sparse:
            trees[item].append(int(links[key]["ItemBonusTreeID"]))
    items = defaultdict(list)
    for item in sorted(trees):
        items[tuple(trees[item])].append(item)
    return items


def child(node):
    for kind, column in CHILDREN:
        if node[column] != "0":
            return kind, int(node[column])
    return None


def reachable_nodes(nodes, roots):
    """The nodes of all trees below the roots, as rows of nodes.tsv."""
    by_tree = defaultdict(list)
    for key in sorted(nodes):
        by_tree[int(nodes[key]["ParentItemBonusTreeID"])].append(nodes[key])
    rows, open_trees, seen = [], sorted(roots), set(roots)
    while open_trees:
        tree = open_trees.pop()
        for node in by_tree[tree]:
            target = child(node)
            if target is None:
                continue
            rows.append((tree, node, *target))
            if target[0] == "tree" and target[1] not in seen:
                seen.add(target[1])
                open_trees.append(target[1])
    return sorted(rows, key=lambda row: (row[0], int(row[1]["ID"])))


def node_row(tree, node, kind, target):
    columns = (
        "ItemContext",
        "ItemCreationContextGroupID",
        "Flags",
        "MinMythicPlusLevel",
        "MaxMythicPlusLevel",
        "IblGroupPointsModSetID",
    )
    return (tree, kind, target, *(node[column] for column in columns))


def quality_list(selector, sets, qualities):
    """The bonus list of the quality that the level of the selector gives."""
    quality_set = sets.get(int(selector["ItemLevelSelectorQualitySetID"]))
    if quality_set is None:
        return 0
    level = int(selector["MinItemLevel"])
    epic, rare = int(quality_set["IlvlEpic"]), int(quality_set["IlvlRare"])
    quality = 4 if level >= epic else 3 if level >= rare else 2
    rows = [
        (int(row["Quality"]), int(row["QualityItemBonusListID"]))
        for row in qualities.values()
        if row["ParentILSQualitySetID"] == quality_set["ID"] and int(row["Quality"]) <= quality
    ]
    return max(rows)[1] if rows else 0


def generate(tables, output):
    output.mkdir(parents=True, exist_ok=True)
    sparse = tables.by_id("ItemSparse")
    items = item_trees(tables.by_id("ItemXBonusTree"), sparse)
    write_tsv(
        output / "item-trees.tsv",
        ("Trees", "ItemDistances"),
        ((" ".join(map(str, key)), deltas(value)) for key, value in sorted(items.items())),
    )
    roots = {tree for key in items for tree in key}
    nodes = reachable_nodes(tables.by_id("ItemBonusTreeNode"), roots)
    write_tsv(
        output / "nodes.tsv",
        ("Tree", "Kind", "Child", "Context", "ContextGroup", "Flags", "MinKey", "MaxKey", "Points"),
        (node_row(*row) for row in nodes),
    )
    write_tsv(
        output / "trees.tsv",
        ("ID", "SlotMask", "CasterFlags"),
        (
            (key, row["InventoryTypeSlotMask"], int(row["Flags"]) & CASTER_FLAGS)
            for key, row in sorted(tables.by_id("ItemBonusTree").items())
            if row["InventoryTypeSlotMask"] != "0" or int(row["Flags"]) & CASTER_FLAGS
        ),
    )
    write_tsv(
        output / "caster-weapons.tsv",
        ("ItemDistances",),
        [(deltas(sorted(k for k, row in sparse.items() if int(row["Flags_1"]) & CASTER_WEAPON)),)],
    )
    sets = tables.by_id("ItemLevelSelectorQualitySet")
    qualities = tables.by_id("ItemLevelSelectorQuality")
    write_tsv(
        output / "selectors.tsv",
        ("ID", "MinItemLevel", "QualityList"),
        (
            (key, row["MinItemLevel"], quality_list(row, sets, qualities))
            for key, row in sorted(tables.by_id("ItemLevelSelector").items())
        ),
    )
    groups = [
        [int(row[key]) for key in ("ItemBonusListGroupID", "SequenceValue", "ID", "ItemBonusListID", "ItemLevelSelectorID")]
        for row in tables.by_id("ItemBonusListGroupEntry").values()
    ]
    write_tsv(
        output / "groups.tsv",
        ("Group", "Sequence", "List", "Selector"),
        ((group, sequence, bonus, selector) for group, sequence, _, bonus, selector in sorted(groups)),
    )
    write_tsv(
        output / "context-groups.tsv",
        ("Group", "Context"),
        sorted(
            (int(row["ItemCreationContextGroupID"]), int(row["ItemContext"]))
            for row in tables.by_id("ItemCreationContext").values()
        ),
    )


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cache", type=Path, required=True, help="directory of the downloaded tables")
    parser.add_argument("--output", type=Path, default=ROOT / "data/blizzard/item-bonus-trees")
    args = parser.parse_args()
    generate(Tables("retail", args.cache, MAINLINE_BUILDS["retail"]), args.output)


if __name__ == "__main__":
    main()
