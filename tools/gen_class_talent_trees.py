#!/usr/bin/env python3
"""Generate the talent tree of each class, the set of each specialization, the currency of each
hero tree and the node prices that are not 1.

Usage: tools/gen_class_talent_trees.py [--cache DIR] [--check]
Writes crates/sim-data/data/blizzard/class_talent_trees.rs. Retail and PTR must give the same rows.
The tables come from wago.tools or from --cache; no installed client is needed, for --check too.
"""

import argparse
import sys
from collections import defaultdict
from pathlib import Path

from classic_db2 import Tables

OUTPUT = Path(__file__).resolve().parent.parent / "crates/sim-data/data/blizzard/class_talent_trees.rs"


def class_trees(tables):
    """(class, tree) from the skill line that only one class has."""
    trees = {int(row["SkillLineID"]): int(row["TraitTreeID"]) for row in tables.rows("SkillLineXTraitTree")}
    pairs = set()
    for row in tables.rows("SkillRaceClassInfo"):
        line, mask = int(row["SkillID"]), int(row["ClassMask"])
        if line in trees and mask > 0 and mask.bit_count() == 1:
            pairs.add((mask.bit_length(), trees[line]))
    return one_value_per_key(pairs)


def spec_sets(tables):
    """(specialization, set) from the sets that have only one specialization."""
    members = defaultdict(list)
    for row in tables.rows("SpecSetMember"):
        members[int(row["SpecSet"])].append(int(row["ChrSpecializationID"]))
    classes = {int(row["ID"]): int(row["ClassID"]) for row in tables.rows("ChrSpecialization")}
    single = ((specs[0], number) for number, specs in members.items() if len(specs) == 1)
    return one_value_per_key({(spec, number) for spec, number in single if classes.get(spec)})


def hero_currencies(tables):
    """(hero tree, currency) from the costs of its nodes."""
    currency = {int(row["ID"]): int(row["TraitCurrencyID"]) for row in tables.rows("TraitCost")}
    groups = defaultdict(set)
    for row in tables.rows("TraitNodeGroupXTraitCost"):
        groups[int(row["TraitNodeGroupID"])].add(currency[int(row["TraitCostID"])])
    hero_trees = {
        int(row["ID"]): int(row["TraitSubTreeID"])
        for row in tables.rows("TraitNode")
        if int(row["TraitSubTreeID"])
    }
    pairs = {
        (hero_trees[int(row["TraitNodeID"])], cost)
        for row in tables.rows("TraitNodeGroupXTraitNode")
        if int(row["TraitNodeID"]) in hero_trees
        for cost in groups[int(row["TraitNodeGroupID"])]
    }
    return one_value_per_key(pairs)


def node_prices(tables):
    """(node, (currency, price of a rank)) for the nodes whose price is not 1, in the currencies
    that a condition with a spent amount counts."""
    counted = {
        int(row["TraitCurrencyID"]) for row in tables.rows("TraitCond") if int(row["SpentAmountRequired"])
    } - {0}
    prices = {
        int(row["ID"]): (int(row["TraitCurrencyID"]), int(row["Amount"]))
        for row in tables.rows("TraitCost")
        if int(row["TraitCurrencyID"]) in counted
    }
    members = defaultdict(set)
    for row in tables.rows("TraitNodeGroupXTraitNode"):
        members[int(row["TraitNodeGroupID"])].add(int(row["TraitNodeID"]))
    rows = {
        (node, *prices[int(row["TraitCostID"])])
        for row in tables.rows("TraitNodeGroupXTraitCost")
        if int(row["TraitCostID"]) in prices
        for node in members[int(row["TraitNodeGroupID"])]
    }
    rows |= {
        (int(row["TraitNodeID"]), *prices[int(row["TraitCostID"])])
        for row in tables.rows("TraitNodeXTraitCost")
        if int(row["TraitCostID"]) in prices
    }
    return one_value_per_key({(node, (currency, price)) for node, currency, price in rows if price != 1})


def level_points(tables):
    """(currency, level) for each point that a class tree gets at a level."""
    trees = {tree for _, tree in class_trees(tables)}
    currencies = {
        int(row["TraitCurrencyID"]) for row in tables.rows("TraitTreeXTraitCurrency") if int(row["TraitTreeID"]) in trees
    }
    return sorted(
        (int(row["TraitCurrencyID"]), int(row["PlayerLevel"]))
        for row in tables.rows("TraitCurrencySource")
        if int(row["TraitCurrencyID"]) in currencies and int(row["PlayerLevel"])
        for _ in range(int(row["Amount"]))
    )


def starter_builds(tables):
    """(specialization, its purchases in order). A build of another tree is an old one."""
    classes = {int(row["ID"]): int(row["ClassID"]) for row in tables.rows("ChrSpecialization")}
    trees = dict(class_trees(tables))
    builds = one_value_per_key({
        (int(row["ChrSpecializationID"]), int(row["ID"]))
        for row in tables.rows("TraitTreeLoadout")
        if trees.get(classes.get(int(row["ChrSpecializationID"]))) == int(row["TraitTreeID"])
    })
    purchases = defaultdict(list)
    for row in sorted(tables.rows("TraitTreeLoadoutEntry"), key=lambda row: int(row["OrderIndex"])):
        step = (int(row["SelectedTraitNodeID"]), int(row["SelectedTraitNodeEntryID"]))
        purchases[int(row["TraitTreeLoadoutID"])].append(step)
    return [(spec, purchases[build]) for spec, build in builds]


def taught_spells(tables):
    """(talent spell, a spell that it teaches)."""
    talents = {int(row["SpellID"]) for row in tables.rows("TraitDefinition")}
    pairs = {(int(row["SpellID"]), int(row["LearnSpellID"])) for row in tables.rows("SpellLearnSpell")}
    return sorted((talent, spell) for talent, spell in pairs if talent in talents and talent != spell)


def starter_build_lines(builds):
    rows = []
    for spec, steps in builds:
        rows += [f"    ({spec}, &[", *(f"        ({node}, {entry})," for node, entry in steps), "    ]),"]
    return [
        "",
        "/// (node, entry or 0) of each purchase, in order.",
        "pub type StarterBuild = &'static [(u32, u32)];",
        "",
        "/// (specialization, its starter build) of Retail and PTR.",
        "pub static STARTER_BUILDS: &[(u32, StarterBuild)] = &[",
        *rows,
        "];",
    ]


def one_value_per_key(pairs):
    if len(dict(pairs)) != len(pairs):
        raise ValueError(f"a key has two values: {sorted(pairs)}")
    return sorted(pairs)


def static_lines(name, comment, pairs, value_type="u32"):
    rows = [f"    ({key}, {value})," for key, value in pairs]
    return ["", f"/// {comment}", f"pub static {name}: &[(u32, {value_type})] = &[", *rows, "];"]


def mainline_lines(tables):
    return [
        *static_lines("CLASS_TREES", "(class, talent tree) of Retail and PTR.", class_trees(tables)),
        *static_lines("SPEC_SETS", "(specialization, its own set) of Retail and PTR.", spec_sets(tables)),
        *static_lines("HERO_TREE_CURRENCIES", "(hero tree, currency) of Retail and PTR.", hero_currencies(tables)),
        *static_lines(
            "NODE_PRICES",
            "(node, (currency, price of a rank)) of Retail and PTR, where a condition counts the price and it is not 1.",
            node_prices(tables),
            "(u32, u32)",
        ),
        *static_lines(
            "LEVEL_POINTS",
            "(currency, level) of each talent point that a level gives on Retail and PTR.",
            level_points(tables),
        ),
        *static_lines(
            "TAUGHT_SPELLS", "(talent spell, a spell that it teaches) of Retail and PTR.", taught_spells(tables)
        ),
        *starter_build_lines(starter_builds(tables)),
    ]


def generate(cache):
    retail, ptr, forever = (Tables(client, cache) for client in ("retail", "ptr", "wowforever"))
    lines = mainline_lines(retail)
    if lines != mainline_lines(ptr):
        raise ValueError("Retail and PTR differ: write one file for each client")
    lines += static_lines("CAMELOT_CLASS_TREES", "(class, talent tree) of WoW Forever.", class_trees(forever))
    title = "Class talent trees. Generated by tools/gen_class_talent_trees.py."
    header = [line for tables in (retail, ptr, forever) for line in tables.header(title)[1:]]
    return "\n".join([f"//! {title}", *(line.replace("# ", "//! ", 1) for line in header), *lines, ""])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--cache", default="/tmp/class-talent-db2")
    parser.add_argument("--check", action="store_true", help="compare with the file, write nothing")
    arguments = parser.parse_args()
    text = generate(arguments.cache)
    if not arguments.check:
        OUTPUT.write_text(text)
    elif OUTPUT.read_text() != text:
        sys.exit(f"{OUTPUT.name} is not up to date")


if __name__ == "__main__":
    main()
